//! Countries, subdivisions, postal address formats and address validation for
//! [laravel-rust](https://docs.rs/laravel-rust), ported from
//! [galahad/laravel-addressing](https://github.com/glhd/laravel-addressing).
//!
//! The data is [CLDR](https://cldr.unicode.org/)'s country names in 138 locales and
//! [Google's libaddressinput](https://github.com/google/libaddressinput)'s address formats and
//! subdivisions, as curated by [commerceguys/addressing](https://github.com/commerceguys/addressing)
//! (which the PHP package wraps). It is embedded in the binary and parsed the first time it's
//! used, so lookups need no I/O.
//!
//! ```
//! use laravel_addressing::{Address, Addressing, AddressValidator, Formatter};
//!
//! let addressing = Addressing::new();
//! let us = addressing.country("US").unwrap();
//! assert_eq!(us.name(), "United States");
//! assert_eq!(us.administrative_area("NY").unwrap().name(), "New York");
//!
//! let address = Address::new("US")
//!     .with_given_name("Jane")
//!     .with_family_name("Doe")
//!     .with_address_line1("350 Fifth Avenue")
//!     .with_locality("New York")
//!     .with_administrative_area("NY")
//!     .with_postal_code("10118");
//! assert!(AddressValidator::new().passes(&address));
//! assert_eq!(
//!     addressing.format(&address),
//!     "Jane Doe\n350 Fifth Avenue\nNew York, NY 10118\nUnited States",
//! );
//! ```
//!
//! In an application, add [`service_provider`] to register the [`Addressing`] service, which
//! names countries in the application's current language, and the JSON routes, and validate input
//! with the [`rules`].

mod address;
mod addressing;
mod config;
mod country;
mod data;
mod error;
mod format;
mod formatter;
pub mod locale;
mod provider;
pub mod rules;
mod subdivision;
mod validator;

pub use crate::address::Address;
pub use crate::addressing::{Addressing, addressing};
pub use crate::config::AddressingConfig;
pub use crate::country::Country;
pub use crate::error::Error;
pub use crate::format::{AddressField, AddressFormat, PatternType};
pub use crate::formatter::Formatter;
pub use crate::provider::{AddressingServiceProvider, routes, service_provider};
pub use crate::subdivision::Subdivision;
pub use crate::validator::{AddressValidator, FieldOverrides, Violation};

/// The README's examples, compiled and run as doctests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
