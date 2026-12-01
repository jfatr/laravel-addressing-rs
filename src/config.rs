//! The package's configuration, as `config/addressing.php`.

use laravel::config::Env;

/// The addressing configuration section.
///
/// [`service_provider`](crate::service_provider) reads it from the environment; replace it in
/// the application's configuration with `config.set(AddressingConfig { .. })`.
///
/// | Field | Environment | Default |
/// |---|---|---|
/// | `locale` | `ADDRESSING_LOCALE`, then `APP_LOCALE` | `en` |
/// | `fallback_locale` | `APP_FALLBACK_LOCALE` | `en` |
/// | `routes` | `ADDRESSING_ROUTES` | `true` |
/// | `prefix` | `ADDRESSING_PREFIX` | `galahad/addressing` |
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddressingConfig {
    /// The locale country names are in, as Laravel's `app.locale`.
    pub locale: String,
    /// The locale to use when `locale` has no names, as `app.fallback_locale`.
    pub fallback_locale: String,
    /// Whether to register the JSON routes, as `addressing.routes.enabled`.
    pub routes: bool,
    /// The routes' path prefix, as `addressing.routes.prefix`.
    pub prefix: String,
}

impl Default for AddressingConfig {
    fn default() -> Self {
        Self {
            locale: "en".to_owned(),
            fallback_locale: "en".to_owned(),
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
            locale: env
                .get("ADDRESSING_LOCALE")
                .or_else(|| env.get("APP_LOCALE"))
                .unwrap_or(defaults.locale),
            fallback_locale: env
                .get("APP_FALLBACK_LOCALE")
                .unwrap_or(defaults.fallback_locale),
            routes: env.get("ADDRESSING_ROUTES").unwrap_or(defaults.routes),
            prefix: env.get("ADDRESSING_PREFIX").unwrap_or(defaults.prefix),
        }
    }
}
