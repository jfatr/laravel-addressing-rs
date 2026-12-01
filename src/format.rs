//! Address formats: which fields a country's addresses use, in which layout, and which are
//! required, from Google's libaddressinput as curated by commerceguys/addressing.

use crate::data::{self, FormatData};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::fmt;

/// A field of a postal address.
///
/// The [`as_str`](Self::as_str) names are commerceguys/addressing's, which are also the tokens of
/// a format string (`%addressLine1`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AddressField {
    /// The top-level subdivision: a state, province, prefecture, emirate…
    AdministrativeArea,
    /// The city or town.
    Locality,
    /// A neighborhood, suburb or district inside the locality.
    DependentLocality,
    /// The postal code, ZIP code or PIN.
    PostalCode,
    /// The sorting code, such as the French CEDEX.
    SortingCode,
    /// The first street address line.
    AddressLine1,
    /// The second street address line.
    AddressLine2,
    /// The organization or company.
    Organization,
    /// The given (first) name.
    GivenName,
    /// The additional (middle) name.
    AdditionalName,
    /// The family (last) name.
    FamilyName,
}

impl AddressField {
    /// Every field, in commerceguys/addressing's order.
    pub const ALL: [Self; 11] = [
        Self::AdministrativeArea,
        Self::Locality,
        Self::DependentLocality,
        Self::PostalCode,
        Self::SortingCode,
        Self::AddressLine1,
        Self::AddressLine2,
        Self::Organization,
        Self::GivenName,
        Self::AdditionalName,
        Self::FamilyName,
    ];

    /// The field's name, such as `addressLine1`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::AdministrativeArea => "administrativeArea",
            Self::Locality => "locality",
            Self::DependentLocality => "dependentLocality",
            Self::PostalCode => "postalCode",
            Self::SortingCode => "sortingCode",
            Self::AddressLine1 => "addressLine1",
            Self::AddressLine2 => "addressLine2",
            Self::Organization => "organization",
            Self::GivenName => "givenName",
            Self::AdditionalName => "additionalName",
            Self::FamilyName => "familyName",
        }
    }

    /// The field's name in `snake_case`, such as `address_line1`, as Rust structs and form
    /// inputs usually spell it.
    #[must_use]
    pub const fn snake_case(self) -> &'static str {
        match self {
            Self::AdministrativeArea => "administrative_area",
            Self::Locality => "locality",
            Self::DependentLocality => "dependent_locality",
            Self::PostalCode => "postal_code",
            Self::SortingCode => "sorting_code",
            Self::AddressLine1 => "address_line1",
            Self::AddressLine2 => "address_line2",
            Self::Organization => "organization",
            Self::GivenName => "given_name",
            Self::AdditionalName => "additional_name",
            Self::FamilyName => "family_name",
        }
    }

    /// The field with the given name, in `camelCase` or `snake_case`.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|field| field.as_str() == name || field.snake_case() == name)
    }

    /// The CSS class the HTML formatter gives the field, such as `address-line1`.
    pub(crate) fn class(self) -> String {
        self.snake_case().replace('_', "-")
    }
}

impl fmt::Display for AddressField {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// How a subdivision's postal code pattern applies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PatternType {
    /// The pattern must match the whole postal code.
    Full,
    /// The pattern must match the start of the postal code. Most subdivisions only define the
    /// first digits of their postal codes, so this is the default.
    #[default]
    Start,
}

/// A country's address format.
///
/// ```
/// use laravel_addressing::{AddressField, Addressing};
///
/// let us = Addressing::new().country("US").unwrap();
/// let format = us.address_format();
/// assert_eq!(format.administrative_area_type(), Some("state"));
/// assert_eq!(format.postal_code_type(), Some("zip"));
/// assert!(format.required_fields().contains(&AddressField::PostalCode));
/// ```
#[derive(Clone, Copy)]
pub struct AddressFormat {
    country_code: &'static str,
    data: &'static FormatData,
}

impl fmt::Debug for AddressFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AddressFormat")
            .field("country_code", &self.country_code)
            .field("format", &self.data.format)
            .finish_non_exhaustive()
    }
}

fn fields(names: &[String]) -> Vec<AddressField> {
    names
        .iter()
        .filter_map(|name| AddressField::from_name(name))
        .collect()
}

impl AddressFormat {
    pub(crate) fn of(country_code: &str) -> Option<Self> {
        let (country_code, _) = data::country(country_code)?;
        data::format(country_code).map(|data| Self { country_code, data })
    }

    /// The format of `country_code`, or commerceguys' generic format for an unknown code.
    pub(crate) fn of_or_generic(country_code: &str) -> Self {
        Self::of(country_code).unwrap_or_else(|| Self {
            country_code: "ZZ",
            data: data::generic_format(),
        })
    }

    /// The country's two-letter code.
    #[must_use]
    pub const fn country_code(&self) -> &'static str {
        self.country_code
    }

    /// The locale of the [local format](Self::local_format), such as `ja` for Japan.
    #[must_use]
    pub fn locale(&self) -> Option<&'static str> {
        self.data.locale.as_deref()
    }

    /// The format string, with one line per line of the address and `%field` tokens, such as
    /// `%givenName %familyName\n%organization\n%addressLine1\n…`.
    #[must_use]
    pub fn format(&self) -> &'static str {
        &self.data.format
    }

    /// The format string in the country's own script and order, for countries (such as Japan,
    /// China or Korea) whose addresses are written major-to-minor in the local language.
    #[must_use]
    pub fn local_format(&self) -> Option<&'static str> {
        self.data.local_format.as_deref()
    }

    /// The fields the format uses, in [`AddressField::ALL`] order.
    #[must_use]
    pub fn used_fields(&self) -> Vec<AddressField> {
        AddressField::ALL
            .into_iter()
            .filter(|field| self.data.format.contains(&format!("%{}", field.as_str())))
            .collect()
    }

    /// The fields the format uses, grouped by the line of the format string they appear on.
    #[must_use]
    pub fn grouped_fields(&self) -> Vec<Vec<AddressField>> {
        self.data
            .format
            .lines()
            .map(|line| {
                let mut found: Vec<(usize, AddressField)> = AddressField::ALL
                    .into_iter()
                    .filter_map(|field| {
                        line.find(&format!("%{}", field.as_str()))
                            .map(|index| (index, field))
                    })
                    .collect();
                found.sort_unstable();
                found
                    .into_iter()
                    .map(|(_, field)| field)
                    .collect::<Vec<_>>()
            })
            .filter(|line| !line.is_empty())
            .collect()
    }

    /// The used subdivision fields, top level first: some of the administrative area, the
    /// locality and the dependent locality.
    #[must_use]
    pub fn used_subdivision_fields(&self) -> Vec<AddressField> {
        let used = self.used_fields();
        [
            AddressField::AdministrativeArea,
            AddressField::Locality,
            AddressField::DependentLocality,
        ]
        .into_iter()
        .filter(|field| used.contains(field))
        .collect()
    }

    /// The fields an address of this country must fill. The given and family names are always
    /// required, as in commerceguys/addressing.
    #[must_use]
    pub fn required_fields(&self) -> Vec<AddressField> {
        fields(&self.data.required_fields)
    }

    /// The fields a postal label writes in upper case.
    #[must_use]
    pub fn uppercase_fields(&self) -> Vec<AddressField> {
        fields(&self.data.uppercase_fields)
    }

    fn used(&self, field: AddressField, value: Option<&'static String>) -> Option<&'static str> {
        value
            .filter(|_| self.used_fields().contains(&field))
            .map(String::as_str)
    }

    /// What the country calls its administrative areas: `state`, `province`, `prefecture`,
    /// `emirate`, `county`, `department`, `district`, `do_si`, `island`, `oblast`, `parish` or
    /// `area`. `None` when the format has no administrative area.
    #[must_use]
    pub fn administrative_area_type(&self) -> Option<&'static str> {
        self.used(
            AddressField::AdministrativeArea,
            self.data.administrative_area_type.as_ref(),
        )
    }

    /// What the country calls its localities: `city`, `district`, `post_town` or `suburb`.
    #[must_use]
    pub fn locality_type(&self) -> Option<&'static str> {
        self.used(AddressField::Locality, self.data.locality_type.as_ref())
    }

    /// What the country calls its dependent localities: `district`, `neighborhood`, `suburb`,
    /// `townland` or `village_township`.
    #[must_use]
    pub fn dependent_locality_type(&self) -> Option<&'static str> {
        self.used(
            AddressField::DependentLocality,
            self.data.dependent_locality_type.as_ref(),
        )
    }

    /// What the country calls its postal codes: `postal`, `zip`, `pin` or `eircode`.
    #[must_use]
    pub fn postal_code_type(&self) -> Option<&'static str> {
        self.used(
            AddressField::PostalCode,
            self.data.postal_code_type.as_ref(),
        )
    }

    /// The regular expression the country's postal codes match completely.
    #[must_use]
    pub fn postal_code_pattern(&self) -> Option<&'static str> {
        self.used(
            AddressField::PostalCode,
            self.data.postal_code_pattern.as_ref(),
        )
    }

    pub(crate) fn postal_code_regex(&self) -> Option<&'static Regex> {
        let pattern = self.postal_code_pattern()?;
        data::compiled(&self.data.regex, pattern)
    }

    /// The prefix international mail writes before the postal code, such as `CH-`.
    #[must_use]
    pub fn postal_code_prefix(&self) -> Option<&'static str> {
        self.used(
            AddressField::PostalCode,
            self.data.postal_code_prefix.as_ref(),
        )
    }

    /// How many levels of predefined subdivisions the country has: `0` when there are none,
    /// `1` for administrative areas, `2` with localities, `3` with dependent localities.
    #[must_use]
    pub fn subdivision_depth(&self) -> u8 {
        self.data.subdivision_depth
    }
}
