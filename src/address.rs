//! A postal address value.

use crate::AddressField;
use laravel::validation::Validate;
use serde::{Deserialize, Serialize};

/// A postal address, with commerceguys/addressing's fields.
///
/// Fields are plain strings, and an empty string means the address leaves the field out. Serde
/// reads and writes `snake_case` names and also accepts commerceguys' `camelCase` names (and
/// `country` for the country code), so a request body can deserialize straight into it.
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
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, Validate)]
#[serde(default)]
#[non_exhaustive]
pub struct Address {
    /// The two-letter country code, such as `US`.
    #[serde(alias = "countryCode", alias = "country")]
    pub country_code: String,
    /// The administrative area: a subdivision code (`CA`) or name (`California`).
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
