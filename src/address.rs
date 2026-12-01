//! A postal address value.

use crate::AddressField;
use laravel::validation::Validate;
use serde::{Deserialize, Deserializer, Serialize};

/// A postal address, with commerceguys/addressing's fields.
///
/// Fields are plain strings, and an empty string means the address leaves the field out. Serde
/// reads and writes `snake_case` names and also accepts commerceguys' `camelCase` names (and
/// `country` for the country code), so a request body can deserialize straight into it. A field
/// may arrive as a string or as `null` (empty, as a blank form field arrives). A value of another
/// type is rejected where the format keeps types (JSON and laravel-rust requests reject numbers,
/// booleans, lists and objects), while a format that reads every scalar as text, such as YAML,
/// keeps it as text, as for any `String` field. The same field under two names is an error. In RON, which reads `null` as an `Option`, read an
/// address back with the `IMPLICIT_SOME` extension.
///
/// It implements laravel-rust's `Validate` without rules of its own, so it can be a field of a
/// validated input struct; check it there with [`ValidAddress`](crate::rules::ValidAddress).
///
/// ```
/// use laravel_addressing::Address;
///
/// let address = Address::new("US")
///     .with_given_name("Jane")
///     .with_family_name("Doe")
///     .with_address_line1("1600 Amphitheatre Parkway")
///     .with_locality("Mountain View")
///     .with_administrative_area("CA")
///     .with_postal_code("94043");
/// assert_eq!(address.country_code, "US");
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Validate)]
#[serde(default)]
#[non_exhaustive]
pub struct Address {
    /// The two-letter country code, such as `US`.
    #[serde(alias = "countryCode", alias = "country")]
    pub country_code: String,
    /// The administrative area: the code of a predefined subdivision (`CA`), which the formatter
    /// and [`AddressValidator`](crate::AddressValidator) look up exactly, or free text where the
    /// country has none.
    #[serde(alias = "administrativeArea")]
    pub administrative_area: String,
    /// The locality (city).
    pub locality: String,
    /// The dependent locality (neighborhood, suburb, district).
    #[serde(alias = "dependentLocality")]
    pub dependent_locality: String,
    /// The postal code.
    #[serde(alias = "postalCode")]
    pub postal_code: String,
    /// The sorting code, such as a French CEDEX.
    #[serde(alias = "sortingCode")]
    pub sorting_code: String,
    /// The first address line.
    #[serde(alias = "addressLine1")]
    pub address_line1: String,
    /// The second address line.
    #[serde(alias = "addressLine2")]
    pub address_line2: String,
    /// The organization.
    pub organization: String,
    /// The given name.
    #[serde(alias = "givenName")]
    pub given_name: String,
    /// The additional name.
    #[serde(alias = "additionalName")]
    pub additional_name: String,
    /// The family name.
    #[serde(alias = "familyName")]
    pub family_name: String,
    /// The locale the address is written in, such as `ja` for an address in Japanese script.
    /// The formatter uses the country's local format when it matches.
    pub locale: String,
}

macro_rules! setters {
    ($($field:ident => $setter:ident),* $(,)?) => {
        $(
            #[doc = concat!("Sets `", stringify!($field), "`.")]
            #[must_use]
            pub fn $setter(mut self, value: impl Into<String>) -> Self {
                self.$field = value.into();
                self
            }
        )*
    };
}

/// Whether a field value counts as empty for commerceguys' formatter and validator, which test
/// it with PHP's `empty()`: `""` and `"0"` both do.
pub(crate) fn is_empty(value: &str) -> bool {
    value.is_empty() || value == "0"
}

impl Address {
    /// An empty address in the country with `country_code`.
    #[must_use]
    pub fn new(country_code: impl Into<String>) -> Self {
        Self {
            country_code: country_code.into(),
            ..Self::default()
        }
    }

    setters! {
        country_code => with_country_code,
        administrative_area => with_administrative_area,
        locality => with_locality,
        dependent_locality => with_dependent_locality,
        postal_code => with_postal_code,
        sorting_code => with_sorting_code,
        address_line1 => with_address_line1,
        address_line2 => with_address_line2,
        organization => with_organization,
        given_name => with_given_name,
        additional_name => with_additional_name,
        family_name => with_family_name,
        locale => with_locale,
    }

    /// The value of `field`, empty when the address leaves it out.
    #[must_use]
    pub fn get(&self, field: AddressField) -> &str {
        match field {
            AddressField::AdministrativeArea => &self.administrative_area,
            AddressField::Locality => &self.locality,
            AddressField::DependentLocality => &self.dependent_locality,
            AddressField::PostalCode => &self.postal_code,
            AddressField::SortingCode => &self.sorting_code,
            AddressField::AddressLine1 => &self.address_line1,
            AddressField::AddressLine2 => &self.address_line2,
            AddressField::Organization => &self.organization,
            AddressField::GivenName => &self.given_name,
            AddressField::AdditionalName => &self.additional_name,
            AddressField::FamilyName => &self.family_name,
        }
    }

    /// Sets the value of `field`.
    pub fn set(&mut self, field: AddressField, value: impl Into<String>) {
        let slot = match field {
            AddressField::AdministrativeArea => &mut self.administrative_area,
            AddressField::Locality => &mut self.locality,
            AddressField::DependentLocality => &mut self.dependent_locality,
            AddressField::PostalCode => &mut self.postal_code,
            AddressField::SortingCode => &mut self.sorting_code,
            AddressField::AddressLine1 => &mut self.address_line1,
            AddressField::AddressLine2 => &mut self.address_line2,
            AddressField::Organization => &mut self.organization,
            AddressField::GivenName => &mut self.given_name,
            AddressField::AdditionalName => &mut self.additional_name,
            AddressField::FamilyName => &mut self.family_name,
        };
        *slot = value.into();
    }
}

/// Reads an address field as the string [`Address`] serializes it as. A human-readable format
/// (JSON, XML, YAML, laravel-rust's request decoding) may also send `null`, read as empty, as
/// laravel-rust's `ConvertEmptyStringsToNull` sends a blank form field; a binary format
/// (bincode, postcard) gets exactly the string it stored.
fn text<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    if deserializer.is_human_readable() {
        deserializer.deserialize_option(OptionalText)
    } else {
        String::deserialize(deserializer)
    }
}

/// `null` as empty, or the text: what `Option<String>` reads, plus a string or bytes handed over
/// directly (as serde's own value deserializers do), as the derived `String` reads them.
struct OptionalText;

impl<'de> serde::de::Visitor<'de> for OptionalText {
    type Value = String;

    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("a string or null")
    }

    fn visit_none<E: serde::de::Error>(self) -> Result<String, E> {
        Ok(String::new())
    }

    fn visit_unit<E: serde::de::Error>(self) -> Result<String, E> {
        Ok(String::new())
    }

    fn visit_some<D: Deserializer<'de>>(self, deserializer: D) -> Result<String, D::Error> {
        String::deserialize(deserializer)
    }

    fn visit_str<E: serde::de::Error>(self, value: &str) -> Result<String, E> {
        Ok(value.to_owned())
    }

    fn visit_string<E: serde::de::Error>(self, value: String) -> Result<String, E> {
        Ok(value)
    }

    fn visit_bytes<E: serde::de::Error>(self, value: &[u8]) -> Result<String, E> {
        std::str::from_utf8(value)
            .map(str::to_owned)
            .map_err(|_| E::invalid_value(serde::de::Unexpected::Bytes(value), &self))
    }

    fn visit_byte_buf<E: serde::de::Error>(self, value: Vec<u8>) -> Result<String, E> {
        String::from_utf8(value).map_err(|error| {
            E::invalid_value(serde::de::Unexpected::Bytes(error.as_bytes()), &self)
        })
    }
}

impl<'de> Deserialize<'de> for Address {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        AddressInput::deserialize(deserializer).map(Self::from)
    }
}

/// What [`Address`] deserializes from: its fields, names and aliases, each read with [`text`].
/// (laravel-rust's `Validate` derive on `Address` doesn't accept `deserialize_with`.)
#[derive(Default, Deserialize)]
#[serde(default)]
struct AddressInput {
    #[serde(alias = "countryCode", alias = "country")]
    #[serde(deserialize_with = "text")]
    country_code: String,
    #[serde(alias = "administrativeArea")]
    #[serde(deserialize_with = "text")]
    administrative_area: String,
    #[serde(deserialize_with = "text")]
    locality: String,
    #[serde(alias = "dependentLocality")]
    #[serde(deserialize_with = "text")]
    dependent_locality: String,
    #[serde(alias = "postalCode")]
    #[serde(deserialize_with = "text")]
    postal_code: String,
    #[serde(alias = "sortingCode")]
    #[serde(deserialize_with = "text")]
    sorting_code: String,
    #[serde(alias = "addressLine1")]
    #[serde(deserialize_with = "text")]
    address_line1: String,
    #[serde(alias = "addressLine2")]
    #[serde(deserialize_with = "text")]
    address_line2: String,
    #[serde(deserialize_with = "text")]
    organization: String,
    #[serde(alias = "givenName")]
    #[serde(deserialize_with = "text")]
    given_name: String,
    #[serde(alias = "additionalName")]
    #[serde(deserialize_with = "text")]
    additional_name: String,
    #[serde(alias = "familyName")]
    #[serde(deserialize_with = "text")]
    family_name: String,
    #[serde(deserialize_with = "text")]
    locale: String,
}

impl From<AddressInput> for Address {
    fn from(input: AddressInput) -> Self {
        Self {
            country_code: input.country_code,
            administrative_area: input.administrative_area,
            locality: input.locality,
            dependent_locality: input.dependent_locality,
            postal_code: input.postal_code,
            sorting_code: input.sorting_code,
            address_line1: input.address_line1,
            address_line2: input.address_line2,
            organization: input.organization,
            given_name: input.given_name,
            additional_name: input.additional_name,
            family_name: input.family_name,
            locale: input.locale,
        }
    }
}
