//! Address formatting, as commerceguys/addressing's `DefaultFormatter` and
//! `PostalLabelFormatter`.

use crate::address;
use crate::subdivision::{self, Subdivision};
use crate::{Address, AddressField, AddressFormat, Country, locale};
use std::fmt::Write as _;

/// Formats addresses for display, as commerceguys' `DefaultFormatter`.
///
/// The address follows its country's format, with the country name in [`locale`](Self::locale)
/// on the last line (or on the first, for the major-to-minor local formats of countries such as
/// Japan when the address's locale matches). A subdivision field that holds the exact code of a
/// predefined subdivision (`CA`) is written with that code, or with its local code for an address
/// in the subdivision's locale (`東京都` for `Tokyo`); any other text is written as given, as
/// commerceguys does. By default the output is HTML: a
/// `<p translate="no">` with one `<span class="…">` per field and `<br>` between lines.
///
/// ```
/// use laravel_addressing::{Address, Formatter};
///
/// let address = Address::new("US")
///     .with_given_name("Jane")
///     .with_family_name("Doe")
///     .with_address_line1("1600 Amphitheatre Parkway")
///     .with_locality("Mountain View")
///     .with_administrative_area("CA")
///     .with_postal_code("94043");
///
/// assert_eq!(
///     Formatter::new().html(false).format(&address),
///     "Jane Doe\n1600 Amphitheatre Parkway\nMountain View, CA 94043\nUnited States",
/// );
/// ```
#[derive(Debug, Clone)]
pub struct Formatter {
    locale: String,
    html: bool,
    html_tag: String,
    html_attributes: Vec<(String, String)>,
}

impl Default for Formatter {
    fn default() -> Self {
        Self::new()
    }
}

impl Formatter {
    /// A formatter with commerceguys' defaults: English country names, HTML output in a
    /// `<p translate="no">`.
    #[must_use]
    pub fn new() -> Self {
        Self {
            locale: "en".to_owned(),
            html: true,
            html_tag: "p".to_owned(),
            html_attributes: vec![("translate".to_owned(), "no".to_owned())],
        }
    }

    /// The locale of the country name, such as `es` for `Estados Unidos`.
    #[must_use]
    pub fn locale(mut self, locale: impl Into<String>) -> Self {
        self.locale = locale.into();
        self
    }

    /// Whether to render HTML (the default) or plain text.
    #[must_use]
    pub const fn html(mut self, html: bool) -> Self {
        self.html = html;
        self
    }

    /// The HTML element that wraps the address, `p` by default.
    #[must_use]
    pub fn html_tag(mut self, tag: impl Into<String>) -> Self {
        self.html_tag = tag.into();
        self
    }

    /// The attributes of the wrapping element, `translate="no"` by default.
    #[must_use]
    pub fn html_attributes<K: Into<String>, V: Into<String>>(
        mut self,
        attributes: impl IntoIterator<Item = (K, V)>,
    ) -> Self {
        self.html_attributes = attributes
            .into_iter()
            .map(|(name, value)| (name.into(), value.into()))
            .collect();
        self
    }

    /// Formats `address`. An address whose country code is unknown is formatted with the generic
    /// format and the code in place of the country name.
    #[must_use]
    pub fn format(&self, address: &Address) -> String {
        self.render(address, &View::default)
    }

    fn render(&self, address: &Address, adjust: &dyn Fn() -> View) -> String {
        let code = address.country_code.to_uppercase();
        let format = AddressFormat::of_or_generic(&code);
        let local = format
            .local_format()
            .filter(|_| locale::match_candidates(format.locale(), Some(&address.locale)));
        let template = match local {
            Some(local) => format!("%country\n{local}"),
            None => format!("{}\n%country", format.format()),
        };

        let mut view = adjust();
        view.country = view.country.or_else(|| Some(self.country_name(&code)));
        let values = subdivision_values(address, &format);
        let mut elements: Vec<(String, String)> = vec![(
            "country".to_owned(),
            self.element("country", view.country.as_deref().unwrap_or_default()),
        )];
        for field in format.used_fields() {
            let value = view
                .fields
                .iter()
                .find(|(candidate, _)| *candidate == field)
                .map_or_else(
                    || {
                        values
                            .iter()
                            .find(|(candidate, _)| *candidate == field)
                            .map(|(_, value)| value.clone())
                    },
                    |(_, value)| Some(value.clone()),
                );
            let value = value.unwrap_or_else(|| address.get(field).to_owned());
            elements.push((
                field.as_str().to_owned(),
                self.element(&field.class(), &value),
            ));
        }

        let output = cleanup(&replace_tokens(&template, &elements));
        if !self.html {
            return output;
        }
        // As `DefaultFormatter::format()`: the space stays without attributes (`<p >`).
        let attributes = render_attributes(&self.html_attributes);
        format!(
            "<{} {attributes}>\n{}\n</{}>",
            self.html_tag,
            nl2br(&output),
            self.html_tag
        )
    }

    fn country_name(&self, code: &str) -> String {
        locale::resolve(&self.locale, "en")
            .and_then(|locale| Country::load(code, locale))
            .map_or_else(|| code.to_owned(), |country| country.name().to_owned())
    }

    fn element(&self, class: &str, value: &str) -> String {
        if address::is_empty(value) {
            String::new()
        } else if self.html {
            format!("<span class=\"{}\">{}</span>", escape(class), escape(value))
        } else {
            strip_tags(value)
        }
    }

    /// Formats `address` as a postal label sent from `origin_country`, as commerceguys'
    /// `PostalLabelFormatter` (whose output is plain text unless [`html`](Self::html) is set
    /// afterwards).
    ///
    /// The fields the country's format lists as upper case are written in upper case. For
    /// international mail the postal code gets the country's prefix (such as `CH-`) and the last
    /// line is the country's name in upper case, followed by its English name when they differ;
    /// domestic mail leaves the country out.
    ///
    /// ```
    /// use laravel_addressing::{Address, Formatter};
    ///
    /// let address = Address::new("US")
    ///     .with_given_name("Jane")
    ///     .with_family_name("Doe")
    ///     .with_address_line1("1600 Amphitheatre Parkway")
    ///     .with_locality("Mountain View")
    ///     .with_administrative_area("CA")
    ///     .with_postal_code("94043");
    ///
    /// assert_eq!(
    ///     Formatter::postal_label().locale("es").format_label(&address, "ES"),
    ///     "Jane Doe\n1600 Amphitheatre Parkway\nMOUNTAIN VIEW, CA 94043\nESTADOS UNIDOS - UNITED STATES",
    /// );
    /// ```
    #[must_use]
    pub fn format_label(&self, address: &Address, origin_country: &str) -> String {
        let code = address.country_code.to_uppercase();
        let Some(format) = AddressFormat::of(&code) else {
            return self.format(address);
        };
        let values = subdivision_values(address, &format);
        let adjust = || {
            let mut view = View::default();
            for field in format.uppercase_fields() {
                let value = values
                    .iter()
                    .find(|(candidate, _)| *candidate == field)
                    .map_or_else(|| address.get(field).to_owned(), |(_, value)| value.clone());
                view.fields.push((field, value.to_uppercase()));
            }
            if code.eq_ignore_ascii_case(origin_country) {
                view.country = Some(String::new());
            } else {
                let postal_code = view
                    .fields
                    .iter()
                    .find(|(field, _)| *field == AddressField::PostalCode)
                    .map_or_else(|| address.postal_code.clone(), |(_, value)| value.clone());
                // As `PostalLabelFormatter`, the prefix is written whenever the format uses the
                // field, even without a postal code (`CH- Bern`).
                if format.used_fields().contains(&AddressField::PostalCode) {
                    view.fields
                        .retain(|(field, _)| *field != AddressField::PostalCode);
                    view.fields.push((
                        AddressField::PostalCode,
                        format!(
                            "{}{postal_code}",
                            format.postal_code_prefix().unwrap_or_default()
                        ),
                    ));
                }
                let mut country = self.country_name(&code);
                let english = Country::load(&code, "en").map(|country| country.name());
                if let Some(english) = english.filter(|english| *english != country) {
                    let _ = write!(country, " - {english}");
                }
                view.country = Some(country.to_uppercase());
            }
            view
        };
        self.render(address, &adjust)
    }

    /// A formatter for postal labels: plain text, with commerceguys' other defaults. Format with
    /// [`format_label`](Self::format_label).
    #[must_use]
    pub fn postal_label() -> Self {
        Self::new().html(false)
    }
}

/// Values that replace the address's own, for the postal label.
#[derive(Default)]
struct View {
    country: Option<String>,
    fields: Vec<(AddressField, String)>,
}

/// The address's subdivision fields, replaced by the code (or local code, for an address in the
/// subdivision's locale) of the predefined subdivisions whose exact code they hold, as
/// `DefaultFormatter::getValues()`.
fn subdivision_values(address: &Address, format: &AddressFormat) -> Vec<(AddressField, String)> {
    let mut values = Vec::new();
    let Some(country) = Country::load(format.country_code(), "en") else {
        return values;
    };
    let mut parent: Option<Subdivision> = None;
    for field in format.used_subdivision_fields() {
        let value = address.get(field);
        if address::is_empty(value) {
            break;
        }
        let candidates = match &parent {
            Some(parent) => parent.children(),
            None => country.administrative_areas(),
        };
        let Some(found) = subdivision::by_exact_code(candidates, value) else {
            break;
        };
        let local = locale::match_candidates(Some(&address.locale), found.locale());
        let code = if local {
            found.local_code().unwrap_or(found.code())
        } else {
            found.code()
        };
        values.push((field, code.to_owned()));
        if !found.has_children() {
            break;
        }
        parent = Some(found);
    }
    values
}

/// Replaces each `%token` with its rendered value, longest token first, as PHP's `strtr`.
fn replace_tokens(template: &str, elements: &[(String, String)]) -> String {
    let mut output = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(percent) = rest.find('%') {
        output.push_str(&rest[..percent]);
        let after = &rest[percent + 1..];
        let token = elements
            .iter()
            .filter(|(name, _)| after.starts_with(name.as_str()))
            .max_by_key(|(name, _)| name.len());
        if let Some((name, value)) = token {
            output.push_str(value);
            rest = &after[name.len()..];
        } else {
            output.push('%');
            rest = after;
        }
    }
    output.push_str(rest);
    output
}

/// The characters PHP's `trim()` removes by default.
const PHP_TRIM: [char; 6] = [' ', '\t', '\n', '\r', '\0', '\x0B'];

/// What PCRE's `\s` matches without the `u` flag: ASCII whitespace only.
const fn is_pcre_space(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\x0B' | '\x0C' | '\r')
}

/// Drops leading `-` and `,`, collapses runs of whitespace and removes empty lines, as
/// `cleanupOutput()`: `trim(preg_replace('/^[-,]+/', '', $line, 1))`, then
/// `preg_replace('/\s\s+/', ' ', $line)`, then `array_filter()` (which also drops `"0"`).
fn cleanup(output: &str) -> String {
    output
        .split('\n')
        .map(|line| collapse_spaces(line.trim_start_matches(['-', ',']).trim_matches(PHP_TRIM)))
        .filter(|line| !address::is_empty(line))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Replaces every run of two or more ASCII whitespace characters with one space, keeping a
/// single one as it is.
fn collapse_spaces(line: &str) -> String {
    let mut output = String::with_capacity(line.len());
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        if is_pcre_space(c) && chars.peek().copied().is_some_and(is_pcre_space) {
            while chars.peek().copied().is_some_and(is_pcre_space) {
                chars.next();
            }
            output.push(' ');
        } else {
            output.push(c);
        }
    }
    output
}

/// Inserts `<br>` before every line break, as PHP's `nl2br($value, false)`: `\r\n` and `\n\r`
/// count as one break.
fn nl2br(value: &str) -> String {
    let mut output = String::with_capacity(value.len() + value.len() / 8);
    let mut chars = value.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\n' || c == '\r' {
            output.push_str("<br>");
            output.push(c);
            let pair = if c == '\n' { '\r' } else { '\n' };
            if chars.peek() == Some(&pair) {
                output.push(pair);
                chars.next();
            }
        } else {
            output.push(c);
        }
    }
    output
}

fn render_attributes(attributes: &[(String, String)]) -> String {
    attributes
        .iter()
        .map(|(name, value)| format!("{name}=\"{}\"", escape(value)))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Escapes HTML as `htmlspecialchars($value, ENT_QUOTES)`.
fn escape(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for character in value.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#039;"),
            other => escaped.push(other),
        }
    }
    escaped
}

/// Removes HTML tags from plain-text output, as `strip_tags()`.
fn strip_tags(value: &str) -> String {
    let mut stripped = String::with_capacity(value.len());
    let mut in_tag = false;
    for character in value.chars() {
        match character {
            '<' => in_tag = true,
            '>' if in_tag => in_tag = false,
            other if !in_tag => stripped.push(other),
            _ => {}
        }
    }
    stripped
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleanup_matches_commerceguys() {
        assert_eq!(cleanup(", Foo  Bar \n\n- \n x"), "Foo Bar\nx");
        assert_eq!(
            cleanup("12\tMain St\n0\nA\u{a0}\u{a0}B"),
            "12\tMain St\nA\u{a0}\u{a0}B"
        );
        assert_eq!(cleanup("Jane\t Doe"), "Jane Doe");
    }

    #[test]
    fn nl2br_matches_php() {
        assert_eq!(
            nl2br("a\nb\r\nc\rd\n\re"),
            "a<br>\nb<br>\r\nc<br>\rd<br>\n\re"
        );
    }

    #[test]
    fn tokens_prefer_the_longest_name() {
        let elements = [
            ("addressLine1".to_owned(), "A".to_owned()),
            ("locality".to_owned(), "L".to_owned()),
        ];
        assert_eq!(
            replace_tokens("%addressLine1 %locality 100%", &elements),
            "A L 100%"
        );
    }

    #[test]
    fn escapes_and_strips() {
        assert_eq!(escape("<a href='x'>&"), "&lt;a href=&#039;x&#039;&gt;&amp;");
        assert_eq!(strip_tags("<b>Bold</b> text"), "Bold text");
    }
}
