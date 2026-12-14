//! Locale resolution, as commerceguys/addressing's `Locale` class does it.
//!
//! A locale such as `es_MX` is canonicalized to `es-MX`, then resolved through its CLDR parents
//! (`es-MX` → `es-419` → `es`) to the first locale that has data, and finally to the fallback.

use crate::data;

/// Canonicalizes a locale: `es_mx` becomes `es-MX` and `zh-hant` becomes `zh-Hant`.
#[must_use]
pub fn canonicalize(locale: &str) -> String {
    locale
        .replace('_', "-")
        .to_lowercase()
        .split('-')
        .enumerate()
        .map(|(index, part)| match (index, part.len()) {
            (0, _) => part.to_owned(),
            (_, 4) => {
                let mut chars = part.chars();
                chars.next().map_or_else(String::new, |first| {
                    first.to_uppercase().chain(chars).collect()
                })
            }
            _ => part.to_uppercase(),
        })
        .collect::<Vec<_>>()
        .join("-")
}

fn parent(locale: &str) -> Option<&str> {
    let parent = data::locales()
        .parents
        .get(locale)
        .map(String::as_str)
        .or_else(|| locale.rsplit_once('-').map(|(prefix, _)| prefix));
    // There is no data for the root locale; the fallback is friendlier.
    parent.filter(|parent| *parent != "und")
}

fn alias(locale: &str) -> &str {
    data::locales()
        .aliases
        .get(locale)
        .map_or(locale, String::as_str)
}

/// Walk the locale and its parents without allocating a string for each step.
fn candidates(locale: &str) -> impl Iterator<Item = &str> {
    std::iter::successors(Some(locale), |current| parent(current))
}

/// Resolves `locale` to a locale that has country names, falling back to `fallback`.
pub(crate) fn resolve(locale: &str, fallback: &str) -> Option<&'static str> {
    let available = &data::locales().available;
    let lookup = |start: &str| candidates(start).find_map(|candidate| available.get(candidate));
    lookup(alias(&canonicalize(locale)))
        .or_else(|| lookup(&canonicalize(fallback)))
        .map(String::as_str)
}

/// Whether two locales share a candidate, so `ja-JP` matches `ja`. Empty locales never match.
pub(crate) fn match_candidates(first: Option<&str>, second: Option<&str>) -> bool {
    match (first, second) {
        (Some(first), Some(second)) if !first.is_empty() && !second.is_empty() => {
            let first = canonicalize(first);
            let second = canonicalize(second);
            let second = alias(&second);
            candidates(alias(&first)).any(|a| candidates(second).any(|b| a == b))
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonicalizes_like_commerceguys() {
        assert_eq!(canonicalize("es_mx"), "es-MX");
        assert_eq!(canonicalize("ZH-hant-hk"), "zh-Hant-HK");
        assert_eq!(canonicalize("en"), "en");
    }

    #[test]
    fn resolves_through_parents_and_fallback() {
        assert_eq!(resolve("es_MX", "en"), Some("es-MX"));
        assert_eq!(resolve("es-ES", "en"), Some("es"));
        assert_eq!(resolve("en-GB", "en"), Some("en-001"));
        assert_eq!(resolve("pt-BR", "en"), Some("pt"));
        assert_eq!(resolve("xx", "fr"), Some("fr"));
        assert_eq!(resolve("xx", "yy"), None);
    }

    #[test]
    fn resolves_every_embedded_locale_before_its_fallback() {
        for locale in &data::locales().available {
            if alias(locale) == locale {
                assert_eq!(resolve(locale, "fr"), Some(locale.as_str()));
            }
        }
        assert_eq!(resolve("xx", "en_GB"), Some("en-001"));
    }

    #[test]
    fn matches_candidates() {
        assert!(match_candidates(Some("ja"), Some("ja-JP")));
        assert!(!match_candidates(Some("ja"), Some("en")));
        assert!(!match_candidates(None, Some("en")));
        assert!(!match_candidates(Some(""), Some("")));
    }
}
