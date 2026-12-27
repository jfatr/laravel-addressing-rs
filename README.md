# laravel-addressing

Countries, subdivisions (states, provinces, prefectures…), postal address formats and address
validation for [Laravel for Rust](https://docs.rs/laravel-rust), ported from
[galahad/laravel-addressing](https://github.com/glhd/laravel-addressing) 4.x.

The data is the same as the PHP package's: [CLDR](https://cldr.unicode.org/) country names in
138 locales and [Google's libaddressinput](https://github.com/google/libaddressinput) address
formats and subdivisions, as curated by
[commerceguys/addressing](https://github.com/commerceguys/addressing) v1.4.2. No Rust crate covers
the libaddressinput formats and subdivision trees, so the data is embedded in the crate (`data/`,
about 3 MB) and parsed on first use, one country or locale at a time. See
[data/LICENSE.md](data/LICENSE.md) for its licenses.

## Why a crate (and not an existing one)

Neither laravel-rust nor the Rust ecosystem covers what the PHP package does (checked on
crates.io, December 2026):

| Need | laravel-rust 0.7 | Existing crates | Gap |
|---|---|---|---|
| Country / subdivision / postal code validation rules | No such rules, no country data | — | Everything |
| libaddressinput address formats (layout, required fields, labels) | — | None (`address-formatter` uses OpenCage templates and is AGPL-3.0; `simple-address-formatter` only formats) | Everything |
| Subdivision trees with per-subdivision postal patterns | — | `keshvar`, `celes`, `rust_iso3166` list ISO 3166-2 codes only, without libaddressinput's local names, children or postal patterns | Everything |
| Postal code patterns | — | `postal-code` checks a country-level pattern only | Subdivision patterns |
| Whole-address validation and formatting (commerceguys) | — | None | Everything |
| CLDR country names | — | `i18n-country-translations` | Covered, but kept from commerceguys so names, locale fallback and ordering stay identical to the PHP package |

So the crate embeds commerceguys/addressing's data and adds a thin integration with
laravel-rust's validation, container, config and routing.

## Installation

```toml
[dependencies]
laravel = { package = "laravel-rust", version = "0.7" }
laravel-addressing = "0.6"
```

For Laravel Rust 0.5 applications, keep `laravel-addressing` on the 0.5.x series.

Applications on laravel-rust 0.4 keep `laravel-addressing = "0.4"`.

Register the service provider:

```rust,ignore
Application::configure()
    .with_providers(|providers| {
        providers.add(laravel_addressing::service_provider());
    })
```

## Usage

```rust
use laravel_addressing::{Address, Addressing, AddressValidator, Formatter};

let addressing = Addressing::new(); // or `Inject<Addressing>` / `laravel_addressing::addressing().await`

// Countries
let us = addressing.country("us").unwrap();
assert_eq!(us.name(), "United States");
assert_eq!(us.three_letter_code(), Some("USA"));
assert_eq!(us.currency_code(), Some("USD"));
assert_eq!(addressing.find_country("Brazil").unwrap().code(), "BR");
assert_eq!(Addressing::new().locale("es").country("DE").unwrap().name(), "Alemania");
let options = addressing.country_list(); // [("AF", "Afghanistan"), ("AX", "Åland Islands"), …]
assert_eq!(options[0], ("AF", "Afghanistan"));

// Administrative areas and their children
let pennsylvania = us.find_administrative_area("Pennsylvania").unwrap();
assert_eq!(pennsylvania.code(), "PA");
assert_eq!(us.administrative_area_label(), Some("state"));
let minas = addressing.country("BR").unwrap().administrative_area("MG").unwrap();
let belo_horizonte = minas.find_child("Belo Horizonte").unwrap();
assert_eq!(belo_horizonte.parent(), Some(&minas));

// Address formats
let format = us.address_format();
assert_eq!(format.postal_code_type(), Some("zip"));

// Formatting
let address = Address::new("US")
    .with_given_name("Jane")
    .with_family_name("Doe")
    .with_address_line1("1600 Amphitheatre Parkway")
    .with_locality("Mountain View")
    .with_administrative_area("CA") // a predefined subdivision's exact code
    .with_postal_code("94043");
assert_eq!(
    Formatter::new().html(false).format(&address),
    "Jane Doe\n1600 Amphitheatre Parkway\nMountain View, CA 94043\nUnited States",
);
let html = Formatter::new().format(&address); // <p translate="no"><span class="given-name">…
assert!(html.starts_with("<p translate=\"no\">"));
let label = Formatter::postal_label().format_label(&address, "FR"); // …\nUNITED STATES
assert!(label.ends_with("MOUNTAIN VIEW, CA 94043\nUNITED STATES"));

// Whole-address validation
assert!(AddressValidator::new().passes(&address));
```

### Validation rules

```rust
use laravel::validation::{Valid, Validate};
use laravel_addressing::{Address, rules::{AdministrativeArea, Country, PostalCode, ValidAddress}};

#[derive(serde::Deserialize, Validate)]
#[validate(anyone)]
struct StoreAddress {
    #[validate(required, Country)]                  // 'country'
    country: String,
    #[validate(required, AdministrativeArea::new())] // 'administrative_area:country'
    state: String,
    #[validate(required, PostalCode::new())]         // 'postal_code:country,state'
    postal_code: String,
    #[validate(ValidAddress::new())]                 // a whole address object
    shipping: Option<Address>,
}

async fn store(Valid(address): Valid<StoreAddress>) { /* … */ }
```

`AdministrativeArea*` and `PostalCode` read the country (code or name) from the `country` field
and the administrative area from `administrative_area`, `state` or `province`, relative to the
object that declares the rule; change them with `.country_field("…")` and
`.administrative_area_field("…")`. They can also go in a `Rules` builder with `Rule::custom`.

### Localization

The application's `Addressing` service, the rules and the JSON routes name countries in the
current language: `APP_LOCALE`, or the one `lang::set_locale` chose for the request. A form that
submits country names is read in the visitor's language too. Set `ADDRESSING_LOCALE` to keep one
locale for country names whatever the language of the request.

The rules' messages are translated by their English text in the application's `lang/*.json`, and so
are the words they fill in. The PHP package's Brazilian Portuguese messages are included; the
application's own translations win. `lang:publish` lists only the framework's messages, so add
these by hand:

| Rule | Text to translate |
|---|---|
| `Country`, `CountryCode`, `CountryName` | `The :attribute field is not a valid country.`, `… country code.`, `… country name.` |
| `AdministrativeArea`, `…Code`, `…Name` | `The :attribute field is not a valid :type.`, `… :type code.`, `… :type name.` |
| `:type` of an area | `administrative area`, `area`, `county`, `department`, `district`, `do si`, `emirate`, `island`, `oblast`, `parish`, `prefecture`, `province`, `state` |
| `PostalCode` | `The :attribute field does not seem to be a valid :type.` |
| `:type` of a postal code | `postal code`, `zip code`, `pin code`, `eircode code` |
| `ValidAddress` | `The :attribute field must be an address.`, `The :attribute field is not a valid address: :problems.` |
| `:problems` | `:field is required`, `:field must be empty`, `:field is invalid`, `the country is invalid` |
| `:field` | the address field in words, such as `postal code` or `given name` |

### Routes

Unless `ADDRESSING_ROUTES=false`, the provider registers the PHP package's JSON endpoints for
dropdowns (both accept `?locale=`):

```text
GET /galahad/addressing/countries
    {"label": "Countries", "options": {"AF": "Afghanistan", …}}
GET /galahad/addressing/countries/US/administrative-areas
    {"label": "States", "country_code": "US", "options": {"AL": "Alabama", …}}
```

### Configuration

`AddressingConfig`, read from the environment and replaceable in the application's config:

| Setting | Environment | Default | PHP |
|---|---|---|---|
| `locale` | `ADDRESSING_LOCALE` | `None`: the current language | `app.locale` |
| `routes` | `ADDRESSING_ROUTES` | `true` | `addressing.routes.enabled` |
| `prefix` | `ADDRESSING_PREFIX` | `galahad/addressing` | `addressing.routes.prefix` |

A locale without country names uses the application's `APP_FALLBACK_LOCALE`.

### Upgrading from 0.4

- Update the application to laravel-rust 0.5 first.
- `AddressingConfig::locale` is an `Option<String>`; `None` follows the current language, which
  starts as `APP_LOCALE`. `AddressingConfig::fallback_locale` is gone: the fallback is the
  application's own `config.app.fallback_locale`.
- `Addressing::current_locale()` is no longer a `const fn`.

## Comparison with the PHP package

| galahad/laravel-addressing (PHP) | laravel-addressing (Rust) |
|---|---|
| `AddressingServiceProvider` | `service_provider()` |
| `Addressing` facade / `LaravelAddressing` singleton | `Inject<Addressing>`, `addressing().await`, `Addressing::new()` |
| `country($code, $locale)` | `country(code)`, `country_in(code, locale)` |
| `countryOrFail()` → `CountryNotFoundException` | `country_or_fail()` → `Error::CountryNotFound` |
| `countries($locale)`, `->toSelectArray()` | `countries()`, `countries_in(locale)`, `country_list()` |
| `countryByName()`, `findCountry()` | `country_by_name()`, `find_country()` |
| `Country::getCountryCode/Name/ThreeLetterCode/NumericCode/CurrencyCode/Locale()` | `code()`, `name()`, `three_letter_code()`, `numeric_code()`, `currency_code()`, `locale()` |
| `Country::getTimezones()` (PHP intl) | — (not ported) |
| `Country::addressFormat()` | `address_format()` → `AddressFormat` |
| `getAdministrativeAreaLabel()`, `getLocalityLabel()` | `administrative_area_label()`, `locality_label()` |
| `administrativeAreas()`, `->toSelectArray()` | `administrative_areas()`, `administrative_area_list()` |
| `administrativeArea()`, `administrativeAreaOrFail()` | `administrative_area()`, `administrative_area_or_fail()` |
| `administrativeAreaByName()`, `findAdministrativeArea()` | `administrative_area_by_name()`, `find_administrative_area()` (also matches local names) |
| `Subdivision::getCode/LocalCode/Name/LocalName/IsoCode()` | `code()`, `local_code()`, `name()`, `local_name()`, `iso_code()` |
| `getPostalCodePattern()`, `getPostalCodePatternType()` | `postal_code_pattern()`, `postal_code_pattern_type()` |
| `getParent()`, `getChildren()` | `parent()`, `children()`, `child()`, `find_child()` |
| `is()` | `is()`, `==` |
| `country`, `country_code`, `country_name` rules | `rules::Country`, `rules::CountryCode`, `rules::CountryName` |
| `administrative_area[_code\|_name]:country` rules | `rules::AdministrativeArea[Code\|Name]::new().country_field(…)` |
| `postal_code:country,state` rule | `rules::PostalCode::new().country_field(…).administrative_area_field(…)` |
| — (commerceguys `AddressFormatConstraint`) | `AddressValidator`, `FieldOverrides`, `rules::ValidAddress` |
| — (commerceguys `DefaultFormatter`, `PostalLabelFormatter`) | `Formatter::new().format()`, `Formatter::postal_label().format_label()` |
| — (commerceguys `Address`) | `Address` (serde, `snake_case` and `camelCase`) |
| `/galahad/addressing/countries[/{code}/administrative-areas]` | same routes, same JSON |
| `config/addressing.php` | `AddressingConfig` |
| Translations (`laravel-addressing::validation.*`, `en` and `pt-br`) | The application's `lang/*.json`, by the English text; `pt_BR` included |
| `Macroable` entities | — (use extension traits) |

### Differences

- **Postal codes are anchored.** The PHP `PostalCodeRule` runs a country's pattern unanchored
  (`/\d{5}/i` accepts `x12345y`); this port requires the pattern to match the whole value, and
  an administrative area's `start` pattern to match its beginning, as commerceguys' own
  validator does. When the administrative area is known, the country's pattern still applies
  (PHP replaces it with the area's).
- **Local names.** `find_administrative_area` and `rules::AdministrativeArea` also match local
  codes and names (`東京都`, `서울특별시`). The formatter and `AddressValidator` follow commerceguys:
  a subdivision field must hold the exact code (`CA`, `Tokyo`).
- **`AddressValidator` also requires a known country**, as commerceguys' `CountryConstraint`
  together with `NotBlank` would: an empty or unknown `country_code` is `Violation::Country`.
  commerceguys' `AddressFormatConstraint` alone skips an empty country and validates an unknown
  one against the generic format.
- **Rules skip blank values**, as every laravel-rust custom rule; add `required` where needed.
  (The PHP rules' own "blank but required by the format" branch is unreachable for the same
  reason in Laravel.)
- **`Address` reads `null` as an empty field**, so a form's blank optional fields (which
  laravel-rust's default `ConvertEmptyStringsToNull` sends as `null`) pass. RON reads an
  `Address` back only with its `IMPLICIT_SOME` extension
  (`ron::Options::default().with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME)`).
- **Messages are translated by their English text**, not by a `validation.*` key, and the words
  they fill in (`state`, `zip code`) are translated too; PHP leaves those in English. The included
  Portuguese postal code message corrects a typo of the PHP package's (`para não ter`). The JSON
  routes' labels stay in English, as in PHP.
- Replace a message with the framework's `.message("…")`, chained in the
  derive (`#[validate(Country.message("…"))]`) or on `Rule::custom(PostalCode::new())`; the rule
  types themselves have no such method.
- `Country::getTimezones()` isn't ported (it needs ICU).

## Updating the data

```sh
php scripts/export-data.php path/to/commerceguys/addressing v1.x.y
php tests/fixtures/php_formatter.php path/to/vendor/autoload.php > tests/fixtures/php_formatter.json
./scripts/check
```

The first command regenerates `data/` and `src/data/embedded.rs`; the second regenerates the
PHP formatter output the formatting tests compare against. `scripts/check` also builds the crate against
laravel-rust's development branch (`scripts/check-framework`, which needs network).

## License

MIT, like the PHP package. The embedded data keeps its own licenses (Unicode License v3 for
CLDR, Apache 2.0 for libaddressinput, MIT for commerceguys/addressing): see
[data/LICENSE.md](data/LICENSE.md).
