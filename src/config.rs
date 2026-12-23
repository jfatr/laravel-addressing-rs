//! The package's configuration, as `config/addressing.php`.

use laravel::config::Env;

/// The addressing configuration section.
///
/// [`service_provider`](crate::service_provider) reads it from the environment; replace it in
/// the application's configuration with `config.set(AddressingConfig { .. })`.
///
/// | Field | Environment | Default |
/// |---|---|---|
/// | `locale` | `ADDRESSING_LOCALE` | `None`: the application's current language |
/// | `routes` | `ADDRESSING_ROUTES` | `true` |
/// | `prefix` | `ADDRESSING_PREFIX` | `galahad/addressing` |
///
/// A locale without country names uses the application's `APP_FALLBACK_LOCALE`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddressingConfig {
    /// The locale country names are always in. `None` follows the application's current language:
    /// the one [`lang::set_locale`](laravel::lang::set_locale) chose, or `APP_LOCALE`.
    pub locale: Option<String>,
    /// Whether to register the JSON routes, as `addressing.routes.enabled`.
    pub routes: bool,
    /// The routes' path prefix, as `addressing.routes.prefix`.
    pub prefix: String,
}

impl Default for AddressingConfig {
    fn default() -> Self {
        Self {
            locale: None,
            routes: true,
            prefix: "galahad/addressing".to_owned(),
        }
    }
}

impl AddressingConfig {
    /// The configuration from the environment, with the defaults above.
    #[must_use]
    pub fn from_env(env: &Env) -> Self {
        let defaults = Self::default();
        Self {
            locale: env.get("ADDRESSING_LOCALE").or(defaults.locale),
            routes: env.get("ADDRESSING_ROUTES").unwrap_or(defaults.routes),
            prefix: env.get("ADDRESSING_PREFIX").unwrap_or(defaults.prefix),
        }
    }
}
