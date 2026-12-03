//! Localized text.
//!
//! Every user-visible string is a [`Loc`] value under [`strings`]. View code
//! never carries a language decision: it asks a [`Locale`] for the text at paint
//! time, so switching languages cannot leave stale copy on screen.
//!
//! The tests in `guard_tests` enforce the invariants that keep this honest:
//! CJK literals exist only under `i18n/strings/`, and `loc` always reads
//! Chinese first.

use serde::{Deserialize, Deserializer, Serialize, de::Error as _, ser::SerializeMap};

pub mod strings;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Locale {
    #[default]
    En,
    Zh,
}

impl Locale {
    pub const ALL: [Self; 2] = [Self::En, Self::Zh];

    /// The only place a string becomes language-specific text.
    pub const fn of(self, text: Loc) -> &'static str {
        match self {
            Self::En => text.en,
            Self::Zh => text.zh,
        }
    }

    /// CJK glyphs read smaller at the same size, so inflate once here instead of
    /// carrying a second type scale through every view.
    pub const fn scale(self) -> f32 {
        match self {
            Self::En => 1.0,
            Self::Zh => 1.07,
        }
    }

    /// The language a toggle switches to.
    pub const fn toggled(self) -> Self {
        match self {
            Self::En => Self::Zh,
            Self::Zh => Self::En,
        }
    }

    pub fn from_system() -> Self {
        #[cfg(windows)]
        {
            // Primary language id 0x04 covers every Chinese sublanguage.
            let language = unsafe { windows::Win32::Globalization::GetUserDefaultUILanguage() };
            if language & 0x03ff == 0x04 {
                return Self::Zh;
            }
        }
        Self::En
    }
}

impl<'de> Deserialize<'de> for Locale {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        /// Settings written before the locale enum stored a bare boolean.
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Raw {
            Name(String),
            English(bool),
        }
        match Raw::deserialize(deserializer)? {
            Raw::Name(name) if name.eq_ignore_ascii_case("zh") => Ok(Self::Zh),
            Raw::Name(name) if name.eq_ignore_ascii_case("en") => Ok(Self::En),
            Raw::English(true) => Ok(Self::En),
            Raw::English(false) => Ok(Self::Zh),
            Raw::Name(name) => Err(D::Error::custom(format!("unknown locale: {name}"))),
        }
    }
}

/// One string in every supported language. Both halves are mandatory, so a
/// translation cannot be forgotten without failing to compile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Loc {
    pub zh: &'static str,
    pub en: &'static str,
}

/// Declares a localized string. Chinese first, English second.
pub const fn loc(zh: &'static str, en: &'static str) -> Loc {
    Loc { zh, en }
}

/// A failure the user is shown.
///
/// Storing this instead of a display string is what keeps the wording in the
/// language chosen at paint time: switching languages re-renders instead of
/// leaving yesterday's sentence on screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Issue {
    /// Prose the app wrote, translated like any other string.
    Prose(Loc),
    /// Prose framing a verbatim value, such as an export destination.
    Composed { text: Loc, detail: String },
    /// Verbatim backend diagnostic. Deliberately untranslated: it is what a bug
    /// report quotes, and half-translated technical text reads worse than none.
    Diagnostic(String),
}

impl Issue {
    pub fn text(&self, locale: Locale) -> String {
        match self {
            Self::Prose(text) => locale.of(*text).to_owned(),
            Self::Composed { text, detail } => format!("{} · {detail}", locale.of(*text)),
            Self::Diagnostic(detail) => detail.clone(),
        }
    }
}

/// Diagnostics record both readings rather than whichever language happened to
/// be active when the report was written.
impl Serialize for Issue {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(None)?;
        match self {
            Self::Prose(text) => {
                map.serialize_entry("zh", text.zh)?;
                map.serialize_entry("en", text.en)?;
            }
            Self::Composed { text, detail } => {
                map.serialize_entry("zh", text.zh)?;
                map.serialize_entry("en", text.en)?;
                map.serialize_entry("detail", detail)?;
            }
            Self::Diagnostic(detail) => map.serialize_entry("diagnostic", detail)?,
        }
        map.end()
    }
}

/// Formats a sentence that carries values. Placeholders are captured inline, so
/// neither branch takes an argument list that could fall out of order.
macro_rules! tfmt {
    ($locale:expr, $zh:literal, $en:literal) => {
        match $locale {
            $crate::i18n::Locale::Zh => ::std::format!($zh),
            $crate::i18n::Locale::En => ::std::format!($en),
        }
    };
}
pub(crate) use tfmt;

#[cfg(test)]
mod guard_tests;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_locale_renders_both_halves() {
        let text = loc("中文", "English");
        assert_eq!(Locale::Zh.of(text), "中文");
        assert_eq!(Locale::En.of(text), "English");
        for locale in Locale::ALL {
            assert!(!locale.of(text).is_empty());
        }
    }

    #[test]
    fn cjk_type_is_inflated_once() {
        assert!(Locale::Zh.scale() > Locale::En.scale());
        assert_eq!(Locale::En.scale(), 1.0);
    }

    #[test]
    fn settings_written_before_the_locale_enum_still_load() {
        assert_eq!(serde_json::from_str::<Locale>("true").unwrap(), Locale::En);
        assert_eq!(serde_json::from_str::<Locale>("false").unwrap(), Locale::Zh);
        assert_eq!(
            serde_json::from_str::<Locale>("\"en\"").unwrap(),
            Locale::En
        );
        assert_eq!(
            serde_json::from_str::<Locale>("\"zh\"").unwrap(),
            Locale::Zh
        );
        assert!(serde_json::from_str::<Locale>("\"fr\"").is_err());
    }

    #[test]
    fn locale_round_trips_through_its_serialized_name() {
        for locale in Locale::ALL {
            let encoded = serde_json::to_string(&locale).unwrap();
            assert_eq!(serde_json::from_str::<Locale>(&encoded).unwrap(), locale);
        }
    }

    #[test]
    fn formatted_sentences_follow_the_locale() {
        let dropped = 3;
        assert_eq!(
            tfmt!(
                Locale::Zh,
                "丢弃 {dropped} 个包",
                "Dropped {dropped} packets"
            ),
            "丢弃 3 个包"
        );
        assert_eq!(
            tfmt!(
                Locale::En,
                "丢弃 {dropped} 个包",
                "Dropped {dropped} packets"
            ),
            "Dropped 3 packets"
        );
    }

    #[test]
    fn an_issue_keeps_its_language_until_it_is_painted() {
        let prose = Issue::Prose(loc("中文", "English"));
        assert_eq!(prose.text(Locale::Zh), "中文");
        assert_eq!(prose.text(Locale::En), "English");
        assert_eq!(prose.text(Locale::En), prose.text(Locale::En));
    }

    #[test]
    fn diagnostics_are_never_translated() {
        let diagnostic = Issue::Diagnostic("control queue unavailable: full".into());
        for locale in Locale::ALL {
            assert_eq!(diagnostic.text(locale), "control queue unavailable: full");
        }
    }

    #[test]
    fn toggling_reaches_the_other_language_and_back() {
        for locale in Locale::ALL {
            assert_eq!(locale.toggled().toggled(), locale);
            assert_ne!(locale.toggled(), locale);
        }
    }
}
