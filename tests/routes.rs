//! The service provider and its JSON routes, as `RoutesTest` in the PHP package.

use laravel::Application;
use laravel::container::Inject;
use laravel::testing::prelude::*;
use laravel::validation::Valid;
use laravel_addressing::rules::{AdministrativeArea, Country, PostalCode};
use laravel_addressing::{Addressing, AddressingConfig};
use serde_json::Value;

#[derive(serde::Deserialize, laravel::validation::Validate)]
#[validate(anyone)]
struct StoreAddress {
    #[validate(required, Country)]
    country: String,
    #[validate(required, AdministrativeArea::new())]
    state: String,
    #[validate(required, PostalCode::new())]
    postal_code: String,
}

async fn store(Valid(address): Valid<StoreAddress>) -> String {
    format!(
        "{} {} {}",
        address.country, address.state, address.postal_code
    )
}

async fn country_name(addressing: Inject<Addressing>) -> String {
    addressing.country("DE").unwrap().name().to_owned()
}

fn app(env: &[(&str, &str)]) -> Application {
    let mut builder = Application::configure().for_testing("./");
    for (name, value) in env {
        builder = builder.with_env(*name, *value);
    }
    builder
        .with_providers(|providers| {
            providers.add(laravel_addressing::service_provider());
        })
        .with_routing(|routing, _| {
            routing.routes(|route| {
                route.post("/addresses", store);
                route.get("/germany", country_name);
            });
        })
        .create()
}

fn option_codes(response: &Value) -> Vec<String> {
    response["options"]
        .as_object()
        .unwrap()
        .keys()
        .cloned()
        .collect()
}

#[tokio::test]
async fn lists_countries() {
    let response = app(&[]).get("/galahad/addressing/countries").await;
    response
        .assert_ok()
        .assert_json_path("label", "Countries")
        .assert_json_path("options.US", "United States")
        .assert_json_path("options.BR", "Brazil");
    let codes = option_codes(&response.json());
    assert!(codes.len() > 240);
    // The options keep the order of the names, not of the codes.
    assert_eq!(&codes[..2], ["AF", "AX"]);
}

#[tokio::test]
async fn lists_countries_in_a_locale() {
    let response = app(&[])
        .get("/galahad/addressing/countries?locale=es")
        .await;
    response
        .assert_ok()
        .assert_json_path("options.US", "Estados Unidos");
}

#[tokio::test]
async fn lists_us_states_and_canadian_provinces() {
    let app = app(&[]);
    let response = app
        .get("/galahad/addressing/countries/us/administrative-areas")
        .await;
    response
        .assert_ok()
        .assert_json_path("label", "States")
        .assert_json_path("country_code", "us")
        .assert_json_path("options.PA", "Pennsylvania");
    assert_eq!(option_codes(&response.json())[0], "AL");

    app.get("/galahad/addressing/countries/CA/administrative-areas")
        .await
        .assert_ok()
        .assert_json_path("label", "Provinces")
        .assert_json_path("options.QC", "Quebec");

    app.get("/galahad/addressing/countries/DE/administrative-areas")
        .await
        .assert_ok()
        .assert_json_path("label", "States");

    app.get("/galahad/addressing/countries/ZZ/administrative-areas")
        .await
        .assert_not_found();
}

#[tokio::test]
async fn the_configuration_moves_or_removes_the_routes() {
    let moved = app(&[("ADDRESSING_PREFIX", "/api/addressing/")]);
    moved.get("/api/addressing/countries").await.assert_ok();
    moved
        .get("/galahad/addressing/countries")
        .await
        .assert_not_found();

    let disabled = app(&[("ADDRESSING_ROUTES", "false")]);
    disabled
        .get("/galahad/addressing/countries")
        .await
        .assert_not_found();
}

#[tokio::test]
async fn registers_the_service_in_the_configured_locale() {
    app(&[])
        .get("/germany")
        .await
        .assert_ok()
        .assert_see("Germany");
    app(&[("APP_LOCALE", "es")])
        .get("/germany")
        .await
        .assert_ok()
        .assert_see("Alemania");
    app(&[("ADDRESSING_LOCALE", "de_CH"), ("APP_LOCALE", "es")])
        .get("/germany")
        .await
        .assert_ok()
        .assert_see("Deutschland");
}

#[tokio::test]
async fn the_rules_use_the_configured_locale() {
    let app = app(&[("APP_LOCALE", "es")]);
    app.post("/addresses")
        .json(
            serde_json::json!({"country": "Estados Unidos", "state": "CO", "postal_code": "80301"}),
        )
        .await
        .assert_ok()
        .assert_see("Estados Unidos CO 80301");

    app.post("/addresses")
        .json(serde_json::json!({"country": "US", "state": "CO", "postal_code": "90210"}))
        .await
        .assert_unprocessable()
        .assert_json_path(
            "errors.postal_code.0",
            "The postal code field does not seem to be a valid zip code.",
        );
}

#[test]
fn the_default_configuration_matches_the_php_package() {
    let config = AddressingConfig::default();
    assert_eq!(config.locale, "en");
    assert!(config.routes);
    assert_eq!(config.prefix, "galahad/addressing");
}
