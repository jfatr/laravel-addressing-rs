//! The addressing service, as the PHP package's `LaravelAddressing` class and `Addressing` facade.

use crate::{
    Address, AddressFormat, AddressValidator, Country, Error, Formatter, Violation, locale,
};
use laravel::context::Context;
use laravel::lang;

/// Looks up countries and their names in a locale, as the PHP package's `LaravelAddressing`.
///
/// The [service provider](crate::service_provider) registers one in the container, which follows
/// the application's current language unless the configuration fixes a locale; take it as
/// `Inject<Addressing>` in a handler, or call [`addressing`] from anywhere in the application.
/// Outside an application, build one with [`Addressing::new`]. It is cheap to clone: the data it
/// reads is embedded and shared.
///
/// ```
/// use laravel_addressing::Addressing;
///
/// let addressing = Addressing::new().locale("es");
/// let spain = addressing.country("ES").unwrap();
/// assert_eq!(spain.name(), "España");
/// assert_eq!(addressing.find_country("alemania").unwrap().code(), "DE");
/// assert!(addressing.country("XX").is_none());
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Addressing {
    locale: Locale,
    fallback_locale: String,
}

/// The locale a service names countries in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Locale {
    /// Always this one, already resolved to a locale with names.
    Fixed(&'static str),
    /// The application's current language, read on every lookup: the container shares one service
    /// between requests, and each request may choose its own language.
    Application,
}

impl Default for Addressing {
    fn default() -> Self {
        Self::new()
    }
}

impl Addressing {
    /// Country names in English.
    #[must_use]
    pub fn new() -> Self {
        Self {
            locale: Locale::Fixed("en"),
            fallback_locale: "en".to_owned(),
        }
    }

    /// Country names in the application's current language, or else in `fallback`.
    pub(crate) fn in_application_locale(fallback: &str) -> Self {
        Self {
            locale: Locale::Application,
            fallback_locale: fallback.to_owned(),
        }
    }

    /// Name countries in `locale`, such as `es`, `pt_BR` or `zh-Hant`. A locale without names of
    /// its own uses its CLDR parent (`es-ES` uses `es`), then the
    /// [fallback](Self::fallback_locale).
    #[must_use]
    pub fn locale(mut self, locale: &str) -> Self {
        self.locale = Locale::Fixed(self.names_in(locale));
        self
    }

    /// The locale to use when [`locale`](Self::locale) has no names; `en` by default. Set it
    /// before the locale.
    #[must_use]
    pub fn fallback_locale(mut self, locale: &str) -> Self {
        locale.clone_into(&mut self.fallback_locale);
        self
    }

    /// The locale country names are in, as resolved (so `es-ES` reads `es`). For the application's
    /// service, that's the current language's, which may change from one request to the next.
    #[must_use]
    pub fn current_locale(&self) -> &'static str {
        match self.locale {
            Locale::Fixed(locale) => locale,
            // `lang::locale` panics outside the application, where there is no current language.
            Locale::Application if Context::current().is_none() => {
                self.names_in(&self.fallback_locale)
            }
            Locale::Application => self.names_in(&lang::locale()),
        }
    }

    /// The locale with names that `locale` resolves to, through its parents and the fallback.
    fn names_in(&self, locale: &str) -> &'static str {
        locale::resolve(locale, &self.fallback_locale).unwrap_or("en")
    }

    fn resolve(&self, locale: &str) -> &'static str {
        locale::resolve(locale, &self.fallback_locale).unwrap_or_else(|| self.current_locale())
    }

    /// The country with the two-letter `code`, in any letter case.
    #[must_use]
    pub fn country(&self, code: &str) -> Option<Country> {
        Country::load(&code.to_uppercase(), self.current_locale())
    }

    /// The country with `code`, named in `locale` instead of the service's locale.
    #[must_use]
    pub fn country_in(&self, code: &str, locale: &str) -> Option<Country> {
        Country::load(&code.to_uppercase(), self.resolve(locale))
    }

    /// The country with `code`.
    ///
    /// # Errors
    ///
    /// [`Error::CountryNotFound`] when no country has this code.
    pub fn country_or_fail(&self, code: &str) -> Result<Country, Error> {
        self.country(code)
            .ok_or_else(|| Error::CountryNotFound(code.to_owned()))
    }

    /// Every country, sorted by name in the service's locale.
    #[must_use]
    pub fn countries(&self) -> Vec<Country> {
        Country::all(self.current_locale())
    }

    /// Every country, sorted by name in `locale`.
    #[must_use]
    pub fn countries_in(&self, locale: &str) -> Vec<Country> {
        Country::all(self.resolve(locale))
    }

    /// Every country as `(code, name)` pairs, sorted by name, for a `<select>`, as
    /// `countries()->toSelectArray()`.
    #[must_use]
    pub fn country_list(&self) -> Vec<(&'static str, &'static str)> {
        self.countries()
            .iter()
            .map(|country| (country.code(), country.name()))
            .collect()
    }

    /// The country named `name` in the service's locale, ignoring case.
    #[must_use]
    pub fn country_by_name(&self, name: &str) -> Option<Country> {
        let name = name.to_lowercase();
        self.countries()
            .into_iter()
            .find(|country| country.name().to_lowercase() == name)
    }

    /// The country whose code or name is `input`, as `findCountry()`.
    #[must_use]
    pub fn find_country(&self, input: &str) -> Option<Country> {
        self.country(input).or_else(|| self.country_by_name(input))
    }

    /// The address format of the country with `code`.
    #[must_use]
    pub fn address_format(&self, code: &str) -> Option<AddressFormat> {
        AddressFormat::of(&code.to_uppercase())
    }

    /// The violations of `address` against its country's format, with the defaults of
    /// [`AddressValidator`]; empty when it's valid.
    #[must_use]
    pub fn validate(&self, address: &Address) -> Vec<Violation> {
        AddressValidator::new().validate(address)
    }

    /// A [`Formatter`] that names countries in the service's locale.
    #[must_use]
    pub fn formatter(&self) -> Formatter {
        Formatter::new().locale(self.current_locale())
    }

    /// Formats `address` as plain text, with the country named in the service's locale.
    #[must_use]
    pub fn format(&self, address: &Address) -> String {
        self.formatter().html(false).format(address)
    }
}

/// The application's [`Addressing`] service, as the PHP `Addressing` facade resolves it.
///
/// Inside the application (a request, a command, a validation rule), this is the service the
/// [provider](crate::service_provider) registered, in the current language. Outside it, or when
/// the provider isn't registered, it's [`Addressing::new`].
pub async fn addressing() -> Addressing {
    if Context::current().is_none() {
        return Addressing::new();
    }
    match laravel::resolve::<Addressing>().await {
        Ok(addressing) => Addressing::clone(&addressing),
        Err(_) => Addressing::new(),
    }
}
