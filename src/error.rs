//! The errors of the `*_or_fail` lookups.

/// A lookup that found nothing, as the PHP package's `CountryNotFoundException` and
/// `AdministrativeAreaNotFoundException`.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// No country has this code.
    #[error("no country found for code '{0}'")]
    CountryNotFound(String),
    /// The country has no administrative area with this code.
    #[error("no administrative area '{code}' found in country '{country}'")]
    AdministrativeAreaNotFound {
        /// The country's code.
        country: String,
        /// The administrative area code that was looked up.
        code: String,
    },
}
