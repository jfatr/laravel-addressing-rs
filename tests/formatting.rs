//! Formatting real addresses, compared with the output of commerceguys/addressing's PHP
//! `DefaultFormatter` and `PostalLabelFormatter` for the same addresses
//! (`tests/fixtures/php_formatter.php` generates `php_formatter.json`).

use laravel_addressing::{Address, Addressing, Formatter};
use serde_json::Value;

/// The same addresses as `tests/fixtures/php_formatter.php`, keyed alike.
#[allow(clippy::too_many_lines)]
fn addresses() -> Vec<(&'static str, Address)> {
    vec![
        (
            "us",
            Address::new("US")
                .with_given_name("Jane")
                .with_family_name("Doe")
                .with_organization("Google LLC")
                .with_address_line1("1600 Amphitheatre Parkway")
                .with_locality("Mountain View")
                .with_administrative_area("CA")
                .with_postal_code("94043"),
        ),
        (
            "ca",
            Address::new("CA")
                .with_given_name("John")
                .with_family_name("Smith")
                .with_address_line1("111 Wellington Street")
                .with_locality("Ottawa")
                .with_administrative_area("ON")
                .with_postal_code("K1A 0A9"),
        ),
        (
            "gb",
            Address::new("GB")
                .with_given_name("Prime")
                .with_family_name("Minister")
                .with_address_line1("10 Downing Street")
                .with_locality("London")
                .with_postal_code("SW1A 2AA"),
        ),
        (
            "de",
            Address::new("DE")
                .with_organization("Deutscher Bundestag")
                .with_given_name("Max")
                .with_family_name("Mustermann")
                .with_address_line1("Platz der Republik 1")
                .with_locality("Berlin")
                .with_postal_code("11011"),
        ),
        (
            "fr",
            Address::new("FR")
                .with_given_name("Marie")
                .with_family_name("Curie")
                .with_organization("Musée du Louvre")
                .with_address_line1("Rue de Rivoli")
                .with_locality("Paris")
                .with_postal_code("75058")
                .with_sorting_code("CEDEX 01"),
        ),
        (
            "es",
            Address::new("ES")
                .with_given_name("Ana")
                .with_family_name("García")
                .with_address_line1("Calle de Alcalá, 1")
                .with_locality("Madrid")
                .with_administrative_area("Madrid")
                .with_postal_code("28014"),
        ),
        (
            "jp",
            Address::new("JP")
                .with_locale("ja")
                .with_given_name("太郎")
                .with_family_name("山田")
                .with_address_line1("千代田1-1")
                .with_locality("千代田区")
                .with_administrative_area("Tokyo")
                .with_postal_code("100-8111"),
        ),
        (
            "jp_en",
            Address::new("JP")
                .with_given_name("Taro")
                .with_family_name("Yamada")
                .with_address_line1("1-1 Chiyoda")
                .with_locality("Chiyoda-ku")
                .with_administrative_area("Tokyo")
                .with_postal_code("100-8111"),
        ),
        (
            "br",
            Address::new("BR")
                .with_given_name("João")
                .with_family_name("Silva")
                .with_address_line1("Praça da Liberdade, 1")
                .with_dependent_locality("Funcionários")
                .with_locality("Belo Horizonte")
                .with_administrative_area("MG")
                .with_postal_code("30140-010"),
        ),
        (
            "ch",
            Address::new("CH")
                .with_given_name("Heidi")
                .with_family_name("Müller")
                .with_address_line1("Bundesplatz 3")
                .with_locality("Bern")
                .with_postal_code("3005"),
        ),
        (
            "us_name",
            Address::new("US")
                .with_given_name("Jane")
                .with_family_name("Doe")
                .with_address_line1("1 Infinite Loop")
                .with_locality("Cupertino")
                .with_administrative_area("california")
                .with_postal_code("95014"),
        ),
        (
            "ch_no_postal_code",
            Address::new("CH")
                .with_given_name("Heidi")
                .with_family_name("Müller")
                .with_address_line1("Bundesplatz 3")
                .with_locality("Bern"),
        ),
        (
            "tab",
            Address::new("US")
                .with_given_name("Jane\t Doe")
                .with_address_line1("12\tMain St")
                .with_locality("Springfield")
                .with_administrative_area("IL")
                .with_postal_code("62701"),
        ),
        (
            "carriage_return",
            Address::new("US")
                .with_address_line1("1 Main St\rSuite 2")
                .with_locality("Springfield")
                .with_administrative_area("IL")
                .with_postal_code("62701"),
        ),
        (
            "zero",
            Address::new("US")
                .with_given_name("0")
                .with_family_name("Doe")
                .with_address_line1("1 Main St")
                .with_address_line2("0")
                .with_locality("Springfield")
                .with_administrative_area("IL")
                .with_postal_code("62701"),
        ),
        (
            "xss",
            Address::new("US")
                .with_given_name("<b>Jane</b>")
                .with_family_name("O'Brien & Co")
                .with_address_line1("1 Main St")
                .with_locality("Springfield")
                .with_administrative_area("IL")
                .with_postal_code("62701"),
        ),
    ]
}

#[test]
fn matches_the_php_formatters() {
    let expected: Value =
        serde_json::from_str(include_str!("fixtures/php_formatter.json")).unwrap();
    for (key, address) in addresses() {
        let expected = &expected[key];
        let cases = [
            ("text", Formatter::new().html(false).format(&address)),
            (
                "text_es",
                Formatter::new().html(false).locale("es").format(&address),
            ),
            ("html", Formatter::new().format(&address)),
            (
                "html_bare",
                Formatter::new()
                    .html_attributes(Vec::<(String, String)>::new())
                    .format(&address),
            ),
            (
                "label_us",
                Formatter::postal_label().format_label(&address, "US"),
            ),
            (
                "label_fr",
                Formatter::postal_label()
                    .locale("fr")
                    .format_label(&address, "FR"),
            ),
        ];
        for (variant, actual) in cases {
            assert_eq!(
                actual,
                expected[variant].as_str().unwrap(),
                "{key}.{variant}"
            );
        }
    }
}

#[test]
fn writes_only_exact_subdivision_codes_as_codes() {
    // As commerceguys' `SubdivisionRepository::get()`, only the exact code is a predefined
    // subdivision; a name or another case is written as given.
    let address = |area: &str| {
        Address::new("US")
            .with_address_line1("1 Infinite Loop")
            .with_locality("Cupertino")
            .with_administrative_area(area)
            .with_postal_code("95014")
    };
    let text = Formatter::new().html(false);
    assert_eq!(
        text.format(&address("CA")),
        "1 Infinite Loop\nCupertino, CA 95014\nUnited States"
    );
    assert_eq!(
        text.format(&address("California")),
        "1 Infinite Loop\nCupertino, California 95014\nUnited States"
    );
}

#[test]
fn the_service_names_the_country_in_its_locale() {
    let address = Address::new("DE")
        .with_given_name("Max")
        .with_family_name("Mustermann")
        .with_address_line1("Platz der Republik 1")
        .with_locality("Berlin")
        .with_postal_code("11011");
    assert_eq!(
        Addressing::new().locale("de").format(&address),
        "Max Mustermann\nPlatz der Republik 1\n11011 Berlin\nDeutschland"
    );
}

#[test]
fn customizes_the_html_wrapper() {
    let address = Address::new("GB")
        .with_address_line1("221B Baker Street")
        .with_locality("London")
        .with_postal_code("NW1 6XE");
    assert_eq!(
        Formatter::new()
            .html_tag("address")
            .html_attributes([("class", "postal")])
            .format(&address),
        "<address class=\"postal\">\n<span class=\"address-line1\">221B Baker Street</span><br>\n\
         <span class=\"locality\">London</span><br>\n<span class=\"postal-code\">NW1 6XE</span><br>\n\
         <span class=\"country\">United Kingdom</span>\n</address>"
    );
}

#[test]
fn unknown_countries_use_the_generic_format() {
    let address = Address::new("XX")
        .with_address_line1("1 Nowhere Road")
        .with_locality("Atlantis");
    assert_eq!(
        Formatter::new().html(false).format(&address),
        "1 Nowhere Road\nAtlantis\nXX"
    );
}
