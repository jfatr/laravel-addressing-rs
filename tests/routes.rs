//! The service provider and its JSON routes, as `RoutesTest` in the PHP package.

use laravel::Application;
use laravel::container::Inject;
use laravel::testing::prelude::*;
use laravel::validation::Valid;
use laravel_addressing::rules::{AdministrativeArea, Country, PostalCode, ValidAddress};
use laravel_addressing::{Address, Addressing, AddressingConfig};
use serde_json::{Value, json};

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

#[derive(serde::Deserialize, laravel::validation::Validate)]
#[validate(anyone)]
struct StoreOrder {
    #[validate(required, ValidAddress::new())]
    shipping: Address,
}

async fn store_order(Valid(order): Valid<StoreOrder>) -> String {
    order.shipping.postal_code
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
                route.post("/orders", store_order);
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
    assert_eq!(config.locale, None);
    assert!(config.routes);
    assert_eq!(config.prefix, "galahad/addressing");
}

#[tokio::test]
async fn the_locale_query_parameter_is_url_decoded() {
    let response = app(&[])
        .get("/galahad/addressing/countries/US/administrative-areas?locale=e%73")
        .await;
    response.assert_ok();
    let response = app(&[])
        .get("/galahad/addressing/countries?locale=e%73")
        .await;
    response.assert_json_path("options.US", "Estados Unidos");
}

fn shipping(extra: &Value) -> Value {
    let mut shipping = json!({
        "country": "US",
        "given_name": "Jane",
        "family_name": "Doe",
        "address_line1": "1600 Amphitheatre Parkway",
        "locality": "Mountain View",
        "administrative_area": "CA",
        "postal_code": "94043",
    });
    for (name, value) in extra.as_object().unwrap() {
        shipping[name] = value.clone();
    }
    json!({ "shipping": shipping })
}

#[tokio::test]
async fn an_address_body_accepts_null_as_the_rule_does() {
    let response = app(&[])
        .post("/orders")
        .json(shipping(&json!({"address_line2": null})))
        .await;
    response.assert_ok();
    response.assert_see("94043");
}

#[tokio::test]
async fn an_address_body_rejects_what_the_rule_rejects() {
    for extra in [
        json!({"organization": ["ACME"]}),
        json!({"postal_code": 94043}),
        json!({"country_code": "US"}),
    ] {
        let response = app(&[]).post("/orders").json(shipping(&extra)).await;
        response.assert_unprocessable();
    }
}

#[tokio::test]
async fn the_address_rule_rejects_a_number_out_of_range_as_any_other_number() {
    // `1e400` stays a number in the request input (no JSON value can hold it). The rule reads it
    // as the request decoder does, a number where a string goes, never as `null`, which an
    // optional field would accept.
    let order = |line2: &str| {
        let body = shipping(&json!({})).to_string().replacen(
            "{\"shipping\":{",
            &format!("{{\"shipping\":{{\"address_line2\":{line2},"),
            1,
        );
        app(&[])
            .post("/orders")
            .header("content-type", "application/json")
            .header("accept", "application/json")
            .body(body)
    };
    order("null").await.assert_ok();
    for line2 in ["1e400", "true"] {
        let response = order(line2).await;
        response.assert_unprocessable();
        assert_eq!(
            response.json()["errors"]["shipping"],
            json!(["The shipping field must be an address."]),
            "{line2}"
        );
    }
}

#[tokio::test]
async fn an_address_form_ignores_an_extra_file_as_the_request_decoder_does() {
    use laravel::http::client::Attachment;
    let fields = [
        ("shipping[country]", "US"),
        ("shipping[given_name]", "Jane"),
        ("shipping[family_name]", "Doe"),
        ("shipping[address_line1]", "1600 Amphitheatre Parkway"),
        ("shipping[locality]", "Mountain View"),
        ("shipping[administrative_area]", "CA"),
    ];
    let response = app(&[])
        .post("/orders")
        .form(
            fields
                .iter()
                .chain([&("shipping[postal_code]", "94043")])
                .collect::<Vec<_>>(),
        )
        .attach(
            "shipping[proof]",
            Attachment::from_data(b"%PDF".to_vec(), "proof.pdf"),
        )
        .await;
    response.assert_ok();
    response.assert_see("94043");

    // A blank optional field arrives as null (`ConvertEmptyStringsToNull`) and passes.
    let mut blank = fields.to_vec();
    blank.push(("shipping[postal_code]", "94043"));
    blank.push(("shipping[address_line2]", ""));
    let response = app(&[]).post("/orders").form(blank).await;
    response.assert_ok();

    // The decoder rejects a file in a string field on its own; the rule must reject it too.
    let response = app(&[])
        .post("/orders")
        .header("accept", "application/json")
        .form(fields.to_vec())
        .attach(
            "shipping[postal_code]",
            Attachment::from_data(b"94043".to_vec(), "zip.txt"),
        )
        .await;
    response.assert_unprocessable();
    assert_eq!(
        response.json()["errors"]["shipping"],
        json!(["The shipping field must be an address."])
    );
}
