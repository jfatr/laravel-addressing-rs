//! Whole-address validation against the country's address format, as commerceguys/addressing's
//! `AddressFormatConstraintValidator`.

use crate::address;
use crate::subdivision::{self, Subdivision};
use crate::{Address, AddressField, AddressFormat, Country, PatternType};
use std::collections::BTreeMap;
use std::fmt;

/// Changes to which fields an address format uses and requires, as commerceguys' `FieldOverrides`.
///
/// ```
/// use laravel_addressing::{AddressField, FieldOverrides};
///
/// // A shipping address form without name fields.
/// let overrides = FieldOverrides::new()
///     .hidden([AddressField::GivenName, AddressField::AdditionalName, AddressField::FamilyName])
///     .required([AddressField::Organization]);
/// ```
///
/// Each field has at most one override, as in commerceguys' `FieldOverrides`: giving a field
/// another one replaces the first (`.required([f]).hidden([f])` hides `f`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FieldOverrides {
    overrides: BTreeMap<AddressField, Override>,
}

/// The override of one field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Override {
    Hidden,
    Optional,
    Required,
}

impl FieldOverrides {
    /// No overrides: the address format decides.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Fields the form doesn't show: they are neither required nor validated, and must be blank.
    /// Replaces any earlier override of these fields.
    #[must_use]
    pub fn hidden(self, fields: impl IntoIterator<Item = AddressField>) -> Self {
        self.with(fields, Override::Hidden)
    }

    /// Fields that aren't required even when the format requires them. Replaces any earlier
    /// override of these fields.
    #[must_use]
    pub fn optional(self, fields: impl IntoIterator<Item = AddressField>) -> Self {
        self.with(fields, Override::Optional)
    }

    /// Fields that are required even when the format doesn't require them. Replaces any earlier
    /// override of these fields.
    #[must_use]
    pub fn required(self, fields: impl IntoIterator<Item = AddressField>) -> Self {
        self.with(fields, Override::Required)
    }

    fn with(mut self, fields: impl IntoIterator<Item = AddressField>, kind: Override) -> Self {
        for field in fields {
            self.overrides.insert(field, kind);
        }
        self
    }

    fn is(&self, field: AddressField, kind: Override) -> bool {
        self.overrides.get(&field) == Some(&kind)
    }

    /// The fields the format requires, without the optional and hidden ones and with the
    /// required ones, as `AddressFormatHelper::getRequiredFields()`.
    #[must_use]
    pub fn required_fields(&self, format: &AddressFormat) -> Vec<AddressField> {
        let mut fields: Vec<AddressField> = format
            .required_fields()
            .into_iter()
            .filter(|field| {
                !self.is(*field, Override::Optional) && !self.is(*field, Override::Hidden)
            })
            .collect();
        for (field, kind) in &self.overrides {
            if *kind == Override::Required && !fields.contains(field) {
                fields.push(*field);
            }
        }
        fields
    }

    /// Whether the form hides `field`.
    #[must_use]
    pub fn is_hidden(&self, field: AddressField) -> bool {
        self.is(field, Override::Hidden)
    }
}

/// Why an address isn't valid.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Violation {
    /// The country code is missing or isn't a known country.
    Country,
    /// A field the country (or the overrides) requires is blank.
    Required(AddressField),
    /// A field the country's format doesn't use (or the overrides hide) is filled.
    Unused(AddressField),
    /// A subdivision that isn't one of the country's, or a postal code that doesn't match its
    /// pattern.
    Invalid(AddressField),
}

impl Violation {
    /// The field the violation is about; `None` for the country.
    #[must_use]
    pub const fn field(&self) -> Option<AddressField> {
        match self {
            Self::Country => None,
            Self::Required(field) | Self::Unused(field) | Self::Invalid(field) => Some(*field),
        }
    }

    /// The violation's message, as commerceguys' constraint messages.
    #[must_use]
    pub const fn message(&self) -> &'static str {
        match self {
            Self::Country => "This value is not a valid country.",
            Self::Required(_) => "This value should not be blank.",
            Self::Unused(_) => "This value should be blank.",
            Self::Invalid(_) => "This value is invalid.",
        }
    }
}

impl fmt::Display for Violation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.field() {
            Some(field) => write!(f, "{field}: {}", self.message()),
            None => write!(f, "countryCode: {}", self.message()),
        }
    }
}

/// Validates whole addresses against their country's address format, as commerceguys'
/// `AddressFormatConstraint`.
///
/// It checks that required fields are filled, that fields the format doesn't use are blank,
/// that each subdivision field of a country with predefined subdivisions holds the exact code of
/// one (`CA`, not `California` or `ca`, as commerceguys' `SubdivisionRepository::get()`), and that
/// the postal code matches the country's pattern and, with extended validation (the default),
/// the pattern of the subdivisions it belongs to.
///
/// Unlike commerceguys' `AddressFormatConstraint` alone, it also requires a known country, as its
/// `CountryConstraint` together with `NotBlank` would: an empty or unknown `country_code` is
/// [`Violation::Country`] (`AddressFormatConstraint` alone skips an empty country and validates an
/// unknown one against the generic format).
///
/// ```
/// use laravel_addressing::{Address, AddressField, AddressValidator, Violation};
///
/// let address = Address::new("US")
///     .with_given_name("Jane")
///     .with_family_name("Doe")
///     .with_address_line1("1600 Amphitheatre Parkway")
///     .with_locality("Mountain View")
///     .with_administrative_area("CA")
///     .with_postal_code("10001"); // A New York ZIP code.
///
/// assert_eq!(
///     AddressValidator::new().validate(&address),
///     [Violation::Invalid(AddressField::PostalCode)],
/// );
/// ```
#[derive(Debug, Clone)]
pub struct AddressValidator {
    overrides: FieldOverrides,
    extended_postal_code_validation: bool,
}

impl Default for AddressValidator {
    fn default() -> Self {
        Self::new()
    }
}

impl AddressValidator {
    /// A validator with no field overrides and extended postal code validation.
    #[must_use]
    pub fn new() -> Self {
        Self {
            overrides: FieldOverrides::new(),
            extended_postal_code_validation: true,
        }
    }

    /// Validate with these field overrides.
    #[must_use]
    pub fn field_overrides(mut self, overrides: FieldOverrides) -> Self {
        self.overrides = overrides;
        self
    }

    /// Whether the postal code must also match the patterns of its subdivisions, such as `9[0-6]`
    /// for California. On by default.
    #[must_use]
    pub const fn extended_postal_code_validation(mut self, extended: bool) -> Self {
        self.extended_postal_code_validation = extended;
        self
    }

    /// The address's violations; empty when the address is valid.
    #[must_use]
    pub fn validate(&self, address: &Address) -> Vec<Violation> {
        let Some(country) = Country::load(&address.country_code.to_uppercase(), "en") else {
            return vec![Violation::Country];
        };
        let format = country.address_format();
        let used: Vec<AddressField> = format
            .used_fields()
            .into_iter()
            .filter(|field| !self.overrides.is_hidden(*field))
            .collect();

        let mut violations = Vec::new();
        for field in self.overrides.required_fields(&format) {
            if address::is_empty(address.get(field)) {
                violations.push(Violation::Required(field));
            }
        }
        for field in AddressField::ALL {
            if !used.contains(&field) && !address::is_empty(address.get(field)) {
                violations.push(Violation::Unused(field));
            }
        }

        let subdivisions = self.validate_subdivisions(address, &country, &format, &mut violations);
        if used.contains(&AddressField::PostalCode)
            && !self.valid_postal_code(&address.postal_code, &subdivisions, &format)
        {
            violations.push(Violation::Invalid(AddressField::PostalCode));
        }
        violations
    }

    /// Whether the address has no violations.
    #[must_use]
    pub fn passes(&self, address: &Address) -> bool {
        self.validate(address).is_empty()
    }

    fn validate_subdivisions(
        &self,
        address: &Address,
        country: &Country,
        format: &AddressFormat,
        violations: &mut Vec<Violation>,
    ) -> Vec<Subdivision> {
        if format.subdivision_depth() < 1 {
            return Vec::new();
        }
        let mut subdivisions: Vec<Subdivision> = Vec::new();
        for field in format.used_subdivision_fields() {
            let value = address.get(field);
            if address::is_empty(value) || self.overrides.is_hidden(field) {
                break;
            }
            let candidates = match subdivisions.last() {
                Some(parent) => parent.children(),
                None => country.administrative_areas(),
            };
            let Some(found) = subdivision::by_exact_code(candidates, value) else {
                violations.push(Violation::Invalid(field));
                break;
            };
            let has_children = found.has_children();
            subdivisions.push(found);
            if !has_children {
                break;
            }
        }
        subdivisions
    }

    fn valid_postal_code(
        &self,
        postal_code: &str,
        subdivisions: &[Subdivision],
        format: &AddressFormat,
    ) -> bool {
        if address::is_empty(postal_code) {
            return true;
        }
        let mut full = format.postal_code_regex();
        let mut start = None;
        if self.extended_postal_code_validation {
            for subdivision in subdivisions {
                if let Some(regex) = subdivision.own_postal_code_regex() {
                    match subdivision.postal_code_pattern_type() {
                        PatternType::Full => full = Some(regex),
                        PatternType::Start => start = Some(regex),
                    }
                }
            }
        }
        full.is_none_or(|regex| matches_fully(regex, postal_code))
            && start.is_none_or(|regex| matches_start(regex, postal_code))
    }
}

/// Whether the first match is the whole value, as the PHP validator compares `$matches[0]`.
pub(crate) fn matches_fully(regex: &regex::Regex, value: &str) -> bool {
    regex
        .find(value)
        .is_some_and(|found| found.start() == 0 && found.end() == value.len())
}

/// Whether the first match starts the value.
pub(crate) fn matches_start(regex: &regex::Regex, value: &str) -> bool {
    regex.find(value).is_some_and(|found| found.start() == 0)
}
