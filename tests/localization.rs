//! The current language of laravel-rust 0.5: country names, and the rules' messages.

use laravel::Application;
use laravel::container::Inject;
use laravel::http::{Next, Request, Response, middleware};
use laravel::lang;
use laravel::testing::prelude::*;
use laravel::validation::{Rule, Rules, ValidationError, ValidationRule};
use laravel_addressing::rules::{
    AdministrativeArea, AdministrativeAreaCode, AdministrativeAreaName, Country, CountryCode,
    CountryName, PostalCode, ValidAddress,
};
use laravel_addressing::{Address, Addressing, addressing};
use serde_json::{Value, json};

/// Sets the language that the `X-Language` header names, as an application's own middleware would.
#[middleware]
async fn localize(request: Request, next: Next) -> Response {
    if let Some(language) = request.header("x-language").map(str::to_owned) {
        lang::set_locale(language);
    }
    next.run(request).await
}

/// Germany's name from the injected service, from the helper, and in a formatted address.
async fn germany(injected: Inject<Addressing>) -> String {
    let resolved = addressing().await;
    let name = |addressing: &Addressing| addressing.country("DE").unwrap().name();
    let formatted = injected.format(&Address::new("DE"));
    format!("{}|{}|{formatted}", name(&injected), name(&resolved))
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
        .with_middleware(|middleware, _| {
            middleware.append(localize);
        })
        .with_routing(|routing, _| {
            routing.routes(|route| {
                route.get("/germany", germany);
            });
        })
        .create()
}

async fn germany_in(app: &Application, language: &str) -> String {
    let response = app.get("/germany").header("x-language", language).await;
    response.assert_ok();
    response.text()
}

/// The message of `rule` for the `field` of `data`.
async fn message(field: &str, rule: impl ValidationRule + 'static, data: Value) -> String {
    let rules = Rules::new().field(field, [Rule::custom(rule)]);
    match rules.validate(data.as_object().unwrap()).await {
        Err(ValidationError::Invalid(errors)) => errors.errors()[field][0].clone(),
        other => panic!("expected a message, not {other:?}"),
    }
}

#[tokio::test]
async fn country_names_follow_the_language_of_each_request() {
    // One application, so one shared service: a request's language must not reach the next one.
    let app = app(&[("APP_LOCALE", "fr")]);
    app.get("/germany")
        .await
        .assert_ok()
        .assert_see("Allemagne|Allemagne|Allemagne");
    assert_eq!(germany_in(&app, "es").await, "Alemania|Alemania|Alemania");
    assert_eq!(
        germany_in(&app, "pt_BR").await,
        "Alemanha|Alemanha|Alemanha"
    );
    app.get("/germany").await.assert_see("Allemagne|Allemagne");

    let countries = app
        .get("/galahad/addressing/countries")
        .header("x-language", "es")
        .await;
    countries.assert_json_path("options.US", "Estados Unidos");
    // `?locale=` wins over the current language.
    app.get("/galahad/addressing/countries?locale=de")
        .header("x-language", "es")
        .await
        .assert_json_path("options.US", "Vereinigte Staaten");
}

#[tokio::test]
async fn a_language_without_names_uses_the_fallback_locale() {
    let app = app(&[("APP_FALLBACK_LOCALE", "de")]);
    assert_eq!(
        germany_in(&app, "xx").await,
        "Deutschland|Deutschland|Deutschland"
    );
}

#[tokio::test]
async fn addressing_locale_fixes_the_language_of_country_names() {
    let app = app(&[("ADDRESSING_LOCALE", "de"), ("APP_LOCALE", "fr")]);
    assert_eq!(
        germany_in(&app, "es").await,
        "Deutschland|Deutschland|Deutschland"
    );
}

#[tokio::test]
async fn the_rules_read_names_in_the_current_language() {
    app(&[])
        .scope(async || {
            let rules = Rules::new().field("country", [Rule::custom(CountryName)]);
            let spanish = json!({"country": "Alemania"});
            let spanish = spanish.as_object().unwrap();
            assert!(rules.validate(spanish).await.is_err());
            lang::set_locale("es");
            assert!(rules.validate(spanish).await.is_ok());
        })
        .await;
}

#[tokio::test]
async fn messages_translate_the_words_they_fill_in() {
    app(&[
        ("APP_BASE_PATH", "tests/fixtures/spanish"),
        ("APP_LOCALE", "es"),
    ])
    .scope(async || {
        let us =
            |state: &str, code: &str| json!({"country": "US", "state": state, "postal_code": code});
        assert_eq!(
            message("country", Country, json!({"country": "ZZ"})).await,
            "El campo país no es un país válido."
        );
        assert_eq!(
            message("state", AdministrativeAreaCode::new(), us("XX", "80301")).await,
            "El campo estado no es un código de estado válido."
        );
        assert_eq!(
            message("postal_code", PostalCode::new(), us("CO", "90210")).await,
            "El campo código postal no parece un código ZIP válido."
        );
        // Words without a translation stay in English.
        assert_eq!(
            message(
                "state",
                AdministrativeAreaCode::new(),
                json!({"country": "CA", "state": "XX"})
            )
            .await,
            "El campo estado no es un código de province válido."
        );

        let address = json!({
            "country": "US",
            "given_name": "Jane",
            "family_name": "Doe",
            "address_line1": "1600 Amphitheatre Parkway",
            "administrative_area": "CA",
            "postal_code": "10001",
            "sorting_code": "1",
        });
        assert_eq!(
            message(
                "shipping",
                ValidAddress::new(),
                json!({"shipping": address})
            )
            .await,
            "El campo envío no es una dirección válida: falta localidad, \
             código de clasificación debe estar vacío, código postal no es válido."
        );
        assert_eq!(
            message(
                "shipping",
                ValidAddress::new(),
                json!({"shipping": {"country": "ZZ"}})
            )
            .await,
            "El campo envío no es una dirección válida: el país no es válido."
        );
    })
    .await;
}

#[tokio::test]
async fn the_php_packages_portuguese_messages_are_included() {
    let us = || json!({"country": "US", "state": "XX", "postal_code": "x"});
    // A base path without a `lang` directory: this crate's own would be read as the application's.
    app(&[("APP_BASE_PATH", "tests"), ("APP_LOCALE", "pt_BR")])
        .scope(async || {
            let unknown = || json!({"country": "ZZ"});
            assert_eq!(
                message("country", Country, unknown()).await,
                "O campo country não possui um nome de país válido."
            );
            assert_eq!(
                message("country", CountryName, unknown()).await,
                "O campo country não possui um nome de país válido."
            );
            assert_eq!(
                message("country", CountryCode, unknown()).await,
                "O campo country não possui um código de país válido."
            );
            assert_eq!(
                message("state", AdministrativeArea::new(), us()).await,
                "O campo state não possui uma área administrativa válida."
            );
            assert_eq!(
                message("state", AdministrativeAreaCode::new(), us()).await,
                "O campo state não possui um código válido de área administrativa."
            );
            assert_eq!(
                message("state", AdministrativeAreaName::new(), us()).await,
                "O campo state não possui um nome válido de área administrativa."
            );
            assert_eq!(
                message("postal_code", PostalCode::new(), us()).await,
                "O campo postal code parece não ter um código postal válido."
            );
        })
        .await;

    // The application's own translation wins.
    app(&[
        ("APP_BASE_PATH", "tests/fixtures/portuguese"),
        ("APP_LOCALE", "pt_BR"),
    ])
    .scope(async || {
        assert_eq!(
            message("country", CountryCode, json!({"country": "ZZ"})).await,
            "Código de país desconhecido."
        );
    })
    .await;
}
