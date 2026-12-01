//! The validation rules, with the cases of the PHP package's validator tests.

use laravel::validation::{Rule, Rules, Validate, ValidationError};
use laravel_addressing::rules::{
    AdministrativeArea, AdministrativeAreaCode, AdministrativeAreaName, Country, CountryCode,
    CountryName, PostalCode, ValidAddress,
};
use serde_json::{Value, json};

/// Validates `data` with `rule` on its `field`, returning the field's messages.
async fn messages(
    field: &str,
    rule: impl laravel::validation::ValidationRule + 'static,
    data: Value,
) -> Vec<String> {
    let rules = Rules::new().field(field, [Rule::custom(rule)]);
    match rules.validate(data.as_object().unwrap()).await {
        Ok(()) => Vec::new(),
        Err(ValidationError::Invalid(errors)) => errors.errors()[field].clone(),
        Err(error) => panic!("validation failed: {error}"),
    }
}

async fn passes(
    field: &str,
    rule: impl laravel::validation::ValidationRule + 'static,
    data: Value,
) -> bool {
    messages(field, rule, data).await.is_empty()
}

#[tokio::test]
async fn country_code() {
    assert!(!passes("country", CountryCode, json!({"country": "USA"})).await);
    assert!(!passes("country", CountryCode, json!({"country": "ZZ"})).await);
    assert!(!passes("country", CountryCode, json!({"country": ["US"]})).await);
    assert!(passes("country", CountryCode, json!({"country": "US"})).await);
    assert!(passes("country", CountryCode, json!({"country": "br"})).await);
    assert_eq!(
        messages("country", CountryCode, json!({"country": "ZZ"})).await,
        ["The country field is not a valid country code."]
    );
}

#[tokio::test]
async fn country_name() {
    assert!(!passes("country", CountryName, json!({"country": "United Stattes"})).await);
    assert!(
        !passes(
            "country",
            CountryName,
            json!({"country": ["United States"]})
        )
        .await
    );
    assert!(!passes("country", CountryName, json!({"country": "US"})).await);
    assert!(passes("country", CountryName, json!({"country": "united states"})).await);
    assert_eq!(
        messages("country", CountryName, json!({"country": "Narnia"})).await,
        ["The country field is not a valid country name."]
    );
}

#[tokio::test]
async fn country_by_code_or_name() {
    assert!(passes("country", Country, json!({"country": "US"})).await);
    assert!(passes("country", Country, json!({"country": "Brazil"})).await);
    assert!(!passes("country", Country, json!({"country": "ZZ"})).await);
    assert!(!passes("country", Country, json!({"country": "Brazill"})).await);
    assert!(!passes("country", Country, json!({"country": ["US"]})).await);
    assert_eq!(
        messages("country", Country, json!({"country": "ZZ"})).await,
        ["The country field is not a valid country."]
    );
}

#[tokio::test]
async fn blank_values_are_left_to_required() {
    assert!(passes("country", CountryCode, json!({"country": ""})).await);
    assert!(passes("country", Country, json!({})).await);
    let rules = Rules::new().field("country", [Rule::required(), Rule::custom(Country)]);
    assert!(
        rules
            .validate(json!({}).as_object().unwrap())
            .await
            .is_err()
    );
}

#[tokio::test]
async fn administrative_area_code() {
    let rule = AdministrativeAreaCode::new;
    assert!(passes("state", rule(), json!({"country": "BR", "state": "MG"})).await);
    assert!(!passes("state", rule(), json!({"country": "BR", "state": "MGG"})).await);
    assert!(passes("state", rule(), json!({"country": "US", "state": "CO"})).await);
    assert!(passes("state", rule(), json!({"country": "us", "state": "co"})).await);
    assert!(!passes("state", rule(), json!({"country": "US", "state": ["CO"]})).await);
    // Germany has no predefined administrative areas.
    assert!(
        passes(
            "state",
            rule(),
            json!({"country": "DE", "state": "Bavaria"})
        )
        .await
    );
    // The country is missing or unknown.
    assert!(!passes("state", rule(), json!({"state": "CO"})).await);
    assert!(!passes("state", rule(), json!({"country": "ZZ", "state": "CO"})).await);
    // The country may be a name, and come from another field.
    assert!(
        passes(
            "state",
            rule().country_field("shipping_country"),
            json!({"shipping_country": "United States", "state": "PA"})
        )
        .await
    );
    assert_eq!(
        messages("state", rule(), json!({"country": "CA", "state": "XX"})).await,
        ["The state field is not a valid province code."]
    );
}

#[tokio::test]
async fn administrative_area_name() {
    let rule = AdministrativeAreaName::new;
    assert!(
        passes(
            "state",
            rule(),
            json!({"country": "US", "state": "Pennsylvania"})
        )
        .await
    );
    assert!(
        !passes(
            "state",
            rule(),
            json!({"country": "US", "state": "Pensylvania"})
        )
        .await
    );
    assert!(!passes("state", rule(), json!({"country": "US", "state": "PA"})).await);
    assert!(
        !passes(
            "state",
            rule(),
            json!({"country": "US", "state": ["Pennsylvania"]})
        )
        .await
    );
    assert_eq!(
        messages("state", rule(), json!({"country": "US", "state": "Narnia"})).await,
        ["The state field is not a valid state name."]
    );
}

#[tokio::test]
async fn administrative_area_by_code_or_name() {
    let rule = AdministrativeArea::new;
    assert!(passes("state", rule(), json!({"country": "US", "state": "PA"})).await);
    assert!(
        passes(
            "state",
            rule(),
            json!({"country": "US", "state": "Pennsylvania"})
        )
        .await
    );
    assert!(passes("state", rule(), json!({"country": "JP", "state": "東京都"})).await);
    assert!(!passes("state", rule(), json!({"country": "US", "state": "ZZ"})).await);
    assert!(!passes("state", rule(), json!({"country": "US", "state": "Narnia"})).await);
    assert_eq!(
        messages(
            "prefecture",
            rule(),
            json!({"country": "JP", "prefecture": "Narnia"})
        )
        .await,
        ["The prefecture field is not a valid prefecture."]
    );
}

#[tokio::test]
async fn postal_code_of_a_state() {
    let rule = PostalCode::new;
    for (code, valid) in [("80301", true), ("81000", true), ("82000", false)] {
        let data = json!({"country": "US", "state": "CO", "code": code});
        assert_eq!(passes("code", rule(), data).await, valid, "{code}");
    }
    assert!(
        !passes(
            "code",
            rule(),
            json!({"country": "US", "state": "CO", "code": ["80301"]})
        )
        .await
    );
    for (code, valid) in [
        ("31170-070", true),
        ("31310-190", true),
        ("21000-070", false),
    ] {
        let data = json!({"country": "BR", "state": "MG", "code": code});
        assert_eq!(passes("code", rule(), data).await, valid, "{code}");
    }
}

#[tokio::test]
async fn postal_code_field_names() {
    let rule = PostalCode::new;
    let data = json!({"country": "US", "administrative_area": "CO", "code": "80301"});
    assert!(passes("code", rule(), data).await);
    let data = json!({"country": "US", "province": "CO", "code": "90210"});
    assert!(!passes("code", rule(), data).await);
    let data = json!({"pais": "US", "estado": "CO", "code": "90210"});
    let custom = rule()
        .country_field("pais")
        .administrative_area_field("estado");
    assert!(!passes("code", custom, data).await);
    let data = json!({"pais": "US", "estado": "CA", "code": "90210"});
    let custom = rule()
        .country_field("pais")
        .administrative_area_field("estado");
    assert!(passes("code", custom, data).await);
}

#[tokio::test]
async fn postal_code_of_a_country() {
    let rule = PostalCode::new;
    let data = json!({"country": "GB", "administrative_area": "", "code": "NW4 2HX"});
    assert!(passes("code", rule(), data).await);
    let data = json!({"country": "GB", "administrative_area": "", "code": "1234567890"});
    assert!(!passes("code", rule(), data).await);
    // Ireland's postal codes are optional, so a blank one passes.
    let data = json!({"country": "IE", "administrative_area": "", "code": ""});
    assert!(passes("code", rule(), data).await);
    let data = json!({"country": "IE", "administrative_area": "", "code": "948723$&(#*"});
    assert!(!passes("code", rule(), data).await);
    // A number is checked as its text.
    assert!(passes("code", rule(), json!({"country": "DE", "code": 10115})).await);
    // Hong Kong has no postal codes, so there is no pattern to check.
    assert!(passes("code", rule(), json!({"country": "HK", "code": "anything"})).await);
    assert_eq!(
        messages("zip", rule(), json!({"country": "US", "zip": "ABCDE"})).await,
        ["The zip field does not seem to be a valid zip code."]
    );
    assert_eq!(
        messages("zip", rule(), json!({"zip": "ABCDE"})).await,
        ["The zip field does not seem to be a valid postal code."]
    );
}

#[tokio::test]
async fn whole_addresses() {
    let address = json!({
        "shipping": {
            "country": "US",
            "given_name": "Jane",
            "family_name": "Doe",
            "addressLine1": "1600 Amphitheatre Parkway",
            "locality": "Mountain View",
            "administrative_area": "CA",
            "postal_code": "94043",
        }
    });
    assert!(passes("shipping", ValidAddress::new(), address).await);

    let address = json!({
        "shipping": {
            "country_code": "US",
            "given_name": "Jane",
            "family_name": "Doe",
            "address_line1": "1600 Amphitheatre Parkway",
            "administrative_area": "CA",
            "postal_code": "10001",
        }
    });
    assert_eq!(
        messages("shipping", ValidAddress::new(), address).await,
        [
            "The shipping field is not a valid address: locality is required, postal code is invalid."
        ]
    );
    assert_eq!(
        messages("shipping", ValidAddress::new(), json!({"shipping": "US"})).await,
        ["The shipping field must be an address."]
    );
}

#[derive(serde::Deserialize, Validate)]
#[allow(dead_code)]
struct StoreAddress {
    #[validate(required, Country)]
    country: String,
    #[validate(required, AdministrativeArea::new())]
    state: String,
    #[validate(required, PostalCode::new())]
    postal_code: String,
}

#[derive(serde::Deserialize, Validate)]
#[allow(dead_code)]
struct StoreOrder {
    #[validate(required)]
    billing: StoreAddress,
    #[validate(required, ValidAddress::new())]
    shipping: laravel_addressing::Address,
}

#[tokio::test]
async fn rules_work_in_the_derive_and_in_nested_objects() {
    let order: StoreOrder = serde_json::from_value(json!({
        "billing": {"country": "Canada", "state": "Quebec", "postal_code": "H2X 1Y4"},
        "shipping": {
            "country": "CA",
            "given_name": "John",
            "family_name": "Smith",
            "address_line1": "111 Wellington Street",
            "locality": "Ottawa",
            "administrative_area": "ON",
            "postal_code": "K1A 0A9",
        },
    }))
    .unwrap();
    order.validate().await.unwrap();

    let order: StoreOrder = serde_json::from_value(json!({
        "billing": {"country": "Canada", "state": "Quebec", "postal_code": "M5V 3L9"},
        "shipping": {"country": "CA"},
    }))
    .unwrap();
    let Err(ValidationError::Invalid(errors)) = order.validate().await else {
        panic!("the order should be invalid");
    };
    assert_eq!(
        errors.errors()["billing.postal_code"],
        ["The billing.postal code field does not seem to be a valid postal code."]
    );
    assert!(errors.errors().contains_key("shipping"));
}
