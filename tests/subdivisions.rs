//! Subdivisions, as `SubdivisionEntityTest` in the PHP package.

use laravel_addressing::{Addressing, Error, PatternType};

#[test]
fn lists_the_us_states_in_the_order_of_the_data() {
    let us = Addressing::new().country("US").unwrap();
    let states = us.administrative_areas();
    assert_eq!(
        states.len(),
        62,
        "50 states, DC, territories and military regions"
    );
    assert_eq!(states[0].code(), "AL");
    assert_eq!(states[0].name(), "Alabama");
    assert!(
        us.administrative_area_list()
            .contains(&("PA", "Pennsylvania"))
    );
}

#[test]
fn finds_administrative_areas_by_code_name_or_local_name() {
    let us = Addressing::new().country("US").unwrap();
    assert_eq!(us.administrative_area("co").unwrap().name(), "Colorado");
    assert_eq!(
        us.administrative_area_by_name("new york").unwrap().code(),
        "NY"
    );
    assert_eq!(us.find_administrative_area("Texas").unwrap().code(), "TX");
    assert_eq!(us.find_administrative_area("TX").unwrap().name(), "Texas");
    assert!(us.administrative_area("ZZ").is_none());
    assert!(us.find_administrative_area("Ontario").is_none());

    let japan = Addressing::new().country("JP").unwrap();
    let tokyo = japan.find_administrative_area("東京都").unwrap();
    assert_eq!(tokyo.code(), "Tokyo");
    assert_eq!(tokyo.local_code(), Some("東京都"));
    assert_eq!(tokyo.iso_code(), Some("JP-13"));
    assert_eq!(tokyo.locale(), Some("ja"));
    assert_eq!(japan.administrative_area("tokyo").unwrap(), tokyo);
}

#[test]
fn administrative_area_or_fail_names_the_country_and_code() {
    let canada = Addressing::new().country("CA").unwrap();
    assert_eq!(
        canada.administrative_area_or_fail("ON").unwrap().name(),
        "Ontario"
    );
    assert_eq!(
        canada.administrative_area_or_fail("XX").unwrap_err(),
        Error::AdministrativeAreaNotFound {
            country: "CA".to_owned(),
            code: "XX".to_owned()
        }
    );
}

#[test]
fn countries_without_predefined_areas_have_none() {
    for code in ["DE", "FR", "GB", "NL"] {
        let country = Addressing::new().country(code).unwrap();
        assert!(country.administrative_areas().is_empty(), "{code}");
        assert!(country.administrative_area("anything").is_none(), "{code}");
    }
}

#[test]
fn walks_the_children_of_a_subdivision() {
    let brazil = Addressing::new().country("BR").unwrap();
    let minas = brazil.administrative_area("MG").unwrap();
    assert_eq!(minas.name(), "Minas Gerais");
    assert!(minas.has_children());
    assert!(minas.parent().is_none());

    let belo_horizonte = minas.find_child("Belo Horizonte").unwrap();
    assert_eq!(belo_horizonte.country_code(), "BR");
    assert_eq!(belo_horizonte.parent().unwrap(), &minas);
    assert!(!belo_horizonte.has_children());
    assert!(minas.children().len() > 800, "{}", minas.children().len());
    assert!(
        minas
            .children_list()
            .iter()
            .any(|(_, name)| *name == "Uberlândia")
    );

    let korea = Addressing::new().country("KR").unwrap();
    let seoul = korea.find_administrative_area("서울특별시").unwrap();
    assert_eq!(seoul.code(), "Seoul");
    let gangnam = seoul.find_child("Gangnam-gu").unwrap();
    assert_eq!(gangnam.local_code(), Some("강남구"));
    assert_eq!(gangnam.parent().unwrap().code(), "Seoul");
}

#[test]
fn postal_code_patterns_fall_back_to_the_country() {
    let us = Addressing::new().country("US").unwrap();
    let colorado = us.administrative_area("CO").unwrap();
    assert_eq!(colorado.own_postal_code_pattern(), Some("8[01]"));
    assert_eq!(colorado.postal_code_pattern(), Some("8[01]"));
    assert_eq!(colorado.postal_code_pattern_type(), PatternType::Start);

    let mexico = Addressing::new().country("MX").unwrap();
    let area = mexico
        .administrative_areas()
        .into_iter()
        .find(|area| area.own_postal_code_pattern().is_none());
    if let Some(area) = area {
        assert_eq!(area.postal_code_pattern(), Some("\\d{5}"));
    }

    let china = Addressing::new().country("CN").unwrap();
    let taiwan = china.administrative_area("Taiwan").unwrap();
    assert_eq!(taiwan.postal_code_pattern_type(), PatternType::Full);
}

#[test]
fn compares_subdivisions() {
    let us = Addressing::new().country("US").unwrap();
    let a = us.administrative_area("CA").unwrap();
    let b = us.find_administrative_area("California").unwrap();
    let c = us.administrative_area("NV").unwrap();
    assert!(a.is(Some(&b)));
    assert!(!a.is(Some(&c)));
    assert!(!a.is(None));
}
