//! Translations shared by every DABoxide interface.
//!
//! The texts are in `locales/<language>/app.ftl`, in the [Fluent] format. To add a
//! language, translate that file and add a line to [`LANGUAGES`].
//!
//! [Fluent]: https://projectfluent.org

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentResource, FluentValue};
use unic_langid::LanguageIdentifier;

/// An available language.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Language {
    pub code: &'static str,
    /// The language's name for itself.
    pub name: &'static str,
    /// Written from right to left.
    pub rtl: bool,
    numbers: Numbers,
    source: &'static str,
}

/// How a language writes numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Numbers {
    /// 1.5
    Point,
    /// 1,5
    Comma,
    /// ۱٫۵
    Persian,
}

impl Numbers {
    fn write(self, text: &str) -> String {
        text.chars()
            .map(|c| match (self, c) {
                (_, '-') => '\u{2212}',
                (Self::Comma, '.') => ',',
                (Self::Persian, '.') => '٫',
                (Self::Persian, '0'..='9') => {
                    char::from_u32(u32::from('۰') + u32::from(c) - u32::from('0')).unwrap_or(c)
                }
                _ => c,
            })
            .collect()
    }
}

macro_rules! language {
    ($code:literal, $name:literal, $numbers:ident) => {
        language!($code, $name, $numbers, false)
    };
    ($code:literal, $name:literal, $numbers:ident, $rtl:literal) => {
        Language {
            code: $code,
            name: $name,
            rtl: $rtl,
            numbers: Numbers::$numbers,
            source: include_str!(concat!("../locales/", $code, "/app.ftl")),
        }
    };
}

/// All languages, sorted by name for display. English is the fallback.
pub const LANGUAGES: &[Language] = &[
    language!("az", "Azərbaycanca", Comma),
    language!("cs", "Čeština", Comma),
    language!("da", "Dansk", Comma),
    language!("de", "Deutsch", Comma),
    language!("et", "Eesti", Comma),
    language!("en", "English", Point),
    language!("es", "Español", Comma),
    language!("fr", "Français", Comma),
    language!("hr", "Hrvatski", Comma),
    language!("it", "Italiano", Comma),
    language!("lb", "Lëtzebuergesch", Comma),
    language!("mt", "Malti", Point),
    language!("nl", "Nederlands", Comma),
    language!("nb", "Norsk bokmål", Comma),
    language!("pl", "Polski", Comma),
    language!("sl", "Slovenščina", Comma),
    language!("sv", "Svenska", Comma),
    language!("tr", "Türkçe", Comma),
    language!("el", "Ελληνικά", Comma),
    language!("uk", "Українська", Comma),
    language!("ar", "العربية", Point, true),
    language!("fa", "فارسی", Persian, true),
    language!("ko", "한국어", Point),
];

/// A value to insert into a text.
pub type Value<'a> = FluentValue<'a>;

/// Provides all texts in one language.
pub struct Translator {
    language: Language,
    bundle: FluentBundle<FluentResource>,
    fallback: Option<FluentBundle<FluentResource>>,
}

impl Translator {
    /// Uses the given language, or the system's when it is `None` or unknown.
    #[must_use]
    pub fn new(code: Option<&str>) -> Self {
        let language = code.and_then(find).unwrap_or_else(system);
        let fallback = (language.code != "en").then(|| bundle(&english()));
        Self {
            language,
            bundle: bundle(&language),
            fallback,
        }
    }

    #[must_use]
    pub fn language(&self) -> Language {
        self.language
    }

    /// Looks up a text.
    #[must_use]
    pub fn tr(&self, key: &str) -> String {
        self.format(key, None)
    }

    /// Looks up a text and fills in values.
    #[must_use]
    pub fn tr_with(&self, key: &str, values: &[(&str, Value)]) -> String {
        let args: FluentArgs = values.iter().map(|(k, v)| (*k, v.clone())).collect();
        self.format(key, Some(&args))
    }

    fn format(&self, key: &str, args: Option<&FluentArgs>) -> String {
        let text = std::iter::once(&self.bundle)
            .chain(&self.fallback)
            .find_map(|bundle| {
                let pattern = bundle.get_message(key)?.value()?;
                let mut problems = Vec::new();
                Some(
                    bundle
                        .format_pattern(pattern, args, &mut problems)
                        .into_owned(),
                )
            })
            .unwrap_or_else(|| key.to_owned());
        // Many systems guess the direction from the first letter, which is wrong for
        // texts that begin with a name like RTL-SDR.
        if self.language.rtl && text.starts_with(|c: char| c.is_ascii_alphabetic()) {
            format!("\u{200f}{text}")
        } else {
            text
        }
    }

    /// Writes a number the way the language does.
    #[must_use]
    pub fn decimal(&self, value: f64, digits: usize) -> String {
        self.language.numbers.write(&format!("{value:.digits$}"))
    }

    /// Writes a number with its unit.
    #[must_use]
    pub fn quantity(&self, value: f64, digits: usize, unit: &str) -> String {
        self.ltr(format!("{} {unit}", self.decimal(value, digits)))
    }

    /// Keeps technical details in their order within right-to-left text. These marks are
    /// older than those for isolated text, which Windows' interface ignores.
    #[must_use]
    pub fn ltr(&self, text: String) -> String {
        if self.language.rtl {
            format!("\u{202a}{text}\u{202c}")
        } else {
            text
        }
    }

    /// The original text, for the web page to fill in. Plural forms are not supported.
    #[must_use]
    pub fn raw(&self, key: &str) -> Option<&'static str> {
        self.language.source.lines().find_map(|line| {
            let (name, text) = line.split_once(" = ")?;
            (name == key).then_some(text)
        })
    }
}

fn bundle(language: &Language) -> FluentBundle<FluentResource> {
    let id: LanguageIdentifier = language.code.parse().unwrap_or_default();
    let mut bundle = FluentBundle::new_concurrent(vec![id]);
    // Direction marks around inserted names only matter in right-to-left text.
    bundle.set_use_isolating(language.rtl);
    if language.numbers == Numbers::Persian {
        bundle.set_formatter(Some(|value, _| match value {
            FluentValue::Number(n) => Some(Numbers::Persian.write(&n.as_string())),
            _ => None,
        }));
    }
    // The tests make sure that all files are free of errors.
    let resource = FluentResource::try_new(language.source.into()).unwrap_or_else(|(r, _)| r);
    let _ = bundle.add_resource(resource);
    bundle
}

fn english() -> Language {
    LANGUAGES[LANGUAGES.iter().position(|l| l.code == "en").unwrap_or(0)]
}

/// Finds a language by its code, such as `de`, `de-AT` or `pt_BR.UTF-8`.
#[must_use]
pub fn find(code: &str) -> Option<Language> {
    let base = code.split(['-', '_', '.', '@']).next()?.to_lowercase();
    let base = match base.as_str() {
        // Both written forms of Norwegian, and the language as a whole.
        "no" | "nn" => "nb",
        other => other,
    };
    LANGUAGES.iter().find(|l| l.code == base).copied()
}

/// The best language for a list of preferences, most wanted first.
#[must_use]
pub fn negotiate<'a>(wanted: impl IntoIterator<Item = &'a str>) -> Language {
    wanted.into_iter().find_map(find).unwrap_or_else(english)
}

fn system() -> Language {
    let wanted: Vec<String> = sys_locale::get_locales().collect();
    negotiate(wanted.iter().map(String::as_str))
}

#[cfg(test)]
mod tests {
    use super::*;
    use fluent_syntax::ast::Entry;
    use std::collections::{BTreeMap, BTreeSet};

    /// Every message with the names of the values it uses.
    fn messages(language: &Language) -> BTreeMap<String, BTreeSet<String>> {
        let parsed = fluent_syntax::parser::parse(language.source)
            .unwrap_or_else(|(_, errors)| panic!("{}: {errors:?}", language.code));
        let mut found = BTreeMap::new();
        for entry in &parsed.body {
            if let Entry::Message(m) = entry {
                let text = format!("{m:?}");
                let values = text
                    .split("VariableReference { id: Identifier { name: \"")
                    .skip(1)
                    .filter_map(|rest| Some(rest.split_once('"')?.0.to_owned()))
                    .collect();
                let twice = found.insert(m.id.name.to_owned(), values);
                assert!(
                    twice.is_none(),
                    "{}: {} appears twice",
                    language.code,
                    m.id.name
                );
            }
        }
        found
    }

    #[test]
    fn languages_are_complete() {
        let english = messages(&english());
        for language in LANGUAGES {
            let own = messages(language);
            for (key, values) in &english {
                let translated = own.get(key);
                assert_eq!(translated, Some(values), "{}: {key}", language.code);
            }
            let extra: Vec<_> = own.keys().filter(|k| !english.contains_key(*k)).collect();
            assert!(extra.is_empty(), "{}: {extra:?}", language.code);
        }
    }

    /// Translators should not have to work on texts that nobody sees.
    #[test]
    fn all_texts_are_used() {
        fn read(folder: &std::path::Path, all: &mut String) {
            for entry in std::fs::read_dir(folder).unwrap().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    read(&path, all);
                } else if let Ok(text) = std::fs::read_to_string(&path) {
                    all.push_str(&text);
                }
            }
        }
        let top = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut code = String::new();
        for folder in [
            "apps",
            "crates/cli",
            "crates/core/src",
            "crates/ui",
            "crates/web",
        ] {
            read(&top.join(folder), &mut code);
        }
        let used = |key: &str| {
            ['"', '\'']
                .iter()
                .any(|q| code.contains(&format!("{q}{key}{q}")))
        };
        let unused: Vec<_> = messages(&english())
            .into_keys()
            .filter(|key| !used(key) && !key.strip_suffix("-text").is_some_and(used))
            .collect();
        assert!(unused.is_empty(), "{unused:?}");
    }

    #[test]
    fn chooses_a_language() {
        assert_eq!(negotiate(["xx-YY", "de-AT", "en"]).code, "de");
        assert_eq!(negotiate(["de_DE.UTF-8"]).code, "de");
        assert_eq!(negotiate(["fa-IR"]).code, "fa");
        assert_eq!(negotiate(["nn-NO"]).code, "nb");
        assert_eq!(negotiate(["tlh"]).code, "en");
        assert_eq!(negotiate([]).code, "en");
    }

    #[test]
    fn fills_in_values() {
        let t = Translator::new(Some("en"));
        assert_eq!(
            t.tr_with("scan-found", &[("count", 1.into())]),
            "1 station found"
        );
        assert_eq!(
            t.tr_with("scan-found", &[("count", 61.into())]),
            "61 stations found"
        );
        assert_eq!(t.tr("nonsense"), "nonsense");
        let t = Translator::new(Some("de"));
        assert_eq!(
            t.tr_with("scan-channel", &[("channel", "11D".into())]),
            "Kanal 11D wird durchsucht …"
        );
        assert_eq!(t.decimal(-12.34, 1), "−12,3");
        let persian = Translator::new(Some("fa"));
        assert!(persian.tr("receiver-connected").starts_with('\u{200f}'));
        assert_eq!(persian.decimal(-12.34, 1), "−۱۲٫۳");
        assert_eq!(persian.quantity(1.5, 1, "dB"), "\u{202a}۱٫۵ dB\u{202c}");
        assert!(
            persian
                .tr_with("scan-found", &[("count", 61.into())])
                .contains("۶۱")
        );
        assert_eq!(
            t.raw("scan-channel"),
            Some("Kanal { $channel } wird durchsucht …")
        );
    }
}
