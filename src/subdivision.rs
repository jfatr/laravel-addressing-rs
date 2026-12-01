//! Subdivisions: administrative areas (states, provinces…), and for some countries the
//! localities and dependent localities below them.

use crate::data::{self, GroupData, SubdivisionData};
use crate::{AddressFormat, PatternType};
use regex::Regex;
use std::fmt;
use std::sync::Arc;

/// A predefined subdivision of a country, such as a US state or a Brazilian municipality.
///
/// The top level is the country's administrative areas; [`children`](Self::children) holds the
/// level below, where the data has one (localities in Brazil, China or South Korea, for example).
///
/// ```
/// use laravel_addressing::Addressing;
///
/// let us = Addressing::new().country("US").unwrap();
/// let pennsylvania = us.administrative_area("pa").unwrap();
/// assert_eq!(pennsylvania.code(), "PA");
/// assert_eq!(pennsylvania.name(), "Pennsylvania");
/// assert_eq!(pennsylvania.iso_code(), Some("US-PA"));
/// assert_eq!(pennsylvania.postal_code_pattern(), Some("1[5-8]|19[0-6]"));
/// ```
#[derive(Clone)]
pub struct Subdivision {
    country_code: &'static str,
    group: &'static GroupData,
    data: &'static SubdivisionData,
    parent: Option<Arc<Subdivision>>,
}

impl fmt::Debug for Subdivision {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Subdivision")
            .field("country_code", &self.country_code)
            .field("code", &self.data.code)
            .field("name", &self.name())
            .field("parent", &self.parent.as_ref().map(|parent| parent.code()))
            .finish_non_exhaustive()
    }
}

impl PartialEq for Subdivision {
    /// Two subdivisions are equal when they are the same entry of the data, as `is()` compares
    /// the code, the country and the parents in PHP.
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self.data, other.data)
    }
}

impl Eq for Subdivision {}

pub(crate) fn group(
    country_code: &'static str,
    group: &'static GroupData,
    parent: Option<&Arc<Subdivision>>,
) -> Vec<Subdivision> {
    group
        .subdivisions
        .iter()
        .map(|data| Subdivision {
            country_code,
            group,
            data,
            parent: parent.cloned(),
        })
        .collect()
}

/// Finds a subdivision by code: the exact code first, then the code ignoring case.
pub(crate) fn by_code(subdivisions: Vec<Subdivision>, code: &str) -> Option<Subdivision> {
    let upper = code.to_uppercase();
    let lower = code.to_lowercase();
    let exact = subdivisions
        .iter()
        .position(|subdivision| subdivision.data.code == upper || subdivision.data.code == code);
    match exact {
        Some(index) => subdivisions.into_iter().nth(index),
        None => subdivisions
            .into_iter()
            .find(|subdivision| subdivision.data.code.to_lowercase() == lower),
    }
}

/// Finds the subdivision whose code is exactly `code`, as commerceguys'
/// `SubdivisionRepository::get()`: the lookup its formatter and address validator use.
pub(crate) fn by_exact_code(subdivisions: Vec<Subdivision>, code: &str) -> Option<Subdivision> {
    subdivisions
        .into_iter()
        .find(|subdivision| subdivision.data.code == code)
}

/// Finds a subdivision by name, ignoring case.
pub(crate) fn by_name(subdivisions: Vec<Subdivision>, name: &str) -> Option<Subdivision> {
    let name = name.to_lowercase();
    subdivisions
        .into_iter()
        .find(|subdivision| subdivision.name().to_lowercase() == name)
}

/// Finds a subdivision by its code or name, or by its local code or local name.
pub(crate) fn find(subdivisions: Vec<Subdivision>, input: &str) -> Option<Subdivision> {
    let lower = input.to_lowercase();
    let local = |subdivision: &Subdivision| {
        [subdivision.local_code(), subdivision.local_name()]
            .into_iter()
            .flatten()
            .any(|local| local.to_lowercase() == lower)
    };
    let found =
        by_code(subdivisions.clone(), input).or_else(|| by_name(subdivisions.clone(), input));
    found.or_else(|| subdivisions.into_iter().find(local))
}

impl Subdivision {
    /// The two-letter code of the subdivision's country.
    #[must_use]
    pub const fn country_code(&self) -> &'static str {
        self.country_code
    }

    /// The subdivision's code, such as `CA` for California. Where the country has no ISO codes
    /// for a level, the code is the subdivision's latin name (`Hokkaido`, `Beijing Shi`).
    #[must_use]
    pub fn code(&self) -> &'static str {
        &self.data.code
    }

    /// The code in the local script, such as `北海道` for Hokkaido.
    #[must_use]
    pub fn local_code(&self) -> Option<&'static str> {
        self.data.local_code.as_deref()
    }

    /// The subdivision's name, such as `California`.
    #[must_use]
    pub fn name(&self) -> &'static str {
        self.data.name()
    }

    /// The name in the local script.
    #[must_use]
    pub fn local_name(&self) -> Option<&'static str> {
        self.data.local_name()
    }

    /// The ISO 3166-2 code, such as `US-CA`, where one exists.
    #[must_use]
    pub fn iso_code(&self) -> Option<&'static str> {
        self.data.iso_code.as_deref()
    }

    /// The locale of the local code and name, such as `ja`; otherwise `None`.
    #[must_use]
    pub fn locale(&self) -> Option<&'static str> {
        self.group.locale.as_deref()
    }

    /// The postal code pattern of the subdivision, or the country's when it defines none, as the
    /// PHP package's `getPostalCodePattern()`.
    #[must_use]
    pub fn postal_code_pattern(&self) -> Option<&'static str> {
        self.own_postal_code_pattern().or_else(|| {
            AddressFormat::of(self.country_code).and_then(|format| format.postal_code_pattern())
        })
    }

    /// The pattern the subdivision itself defines, without the country's fallback.
    #[must_use]
    pub fn own_postal_code_pattern(&self) -> Option<&'static str> {
        self.data.postal_code_pattern.as_deref()
    }

    pub(crate) fn own_postal_code_regex(&self) -> Option<&'static Regex> {
        let pattern = self.own_postal_code_pattern()?;
        data::compiled(&self.data.regex, pattern)
    }

    /// Whether the postal code pattern matches the whole code or only its start.
    #[must_use]
    pub fn postal_code_pattern_type(&self) -> PatternType {
        self.data.postal_code_pattern_type.unwrap_or_default()
    }

    /// The subdivision this one belongs to; `None` for an administrative area.
    #[must_use]
    pub fn parent(&self) -> Option<&Self> {
        self.parent.as_deref()
    }

    /// Whether the data has subdivisions below this one.
    #[must_use]
    pub fn has_children(&self) -> bool {
        self.data.children.is_some()
    }

    /// The subdivisions below this one, in the order of the data.
    #[must_use]
    pub fn children(&self) -> Vec<Self> {
        let parent = Arc::new(self.clone());
        self.data
            .children
            .as_ref()
            .map_or_else(Vec::new, |children| {
                group(self.country_code, children, Some(&parent))
            })
    }

    /// The child with the given code, matched exactly and then ignoring case.
    #[must_use]
    pub fn child(&self, code: &str) -> Option<Self> {
        by_code(self.children(), code)
    }

    /// The child with the given code or name, in latin or local script.
    #[must_use]
    pub fn find_child(&self, input: &str) -> Option<Self> {
        find(self.children(), input)
    }

    /// The children as `(code, name)` pairs, for a `<select>`, as `toSelectArray()`.
    #[must_use]
    pub fn children_list(&self) -> Vec<(&'static str, &'static str)> {
        self.children()
            .iter()
            .map(|child| (child.code(), child.name()))
            .collect()
    }

    /// Whether `other` is the same subdivision, as `is()`.
    #[must_use]
    pub fn is(&self, other: Option<&Self>) -> bool {
        other.is_some_and(|other| self == other)
    }
}
