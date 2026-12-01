//! Whole-address validation of real addresses, as commerceguys' `AddressFormatConstraintValidator`.

use laravel_addressing::{Address, AddressField, AddressValidator, FieldOverrides, Violation};

fn valid(address: &Address) -> Vec<Violation> {
    AddressValidator::new().validate(address)
}

#[test]
fn accepts_real_addresses() {
    let addresses = [
        Address::new("US")
            .with_given_name("Jane")
            .with_family_name("Doe")
            .with_organization("Google LLC")
            .with_address_line1("1600 Amphitheatre Parkway")
            .with_locality("Mountain View")
            .with_administrative_area("CA")
            .with_postal_code("94043"),
        Address::new("US")
            .with_given_name("John")
            .with_family_name("Doe")
            .with_address_line1("1600 Pennsylvania Avenue NW")
            .with_locality("Washington")
            .with_administrative_area("DC")
            .with_postal_code("20500-0003"),
        Address::new("CA")
            .with_given_name("John")
            .with_family_name("Smith")
            .with_address_line1("111 Wellington Street")
            .with_locality("Ottawa")
            .with_administrative_area("ON")
            .with_postal_code("K1A 0A9"),
        Address::new("GB")
            .with_given_name("Prime")
            .with_family_name("Minister")
            .with_address_line1("10 Downing Street")
            .with_locality("London")
            .with_postal_code("SW1A 2AA"),
        Address::new("DE")
            .with_given_name("Max")
            .with_family_name("Mustermann")
            .with_address_line1("Platz der Republik 1")
            .with_locality("Berlin")
            .with_postal_code("11011"),
        Address::new("FR")
            .with_given_name("Marie")
            .with_family_name("Curie")
            .with_address_line1("Rue de Rivoli")
            .with_locality("Paris")
            .with_postal_code("75058")
            .with_sorting_code("CEDEX 01"),
        Address::new("ES")
            .with_given_name("Ana")
            .with_family_name("García")
            .with_address_line1("Calle de Alcalá, 1")
            .with_locality("Madrid")
            .with_administrative_area("Madrid")
            .with_postal_code("28014"),
        Address::new("JP")
            .with_given_name("Taro")
            .with_family_name("Yamada")
            .with_address_line1("1-1 Chiyoda")
            .with_locality("Chiyoda-ku")
            .with_administrative_area("Tokyo")
            .with_postal_code("100-8111"),
        Address::new("BR")
            .with_given_name("João")
            .with_family_name("Silva")
            .with_address_line1("Praça da Liberdade, 1")
            .with_dependent_locality("Funcionários")
            .with_locality("Belo Horizonte")
            .with_administrative_area("MG")
            .with_postal_code("30140-010"),
        Address::new("AU")
            .with_given_name("Bruce")
            .with_family_name("Wayne")
            .with_address_line1("Bennelong Point")
            .with_locality("Sydney")
            .with_administrative_area("NSW")
            .with_postal_code("2000"),
    ];
    for address in &addresses {
        assert_eq!(valid(address), [], "{address:?}");
    }
}

#[test]
fn reports_missing_required_fields() {
    let address = Address::new("US")
        .with_given_name("Jane")
        .with_family_name("Doe")
        .with_address_line1("1600 Amphitheatre Parkway");
    assert_eq!(
        valid(&address),
        [
            Violation::Required(AddressField::Locality),
            Violation::Required(AddressField::AdministrativeArea),
            Violation::Required(AddressField::PostalCode),
        ]
    );
}

#[test]
fn reports_fields_the_format_does_not_use() {
    let address = Address::new("GB")
        .with_given_name("Prime")
        .with_family_name("Minister")
        .with_address_line1("10 Downing Street")
        .with_locality("London")
        .with_postal_code("SW1A 2AA")
        .with_sorting_code("X1");
    assert_eq!(
        valid(&address),
        [Violation::Unused(AddressField::SortingCode)]
    );
}

#[test]
fn reports_unknown_subdivisions() {
    let address = Address::new("US")
        .with_given_name("Jane")
        .with_family_name("Doe")
        .with_address_line1("1 Main St")
        .with_locality("Toronto")
        .with_administrative_area("Ontario")
        .with_postal_code("10001");
    assert_eq!(
        valid(&address),
        [Violation::Invalid(AddressField::AdministrativeArea)]
    );
}

#[test]
fn checks_the_postal_code_against_the_country_and_its_subdivision() {
    let address = |postal_code: &str| {
        Address::new("US")
            .with_given_name("Jane")
            .with_family_name("Doe")
            .with_address_line1("1600 Amphitheatre Parkway")
            .with_locality("Mountain View")
            .with_administrative_area("CA")
            .with_postal_code(postal_code)
    };
    assert_eq!(valid(&address("94043")), []);
    assert_eq!(valid(&address("94043-1351")), []);
    // A New York ZIP code: a valid US code, but not a Californian one.
    assert_eq!(
        valid(&address("10001")),
        [Violation::Invalid(AddressField::PostalCode)]
    );
    assert!(
        AddressValidator::new()
            .extended_postal_code_validation(false)
            .passes(&address("10001"))
    );
    // Not a US ZIP code at all, even though it starts with one.
    assert_eq!(
        valid(&address("94043x")),
        [Violation::Invalid(AddressField::PostalCode)]
    );
    assert_eq!(
        valid(&address("SW1A 2AA")),
        [Violation::Invalid(AddressField::PostalCode)]
    );
}

#[test]
fn checks_postal_codes_of_nested_subdivisions() {
    let address = |postal_code: &str| {
        Address::new("BR")
            .with_given_name("João")
            .with_family_name("Silva")
            .with_address_line1("Praça da Liberdade, 1")
            .with_locality("Belo Horizonte")
            .with_administrative_area("MG")
            .with_postal_code(postal_code)
    };
    assert_eq!(valid(&address("30140-010")), []);
    // A Rio de Janeiro postal code.
    assert_eq!(
        valid(&address("21000-070")),
        [Violation::Invalid(AddressField::PostalCode)]
    );
}

#[test]
fn reports_an_unknown_country() {
    assert_eq!(valid(&Address::new("XX")), [Violation::Country]);
    assert_eq!(valid(&Address::new("")), [Violation::Country]);
    assert_eq!(
        Violation::Country.to_string(),
        "countryCode: This value is not a valid country."
    );
    assert_eq!(
        Violation::Required(AddressField::PostalCode).to_string(),
        "postalCode: This value should not be blank."
    );
}

#[test]
fn field_overrides_change_what_is_required_and_allowed() {
    let address = Address::new("US")
        .with_organization("Google LLC")
        .with_address_line1("1600 Amphitheatre Parkway")
        .with_locality("Mountain View")
        .with_administrative_area("CA");

    let validator = AddressValidator::new().field_overrides(
        FieldOverrides::new()
            .hidden([AddressField::GivenName, AddressField::FamilyName])
            .optional([AddressField::PostalCode]),
    );
    assert_eq!(validator.validate(&address), []);

    let validator = validator.field_overrides(
        FieldOverrides::new()
            .hidden([
                AddressField::GivenName,
                AddressField::FamilyName,
                AddressField::Organization,
            ])
            .optional([AddressField::PostalCode]),
    );
    assert_eq!(
        validator.validate(&address),
        [Violation::Unused(AddressField::Organization)]
    );
}

#[test]
fn deserializes_snake_case_and_camel_case() {
    let snake: Address = serde_json::from_value(serde_json::json!({
        "country_code": "US",
        "address_line1": "1 Main St",
        "postal_code": "62701",
    }))
    .unwrap();
    let camel: Address = serde_json::from_value(serde_json::json!({
        "country": "US",
        "addressLine1": "1 Main St",
        "postalCode": "62701",
    }))
    .unwrap();
    assert_eq!(snake, camel);
    assert_eq!(snake.get(AddressField::AddressLine1), "1 Main St");
}

#[test]
fn subdivision_fields_must_hold_the_exact_code() {
    // As commerceguys' `SubdivisionRepository::get()`: no names, other cases or local codes.
    let address = |country: &str, area: &str, locality: &str, postal_code: &str| {
        Address::new(country)
            .with_given_name("Jane")
            .with_family_name("Doe")
            .with_address_line1("1 Main St")
            .with_locality(locality)
            .with_administrative_area(area)
            .with_postal_code(postal_code)
    };
    let invalid = [Violation::Invalid(AddressField::AdministrativeArea)];
    assert_eq!(valid(&address("US", "DC", "Washington", "20500")), []);
    assert_eq!(
        valid(&address(
            "US",
            "District of Columbia",
            "Washington",
            "20500"
        )),
        invalid
    );
    assert_eq!(
        valid(&address("US", "ca", "Mountain View", "94043")),
        invalid
    );
    assert_eq!(
        valid(&address("JP", "東京都", "Chiyoda-ku", "100-8111")),
        invalid
    );
}

#[test]
fn postal_code_patterns_are_ascii_as_pcre_without_the_u_flag() {
    let address = |postal_code: &str| {
        Address::new("DE")
            .with_given_name("Max")
            .with_family_name("Mustermann")
            .with_address_line1("Platz der Republik 1")
            .with_locality("Berlin")
            .with_postal_code(postal_code)
    };
    assert_eq!(valid(&address("10115")), []);
    assert_eq!(
        valid(&address("９４０４３")),
        [Violation::Invalid(AddressField::PostalCode)]
    );
    let canada = Address::new("CA")
        .with_given_name("John")
        .with_family_name("Smith")
        .with_address_line1("111 Wellington Street")
        .with_locality("Ottawa")
        .with_administrative_area("ON")
        .with_postal_code("k1a 0a9");
    assert_eq!(valid(&canada), [], "case-insensitive, as /i");
}

#[test]
fn a_field_keeps_its_last_override() {
    let address = Address::new("US")
        .with_given_name("Jane")
        .with_family_name("Doe")
        .with_address_line1("1600 Amphitheatre Parkway")
        .with_locality("Mountain View")
        .with_administrative_area("CA")
        .with_postal_code("94043");
    let validate = |overrides: FieldOverrides, address: &Address| {
        AddressValidator::new()
            .field_overrides(overrides)
            .validate(address)
    };

    let hidden = FieldOverrides::new()
        .required([AddressField::Organization])
        .hidden([AddressField::Organization]);
    assert_eq!(validate(hidden.clone(), &address), []);
    assert_eq!(
        validate(hidden, &address.clone().with_organization("ACME")),
        [Violation::Unused(AddressField::Organization)]
    );

    let required = FieldOverrides::new()
        .hidden([AddressField::Organization])
        .required([AddressField::Organization]);
    assert_eq!(
        validate(required, &address),
        [Violation::Required(AddressField::Organization)]
    );
}

/// commerceguys tests every field with PHP's `empty()`, which holds for `"0"`: a required `"0"`
/// is missing, an unused `"0"` is no violation, and a `"0"` subdivision or postal code is not
/// checked against the data.
#[test]
fn zero_counts_as_empty() {
    let address = Address::new("US")
        .with_given_name("Jane")
        .with_family_name("Doe")
        .with_address_line1("0")
        .with_locality("Mountain View")
        .with_administrative_area("0")
        .with_postal_code("0")
        .with_sorting_code("0")
        .with_dependent_locality("0");
    assert_eq!(
        valid(&address),
        [
            Violation::Required(AddressField::AddressLine1),
            Violation::Required(AddressField::AdministrativeArea),
            Violation::Required(AddressField::PostalCode),
        ],
    );
}
