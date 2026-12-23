//! Validation rules for laravel-rust, as the PHP package's validator extensions and rule objects.
//!
//! | PHP rule string | PHP rule object | Rust rule |
//! |---|---|---|
//! | `country` | `LooseCountryRule` | [`Country`] |
//! | `country_code` | `CountryCodeRule` | [`CountryCode`] |
//! | `country_name` | `CountryNameRule` | [`CountryName`] |
//! | `administrative_area[:country]` | `LooseAdministrativeAreaRule` | [`AdministrativeArea`] |
//! | `administrative_area_code[:country]` | `AdministrativeAreaCodeRule` | [`AdministrativeAreaCode`] |
//! | `administrative_area_name[:country]` | `AdministrativeAreaNameRule` | [`AdministrativeAreaName`] |
//! | `postal_code[:country,state]` | `PostalCodeRule` | [`PostalCode`] |
//! | — | — | [`ValidAddress`], a whole address object |
//!
//! Use them in `#[validate(..)]` like any custom rule, or with `Rule::custom` in a
//! [`Rules`](laravel::validation::Rules) builder:
//!
//! ```
//! use laravel::validation::Validate;
//! use laravel_addressing::rules::{AdministrativeArea, Country, PostalCode};
//!
//! #[derive(serde::Deserialize, Validate)]
//! struct StoreAddress {
//!     #[validate(required, Country)]
//!     country: String,
//!     #[validate(required, AdministrativeArea::new())]
//!     state: String,
//!     #[validate(required, PostalCode::new())]
//!     postal_code: String,
//! }
//! ```
//!
//! Like every custom rule, they skip a missing or blank field: add `required` where the field
//! must be filled. Names are compared in the locale of the application's [`Addressing`]
//! service (see [`addressing`](crate::addressing)): the request's current language, unless the
//! configuration fixes one.
//!
//! The messages are translated by their English text, as any laravel-rust message, and so are the
//! words they fill in, such as `state` or `zip code` for `:type`.

use crate::validator::{matches_fully, matches_start};
use crate::{Address, AddressField, AddressValidator, Addressing, FieldOverrides, PatternType};
use laravel::context::Context;
use laravel::lang;
use laravel::validation::{Field, InputValue, Message, RuleError, ValidationRule};
use std::future::{Future, ready};

/// The submitted text of a field: a string, or a number written as text, as PHP's `(string)`.
fn text(value: Option<&InputValue>) -> Option<String> {
    let value = value?;
    value
        .as_str()
        .map(str::to_owned)
        .or_else(|| value.as_number().map(ToString::to_string))
}

/// The country named by another field, by code or name.
async fn country_of(field: &Field<'_>, name: &str) -> Option<crate::Country> {
    let value = text(field.get(name)).filter(|value| !value.is_empty())?;
    crate::addressing().await.find_country(&value)
}

/// `text` in the current language, or as written outside the application, where `lang::get!`
/// panics. A rejected message's own template is translated by the framework, but not the words it
/// fills in.
fn translate(text: &str) -> String {
    if Context::current().is_some() {
        lang::get!(text)
    } else {
        text.to_owned()
    }
}

fn area_type(country: Option<&crate::Country>) -> String {
    let kind = country
        .and_then(crate::Country::administrative_area_label)
        .unwrap_or("administrative area");
    translate(&kind.replace('_', " "))
}

/// The value is a country's two-letter code, in any letter case, as `country_code`.
#[derive(Debug, Clone, Copy, Default)]
pub struct CountryCode;

impl ValidationRule for CountryCode {
    fn validate(&self, field: &Field<'_>) -> impl Future<Output = Result<(), RuleError>> + Send {
        ready(match text(field.value) {
            Some(value) if Addressing::new().country(&value).is_some() => Ok(()),
            _ => Err(field.reject("The :attribute field is not a valid country code.")),
        })
    }
}

/// The value is a country's name in the application's locale, in any letter case, as
/// `country_name`.
#[derive(Debug, Clone, Copy, Default)]
pub struct CountryName;

impl ValidationRule for CountryName {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let addressing = crate::addressing().await;
        match text(field.value) {
            Some(value) if addressing.country_by_name(&value).is_some() => Ok(()),
            _ => Err(field.reject("The :attribute field is not a valid country name.")),
        }
    }
}

/// The value is a country's code or name, as `country`.
#[derive(Debug, Clone, Copy, Default)]
pub struct Country;

impl ValidationRule for Country {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let addressing = crate::addressing().await;
        match text(field.value) {
            Some(value) if addressing.find_country(&value).is_some() => Ok(()),
            _ => Err(field.reject("The :attribute field is not a valid country.")),
        }
    }
}

macro_rules! area_rule {
    ($(#[$doc:meta])* $name:ident, $message:literal, $matches:expr) => {
        $(#[$doc])*
        #[derive(Debug, Clone)]
        pub struct $name {
            country_field: String,
        }

        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }

        impl $name {
            /// The rule, reading the country (a code or a name) from the `country` field.
            #[must_use]
            pub fn new() -> Self {
                Self {
                    country_field: "country".to_owned(),
                }
            }

            /// Read the country from `field` instead, as the rule string's first parameter.
            /// The name resolves relative to the object that declares the rule.
            #[must_use]
            pub fn country_field(mut self, field: impl Into<String>) -> Self {
                self.country_field = field.into();
                self
            }
        }

        impl ValidationRule for $name {
            async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
                let country = country_of(field, &self.country_field).await;
                let value = text(field.value);
                let valid = match (&country, value) {
                    // A country without predefined administrative areas accepts any value.
                    (Some(country), Some(_)) if country.administrative_areas().is_empty() => true,
                    (Some(country), Some(value)) => {
                        let matches: fn(&crate::Country, &str) -> bool = $matches;
                        matches(country, &value)
                    }
                    _ => false,
                };
                if valid {
                    Ok(())
                } else {
                    Err(field.reject(
                        Message::new($message).with("type", area_type(country.as_ref())),
                    ))
                }
            }
        }
    };
}

area_rule!(
    /// The value is the code of an administrative area (state, province…) of the country in
    /// another field, as `administrative_area_code`. A country without predefined administrative
    /// areas accepts any value; a missing or unknown country fails.
    AdministrativeAreaCode,
    "The :attribute field is not a valid :type code.",
    |country, value| country.administrative_area(value).is_some()
);

area_rule!(
    /// The value is the name of an administrative area of the country in another field, as
    /// `administrative_area_name`.
    AdministrativeAreaName,
    "The :attribute field is not a valid :type name.",
    |country, value| country.administrative_area_by_name(value).is_some()
);

area_rule!(
    /// The value is the code or name of an administrative area of the country in another field,
    /// as `administrative_area`. Local codes and names, such as `東京都`, also match.
    AdministrativeArea,
    "The :attribute field is not a valid :type.",
    |country, value| country.find_administrative_area(value).is_some()
);

/// The value is a postal code of the country in another field and, when the administrative area
/// field names one of its administrative areas, of that area, as `postal_code`.
///
/// The country's pattern must match the whole value; an administrative area's pattern must match
/// the start of it (most define only the first digits, such as `9[0-6]` for California), or the
/// whole value when the data says so. A country without a postal code pattern accepts any value.
#[derive(Debug, Clone)]
pub struct PostalCode {
    country_field: String,
    administrative_area_fields: Vec<String>,
}

impl Default for PostalCode {
    fn default() -> Self {
        Self::new()
    }
}

impl PostalCode {
    /// The rule, reading the country from `country` and the administrative area from the first
    /// filled field of `administrative_area`, `state` and `province`.
    #[must_use]
    pub fn new() -> Self {
        Self {
            country_field: "country".to_owned(),
            administrative_area_fields: ["administrative_area", "state", "province"]
                .map(str::to_owned)
                .to_vec(),
        }
    }

    /// Read the country from `field` instead, as the rule string's first parameter.
    #[must_use]
    pub fn country_field(mut self, field: impl Into<String>) -> Self {
        self.country_field = field.into();
        self
    }

    /// Read the administrative area from `field` only, as the rule string's second parameter.
    #[must_use]
    pub fn administrative_area_field(mut self, field: impl Into<String>) -> Self {
        self.administrative_area_fields = vec![field.into()];
        self
    }
}

impl ValidationRule for PostalCode {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let country = country_of(field, &self.country_field).await;
        let kind = country
            .as_ref()
            .and_then(|country| country.address_format().postal_code_type())
            .map_or_else(|| "postal code".to_owned(), |kind| format!("{kind} code"));
        let kind = translate(&kind);
        let reject = || {
            field.reject(
                Message::new("The :attribute field does not seem to be a valid :type.")
                    .with("type", kind.clone()),
            )
        };
        let (Some(country), Some(value)) = (country, text(field.value)) else {
            return Err(reject());
        };
        let area = self
            .administrative_area_fields
            .iter()
            .find_map(|name| text(field.get(name)).filter(|value| !value.is_empty()))
            .and_then(|value| country.find_administrative_area(&value));

        let format = country.address_format();
        let mut valid = format
            .postal_code_regex()
            .is_none_or(|regex| matches_fully(regex, &value));
        if let Some(area) = &area
            && let Some(regex) = area.own_postal_code_regex()
        {
            valid &= match area.postal_code_pattern_type() {
                PatternType::Full => matches_fully(regex, &value),
                PatternType::Start => matches_start(regex, &value),
            };
        }
        if valid { Ok(()) } else { Err(reject()) }
    }
}

/// The value is an address object that is valid for its country's format, as commerceguys'
/// `AddressFormatConstraint` (see [`AddressValidator`]).
///
/// The object's keys are [`Address`]'s fields, in `snake_case` or `camelCase`, with the country
/// in `country_code` or `country`. The message names the fields that failed.
///
/// ```
/// use laravel::validation::Validate;
/// use laravel_addressing::rules::ValidAddress;
///
/// #[derive(serde::Deserialize, Validate)]
/// struct StoreOrder {
///     #[validate(required, ValidAddress::new())]
///     shipping: laravel_addressing::Address,
/// }
/// ```
#[derive(Debug, Clone, Default)]
pub struct ValidAddress {
    validator: AddressValidator,
}

impl ValidAddress {
    /// The rule, with the address format's own required fields.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Validate with these field overrides, such as hiding the name fields of a shipping form.
    #[must_use]
    pub fn field_overrides(mut self, overrides: FieldOverrides) -> Self {
        self.validator = self.validator.field_overrides(overrides);
        self
    }
}

/// The address an input object holds, read by [`Address`]'s own `Deserialize` through
/// laravel-rust's request decoder, so names, aliases, accepted value types and uploaded files are
/// handled here exactly as in a request body.
fn address_of(value: &InputValue) -> Option<Address> {
    value.as_object()?;
    value.deserialize().ok()
}

impl ValidationRule for ValidAddress {
    fn validate(&self, field: &Field<'_>) -> impl Future<Output = Result<(), RuleError>> + Send {
        ready(self.check(field))
    }
}

impl ValidAddress {
    fn check(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let Some(address) = field.value.and_then(address_of) else {
            return Err(field.reject("The :attribute field must be an address."));
        };
        let violations = self.validator.validate(&address);
        if violations.is_empty() {
            return Ok(());
        }
        let problems = violations
            .iter()
            .map(|violation| match violation {
                crate::Violation::Required(field) => problem(":field is required", *field),
                crate::Violation::Unused(field) => problem(":field must be empty", *field),
                crate::Violation::Invalid(field) => problem(":field is invalid", *field),
                _ => translate("the country is invalid"),
            })
            .collect::<Vec<_>>()
            .join(", ");
        Err(field.reject(
            Message::new("The :attribute field is not a valid address: :problems.")
                .with("problems", problems),
        ))
    }
}

/// `template` in the current language, with the field's translated name for `:field`.
fn problem(template: &str, field: AddressField) -> String {
    let field = translate(&field.snake_case().replace('_', " "));
    if Context::current().is_some() {
        lang::get!(template, field = field)
    } else {
        template.replace(":field", &field)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn input_text_reads_strings_and_numbers_and_addresses_need_objects() {
        let data = json!({"code": "0012", "nested": [false, null, 12, {"n": 1.5}]});
        let input = InputValue::from(data);
        assert_eq!(text(input.get("code")).as_deref(), Some("0012"));
        assert_eq!(
            text(Some(&InputValue::from(json!(42)))).as_deref(),
            Some("42")
        );
        assert_eq!(text(Some(&InputValue::from(false))), None);
        assert!(address_of(&InputValue::from(json!([]))).is_none());
    }
}
