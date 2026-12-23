//! The service provider and the JSON routes, as `AddressingServiceProvider` and its controllers.

use crate::{Addressing, AddressingConfig};
use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;
use laravel::http::{Json, Query, StatusCode};
use laravel::routing::{Params, Router};
use laravel::str::Str;
use serde::Serialize;
use serde::ser::Serializer;

/// Registers the [`Addressing`] service, the translations of the [`rules`](crate::rules)' messages
/// and, unless the configuration turns them off, the JSON routes for country and administrative
/// area dropdowns:
///
/// - `GET /galahad/addressing/countries` answers
///   `{"label": "Countries", "options": {"AF": "Afghanistan", …}}`.
/// - `GET /galahad/addressing/countries/{country_code}/administrative-areas` answers
///   `{"label": "States", "country_code": "US", "options": {"AL": "Alabama", …}}`, or `404`
///   for an unknown country.
///
/// Both take an optional `?locale=` and keep the options in the data's order. The labels are in
/// English, as the PHP package's.
///
/// The service names countries in the application's current language (`APP_LOCALE`, or the one
/// [`lang::set_locale`](laravel::lang::set_locale) chose for the request), unless
/// [`AddressingConfig::locale`] fixes one.
///
/// Add it with
/// `Application::configure().with_providers(|providers| { providers.add(laravel_addressing::service_provider()); })`.
#[derive(Debug, Clone, Copy, Default)]
pub struct AddressingServiceProvider;

/// The provider that registers the [`Addressing`] service and the JSON routes.
#[must_use]
pub const fn service_provider() -> AddressingServiceProvider {
    AddressingServiceProvider
}

impl ServiceProvider for AddressingServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.set(AddressingConfig::from_env(env));
    }

    fn register(&self, app: &mut Registrar) {
        let config = app.config().section::<AddressingConfig>().clone();
        let addressing = Addressing::in_application_locale(&app.config().app.fallback_locale);
        app.instance(match &config.locale {
            Some(locale) => addressing.locale(locale),
            None => addressing,
        });
        app.translations(laravel::embed!("lang"));
        if config.routes {
            let prefix = config.prefix;
            app.routing().routes(move |router| routes(router, &prefix));
        }
    }
}

/// Registers the JSON routes under `prefix`, for an application that turns off the provider's
/// routes to place them itself (in a group with its own middleware, for example).
pub fn routes(router: &mut Router, prefix: &str) {
    let prefix = format!("/{}", prefix.trim_matches('/'));
    let register = |router: &mut Router| {
        router.get("/countries", countries);
        router.get(
            "/countries/{country_code}/administrative-areas",
            administrative_areas,
        );
    };
    if prefix == "/" {
        register(router);
    } else {
        router.prefix(&prefix).group(register);
    }
}

/// `(code, name)` pairs serialized as a JSON object in their order.
struct Options(Vec<(&'static str, &'static str)>);

impl Serialize for Options {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_map(self.0.iter().copied())
    }
}

#[derive(Serialize)]
struct CountriesResponse {
    label: &'static str,
    options: Options,
}

#[derive(Serialize)]
struct AdministrativeAreasResponse {
    label: String,
    country_code: String,
    options: Options,
}

/// The routes' query string: an optional `?locale=` (blank counts as missing).
#[laravel::query]
struct LocaleQuery {
    locale: Option<String>,
}

async fn countries(Query(query): Query<LocaleQuery>) -> Json<CountriesResponse> {
    let addressing = crate::addressing().await;
    let countries = match query.locale {
        Some(locale) => addressing.countries_in(&locale),
        None => addressing.countries(),
    };
    Json(CountriesResponse {
        label: "Countries",
        options: Options(
            countries
                .iter()
                .map(|country| (country.code(), country.name()))
                .collect(),
        ),
    })
}

async fn administrative_areas(
    Params(country_code): Params<String>,
    Query(query): Query<LocaleQuery>,
) -> laravel::Result<Json<AdministrativeAreasResponse>> {
    let addressing = crate::addressing().await;
    let country = match query.locale {
        Some(locale) => addressing.country_in(&country_code, &locale),
        None => addressing.country(&country_code),
    }
    .ok_or_else(|| {
        laravel::abort_with(
            StatusCode::NOT_FOUND,
            crate::Error::CountryNotFound(country_code.clone()).to_string(),
        )
    })?;
    let areas = country.administrative_area_list();
    let kind = country.administrative_area_label().unwrap_or("state");
    let label = if areas.len() == 1 {
        kind.to_owned()
    } else {
        kind.plural()
    };
    Ok(Json(AdministrativeAreasResponse {
        label: label.title(),
        country_code,
        options: Options(areas),
    }))
}
