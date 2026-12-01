//! Countries, as `LaravelAddressingTest` and `CountryEntityTest` in the PHP package.

use laravel_addressing::{Addressing, Error};

#[test]
fn finds_a_country_by_code_in_any_case() {
    let addressing = Addressing::new();
    for code in ["US", "us", "Us"] {
        let country = addressing.country(code).unwrap();
        assert_eq!(country.code(), "US");
        assert_eq!(country.name(), "United States");
    }
    assert!(addressing.country("XX").is_none());
    assert!(addressing.country("USA").is_none());
}

#[test]
fn exposes_iso_codes_and_currency() {
    let brazil = Addressing::new().country("BR").unwrap();
    assert_eq!(brazil.three_letter_code(), Some("BRA"));
    assert_eq!(brazil.numeric_code(), Some("076"));
    assert_eq!(brazil.currency_code(), Some("BRL"));

    let ascension = Addressing::new().country("AC").unwrap();
    assert_eq!(ascension.numeric_code(), None);
    let antarctica = Addressing::new().country("AQ").unwrap();
    assert_eq!(antarctica.currency_code(), None);
}

#[test]
fn country_or_fail_reports_the_code() {
    let addressing = Addressing::new();
    assert_eq!(addressing.country_or_fail("de").unwrap().name(), "Germany");
    assert_eq!(
        addressing.country_or_fail("ZZ").unwrap_err(),
        Error::CountryNotFound("ZZ".to_owned())
    );
}

#[test]
fn lists_every_country_sorted_by_name() {
    let addressing = Addressing::new();
    let countries = addressing.countries();
    assert!(countries.len() > 240, "{}", countries.len());
    assert_eq!(countries[0].name(), "Afghanistan");
    assert_eq!(countries[1].name(), "Åland Islands");

    let list = addressing.country_list();
    assert!(list.contains(&("US", "United States")));
    assert!(list.contains(&("GB", "United Kingdom")));
}

#[test]
fn names_countries_in_the_configured_locale() {
    let spanish = Addressing::new().locale("es");
    assert_eq!(spanish.current_locale(), "es");
    assert_eq!(spanish.country("US").unwrap().name(), "Estados Unidos");
    assert_eq!(spanish.country("DE").unwrap().name(), "Alemania");

    // Regional locales resolve through their CLDR parents.
    assert_eq!(Addressing::new().locale("es_ES").current_locale(), "es");
    assert_eq!(Addressing::new().locale("es-MX").current_locale(), "es-MX");
    assert_eq!(
        Addressing::new()
            .locale("de-CH")
            .country("DE")
            .unwrap()
            .name(),
        "Deutschland"
    );
    assert_eq!(
        Addressing::new().locale("ja").country("JP").unwrap().name(),
        "日本"
    );

    // An unknown locale uses the fallback.
    let fallback = Addressing::new().fallback_locale("fr").locale("xx");
    assert_eq!(fallback.country("DE").unwrap().name(), "Allemagne");

    // One lookup in another locale leaves the service's locale alone.
    let addressing = Addressing::new();
    assert_eq!(
        addressing.country_in("US", "pt-BR").unwrap().name(),
        "Estados Unidos"
    );
    assert_eq!(addressing.country("US").unwrap().name(), "United States");
    assert_eq!(addressing.countries_in("fr")[0].name(), "Afghanistan");
}

#[test]
fn finds_a_country_by_name_or_code() {
    let addressing = Addressing::new();
    assert_eq!(
        addressing.country_by_name("united states").unwrap().code(),
        "US"
    );
    assert_eq!(addressing.country_by_name("Brazil").unwrap().code(), "BR");
    assert!(addressing.country_by_name("Atlantis").is_none());

    assert_eq!(addressing.find_country("ca").unwrap().name(), "Canada");
    assert_eq!(addressing.find_country("Mexico").unwrap().code(), "MX");
    assert!(addressing.find_country("Narnia").is_none());

    let spanish = Addressing::new().locale("es");
    assert_eq!(spanish.find_country("japón").unwrap().code(), "JP");
}

#[test]
fn compares_countries_by_code() {
    let addressing = Addressing::new();
    let english = addressing.country("FR").unwrap();
    let french = addressing.country_in("FR", "fr").unwrap();
    assert!(english.is(Some(&french)));
    assert_eq!(english, french);
    assert!(!english.is(addressing.country("DE").as_ref()));
    assert!(!english.is(None));
    assert_eq!(english.to_string(), "France");
}

#[test]
fn exposes_the_labels_of_the_address_format() {
    let addressing = Addressing::new();
    let labels = |code: &str| {
        let country = addressing.country(code).unwrap();
        (
            country.administrative_area_label(),
            country.locality_label(),
        )
    };
    assert_eq!(labels("US"), (Some("state"), Some("city")));
    assert_eq!(labels("CA"), (Some("province"), Some("city")));
    assert_eq!(labels("JP"), (Some("prefecture"), Some("city")));
    assert_eq!(labels("AE"), (Some("emirate"), None));
    assert_eq!(labels("GB"), (None, Some("post_town")));
    assert_eq!(labels("DE"), (None, Some("city")));
}
