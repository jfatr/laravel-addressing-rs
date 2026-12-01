//! Countries: their names in every CLDR locale, ISO codes, address format and administrative
//! areas.

use crate::data::{self, CountryData};
use crate::subdivision::{self, Subdivision};
use crate::{AddressFormat, Error};
use std::fmt;

/// A country, with its name in the locale it was loaded in.
///
/// ```
/// use laravel_addressing::Addressing;
///
/// let canada = Addressing::new().country("ca").unwrap();
/// assert_eq!(canada.code(), "CA");
/// assert_eq!(canada.name(), "Canada");
/// assert_eq!(canada.three_letter_code(), Some("CAN"));
/// assert_eq!(canada.numeric_code(), Some("124"));
/// assert_eq!(canada.currency_code(), Some("CAD"));
/// assert_eq!(canada.administrative_area_label(), Some("province"));
/// assert_eq!(canada.administrative_area("QC").unwrap().name(), "Quebec");
/// ```
#[derive(Clone, Copy)]
pub struct Country {
    code: &'static str,
    name: &'static str,
    locale: &'static str,
    data: &'static CountryData,
}

impl fmt::Debug for Country {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Country")
            .field("code", &self.code)
            .field("name", &self.name)
            .field("locale", &self.locale)
            .finish_non_exhaustive()
    }
}

impl PartialEq for Country {
    /// Two countries are equal when they have the same code, whatever their locale, as `is()`.
    fn eq(&self, other: &Self) -> bool {
        self.code == other.code
    }
}

impl Eq for Country {}

impl fmt::Display for Country {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name)
    }
}

impl Country {
    /// The country with `code` (upper case), named in `locale` (already resolved).
    pub(crate) fn load(code: &str, locale: &'static str) -> Option<Self> {
        let (code, data) = data::country(code)?;
        let name = data::country_names(locale)?
            .0
            .iter()
            .find(|(candidate, _)| candidate == code)
            .map_or(code, |(_, name)| name.as_str());
        Some(Self {
            code,
            name,
            locale,
            data,
        })
    }

    /// Every country, sorted by its name in `locale` (already resolved).
    pub(crate) fn all(locale: &'static str) -> Vec<Self> {
        data::country_names(locale).map_or_else(Vec::new, |names| {
            names
                .0
                .iter()
                .filter_map(|(code, name)| {
                    data::country(code).map(|(code, data)| Self {
                        code,
                        name: name.as_str(),
                        locale,
                        data,
                    })
                })
                .collect()
        })
    }

    /// The ISO 3166-1 alpha-2 code, such as `US`.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        self.code
    }

    /// The country's name in [`locale`](Self::locale), such as `United States` or
    /// `Estados Unidos`.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        self.name
    }

    /// The locale the name is in.
    #[must_use]
    pub const fn locale(&self) -> &'static str {
        self.locale
    }

    /// The ISO 3166-1 alpha-3 code, such as `USA`.
    #[must_use]
    pub fn three_letter_code(&self) -> Option<&'static str> {
        self.data.three_letter_code.as_deref()
    }

    /// The ISO 3166-1 numeric code, such as `840`. Territories without one, such as Ascension
    /// Island, return `None`.
    #[must_use]
    pub fn numeric_code(&self) -> Option<&'static str> {
        self.data.numeric_code.as_deref()
    }

    /// The ISO 4217 code of the country's main currency, such as `USD`.
    #[must_use]
    pub fn currency_code(&self) -> Option<&'static str> {
        self.data.currency_code.as_deref()
    }

    /// The country's address format.
    #[must_use]
    pub fn address_format(&self) -> AddressFormat {
        AddressFormat::of(self.code).unwrap_or_else(|| {
            // `data/address_formats.json` has an entry for every code in `data/countries.json`,
            // which the test suite checks.
            unreachable!("the country {} has no address format", self.code)
        })
    }

    /// What the country calls its administrative areas, such as `state` or `province`.
    #[must_use]
    pub fn administrative_area_label(&self) -> Option<&'static str> {
        self.address_format().administrative_area_type()
    }

    /// What the country calls its localities, such as `city` or `post_town`.
    #[must_use]
    pub fn locality_label(&self) -> Option<&'static str> {
        self.address_format().locality_type()
    }

    /// The country's administrative areas (states, provinces…), in the order of the data. Empty
    /// for countries without predefined administrative areas.
    #[must_use]
    pub fn administrative_areas(&self) -> Vec<Subdivision> {
        data::subdivisions(self.code)
            .map_or_else(Vec::new, |group| subdivision::group(self.code, group, None))
    }

    /// The administrative areas as `(code, name)` pairs, for a `<select>`, as `toSelectArray()`.
    #[must_use]
    pub fn administrative_area_list(&self) -> Vec<(&'static str, &'static str)> {
        self.administrative_areas()
            .iter()
            .map(|area| (area.code(), area.name()))
            .collect()
    }

    /// The administrative area with `code`: the code as given or in upper case first, then the
    /// code ignoring case.
    #[must_use]
    pub fn administrative_area(&self, code: &str) -> Option<Subdivision> {
        subdivision::by_code(self.administrative_areas(), code)
    }

    /// The administrative area with `code`.
    ///
    /// # Errors
    ///
    /// [`Error::AdministrativeAreaNotFound`] when the country has no such administrative area.
    pub fn administrative_area_or_fail(&self, code: &str) -> Result<Subdivision, Error> {
        self.administrative_area(code)
            .ok_or_else(|| Error::AdministrativeAreaNotFound {
                country: self.code.to_owned(),
                code: code.to_owned(),
            })
    }

    /// The administrative area named `name`, ignoring case.
    #[must_use]
    pub fn administrative_area_by_name(&self, name: &str) -> Option<Subdivision> {
        subdivision::by_name(self.administrative_areas(), name)
    }

    /// The administrative area whose code or name is `input`. Also matches the local code and
    /// name, such as `東京都` for Tokyo.
    #[must_use]
    pub fn find_administrative_area(&self, input: &str) -> Option<Subdivision> {
        subdivision::find(self.administrative_areas(), input)
    }

    /// Whether `other` is the same country, as `is()`.
    #[must_use]
    pub fn is(&self, other: Option<&Self>) -> bool {
        other.is_some_and(|other| self == other)
    }
}
