//! Text in the player's language, from the Fluent files in assets/locales.
//!
//! Nothing on screen is written in code: an entity carries a [Tr] (a message id and
//! its arguments) and [translate] keeps its text right through language changes.

use bevy::prelude::*;
use fluent_bundle::{FluentArgs, FluentResource, FluentValue, concurrent::FluentBundle};
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

/// To add a language: its file in assets/locales, a variant here, a row in each match.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    #[serde(rename = "en")]
    English,
    #[serde(rename = "es")]
    Spanish,
    #[serde(rename = "de")]
    German,
    #[serde(rename = "fr")]
    French,
    #[serde(rename = "pt-BR")]
    Portuguese,
    #[serde(rename = "ja")]
    Japanese,
    #[serde(rename = "zh-CN")]
    SimplifiedChinese,
    #[serde(rename = "zh-TW")]
    TraditionalChinese,
}

/// A font. The same character is drawn in one way in Taiwan, in another in China and in a
/// third in Japan, so each has its own; assets/fonts/subset.py makes them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Letters {
    /// Traditional Chinese, and all that is written in Latin letters.
    Traditional,
    Japanese,
    Simplified,
}

impl Letters {
    pub const ALL: [Self; 3] = [Self::Traditional, Self::Japanese, Self::Simplified];

    pub fn font(self) -> &'static [u8] {
        match self {
            Self::Traditional => include_bytes!("../assets/fonts/traditional.ttf"),
            Self::Japanese => include_bytes!("../assets/fonts/japanese.ttf"),
            Self::Simplified => include_bytes!("../assets/fonts/simplified.ttf"),
        }
    }
}

impl Language {
    pub const ALL: [Self; 8] = [
        Self::English,
        Self::German,
        Self::Spanish,
        Self::French,
        Self::Portuguese,
        Self::Japanese,
        Self::SimplifiedChinese,
        Self::TraditionalChinese,
    ];

    pub fn tag(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Spanish => "es",
            Self::German => "de",
            Self::French => "fr",
            Self::Portuguese => "pt-BR",
            Self::Japanese => "ja",
            Self::SimplifiedChinese => "zh-CN",
            Self::TraditionalChinese => "zh-TW",
        }
    }

    fn source(self) -> &'static str {
        match self {
            Self::English => include_str!("../assets/locales/en.ftl"),
            Self::Spanish => include_str!("../assets/locales/es.ftl"),
            Self::German => include_str!("../assets/locales/de.ftl"),
            Self::French => include_str!("../assets/locales/fr.ftl"),
            Self::Portuguese => include_str!("../assets/locales/pt-BR.ftl"),
            Self::Japanese => include_str!("../assets/locales/ja.ftl"),
            Self::SimplifiedChinese => include_str!("../assets/locales/zh-CN.ftl"),
            Self::TraditionalChinese => include_str!("../assets/locales/zh-TW.ftl"),
        }
    }

    /// Picks the language for a system locale such as "zh-Hant-HK" or "en-GB".
    pub fn for_locale(locale: &str) -> Self {
        // Some systems write it as "es_MX.UTF-8".
        let locale = locale.to_ascii_lowercase();
        let mut parts = locale.split(['-', '_', '.']);
        match parts.next().unwrap_or_default() {
            "es" => Self::Spanish,
            "de" => Self::German,
            "fr" => Self::French,
            // Portugal writes much as Brazil does, and has no translation of its own.
            "pt" => Self::Portuguese,
            "ja" => Self::Japanese,
            // The script decides where it is named, and otherwise the region.
            "zh" => match parts.find(|part| ["hans", "hant", "tw", "hk", "mo"].contains(part)) {
                None | Some("hans") => Self::SimplifiedChinese,
                Some(_) => Self::TraditionalChinese,
            },
            _ => Self::English,
        }
    }

    /// An AI translated its texts, which the list of languages says.
    pub fn by_ai(self) -> bool {
        !matches!(self, Self::English | Self::TraditionalChinese)
    }

    pub fn letters(self) -> Letters {
        match self {
            Self::Japanese => Letters::Japanese,
            Self::SimplifiedChinese => Letters::Simplified,
            Self::English
            | Self::Spanish
            | Self::German
            | Self::French
            | Self::Portuguese
            | Self::TraditionalChinese => Letters::Traditional,
        }
    }

    pub fn of_system() -> Self {
        Self::for_locale(&sys_locale::get_locale().unwrap_or_default())
    }

    /// None for a language that this version does not know.
    pub fn of_tag(tag: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|language| language.tag() == tag)
    }

    /// What it calls itself, for those who cannot read the language the game is in.
    pub fn name(self) -> &'static str {
        self.source()
            .lines()
            .find_map(|line| line.strip_prefix("language-name = "))
            .expect("a language names itself")
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Arg {
    /// A whole number the message may choose a plural form by.
    Count(u64),
    /// A quantity shown short, such as 12.3K or 1.23萬.
    Amount(f64),
    /// With one decimal below ten, where a whole number would hide a difference.
    Percent(f64),
    /// Another message.
    Message(Cow<'static, str>),
    /// Another message with arguments of its own.
    Whole(Box<Tr>),
    /// The same in every language, such as a version.
    Text(&'static str),
}

/// A message id with its arguments.
#[derive(Component, Clone, Debug, PartialEq)]
#[require(Text)]
pub struct Tr {
    pub id: Cow<'static, str>,
    pub args: Vec<(&'static str, Arg)>,
}

impl Tr {
    pub fn new(id: impl Into<Cow<'static, str>>) -> Self {
        Self { id: id.into(), args: Vec::new() }
    }

    pub fn count(mut self, name: &'static str, value: impl Into<u64>) -> Self {
        self.args.push((name, Arg::Count(value.into())));
        self
    }

    pub fn amount(mut self, name: &'static str, value: f64) -> Self {
        self.args.push((name, Arg::Amount(value)));
        self
    }

    pub fn percent(mut self, name: &'static str, value: f64) -> Self {
        self.args.push((name, Arg::Percent(value)));
        self
    }

    pub fn text(mut self, name: &'static str, value: &'static str) -> Self {
        self.args.push((name, Arg::Text(value)));
        self
    }

    pub fn whole(mut self, name: &'static str, message: Self) -> Self {
        self.args.push((name, Arg::Whole(Box::new(message))));
        self
    }

    pub fn message(mut self, name: &'static str, id: impl Into<Cow<'static, str>>) -> Self {
        self.args.push((name, Arg::Message(id.into())));
        self
    }
}

#[derive(Resource)]
pub struct Locale {
    language: Language,
    bundle: FluentBundle<FluentResource>,
}

impl Locale {
    pub fn new(language: Language) -> Self {
        let resource = FluentResource::try_new(language.source().to_owned())
            .unwrap_or_else(|(_, errors)| panic!("{}: {errors:?}", language.tag()));
        let id = language.tag().parse().expect("language tags are valid");
        let mut bundle = FluentBundle::new_concurrent(vec![id]);
        // The isolation marks Fluent adds around arguments have no glyph in the font.
        bundle.set_use_isolating(false);
        bundle.add_resource(resource).expect("message ids are unique");
        Self { language, bundle }
    }

    pub fn language(&self) -> Language {
        self.language
    }

    pub fn text(&self, tr: &Tr) -> String {
        let mut args = FluentArgs::new();
        for (name, arg) in &tr.args {
            let value = match arg {
                Arg::Count(n) => FluentValue::from(*n as f64),
                Arg::Amount(n) => FluentValue::from(short_number(*n, self.language)),
                // What would round up to 10.0 is one of the larger ones.
                Arg::Percent(n) if *n < 9.95 => FluentValue::from(format!("{n:.1}")),
                Arg::Percent(n) => FluentValue::from(format!("{n:.0}")),
                Arg::Text(text) => FluentValue::from(*text),
                Arg::Whole(tr) => FluentValue::from(self.text(tr)),
                Arg::Message(id) => FluentValue::from(self.text(&Tr::new(id.clone()))),
            };
            args.set(*name, value);
        }
        let Some(pattern) = self.bundle.get_message(&tr.id).and_then(|m| m.value()) else {
            warn!("{}: no message {}", self.language.tag(), tr.id);
            return tr.id.to_string();
        };
        let mut errors = Vec::new();
        let text = self.bundle.format_pattern(pattern, Some(&args), &mut errors).into_owned();
        for error in errors {
            warn!("{}: {}: {error}", self.language.tag(), tr.id);
        }
        text
    }
}

/// Three significant digits with the unit the language counts in: thousands in the
/// languages in Latin letters, myriads (萬, 億, 兆) in Chinese and Japanese.
pub fn short_number(value: f64, language: Language) -> String {
    let (step, units): (f64, &[&str]) = match language {
        Language::English => (1e3, &["", "K", "M", "B", "T"]),
        // A thousand millions have no short name of their own, and "billón" is 10^12.
        Language::Spanish => (1e3, &["", "k", "M", "kM", "B"]),
        // Tausend, Million, Milliarde, Billion.
        Language::German => (1e3, &["", "k", "Mio", "Mrd", "Bio"]),
        // mille, million, milliard, billion.
        Language::French => (1e3, &["", "k", "M", "Md", "Bn"]),
        // mil, milhão, bilhão, trilhão.
        Language::Portuguese => (1e3, &["", "mil", "mi", "bi", "tri"]),
        Language::Japanese => (1e4, &["", "万", "億", "兆", "京"]),
        Language::SimplifiedChinese => (1e4, &["", "万", "亿", "兆", "京"]),
        Language::TraditionalChinese => (1e4, &["", "萬", "億", "兆", "京"]),
    };
    let mut scaled = value;
    let mut unit = 0;
    // The threshold is what would round up to a whole step.
    while scaled >= step - 0.5 && unit + 1 < units.len() {
        scaled /= step;
        unit += 1;
    }
    // Beyond the last unit, or what would round up to it.
    if scaled >= step - 0.5 {
        return format!("{value:.2e}");
    }
    let decimals = match scaled {
        _ if unit == 0 => 0,
        s if s < 9.995 => 2,
        s if s < 99.95 => 1,
        _ => 0,
    };
    format!("{scaled:.decimals$}{}", units[unit])
}

pub fn translate(locale: Res<Locale>, mut texts: Query<(Ref<Tr>, &mut Text)>) {
    for (tr, mut text) in &mut texts {
        if locale.is_changed() || tr.is_changed() {
            let new = locale.text(&tr);
            if text.0 != new {
                text.0 = new;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim;
    use std::collections::{BTreeMap, BTreeSet};

    /// Message id to the variables it uses.
    fn messages(language: Language) -> BTreeMap<String, BTreeSet<String>> {
        let mut found: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        let mut id = String::new();
        for line in language.source().lines().filter(|l| !l.starts_with('#')) {
            if let Some((name, _)) = line.split_once('=')
                && !line.starts_with(' ')
            {
                id = name.trim().to_owned();
                found.insert(id.clone(), BTreeSet::new());
            }
            for part in line.split('$').skip(1) {
                let end = part.find(|c: char| !c.is_alphanumeric()).unwrap_or(part.len());
                found.get_mut(&id).unwrap().insert(part[..end].to_owned());
            }
        }
        found
    }

    #[test]
    fn every_language_has_the_same_messages_and_variables() {
        let english = messages(Language::English);
        assert!(english.len() > 40);
        for language in Language::ALL {
            assert_eq!(messages(language), english, "{}", language.tag());
        }
    }

    #[test]
    fn every_message_the_code_asks_for_exists() {
        let known = messages(Language::English);
        // Every file but this one, so that a new one cannot be forgotten.
        let mut folders = vec![std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/src"))];
        let mut sources = Vec::new();
        while let Some(folder) = folders.pop() {
            for path in std::fs::read_dir(folder).unwrap().map(|entry| entry.unwrap().path()) {
                if path.is_dir() {
                    folders.push(path);
                } else if !path.ends_with("i18n.rs") {
                    sources.push(std::fs::read_to_string(path).unwrap());
                }
            }
        }
        let mut seen = 0;
        for source in &sources {
            for call in ["Tr::new(\"", "Page::new(\"", "Self::new(\"", ".message(\""] {
                for part in source.split(call).skip(1) {
                    // A message's first text is the argument it is for, the next one its id.
                    let nth = if call == ".message(\"" { 2 } else { 0 };
                    let literal = part.split('"').nth(nth).unwrap();
                    if literal.contains('{') {
                        continue; // a family of ids, checked below
                    }
                    assert!(known.contains_key(literal), "{literal}");
                    seen += 1;
                }
            }
        }
        assert!(seen > 60, "the scan found only {seen} ids");
        for i in 0..sim::HEROES {
            assert!(known.contains_key(&format!("hero-{i}")));
        }
        for i in 0..crate::hud::ENDING_PAGES {
            assert!(known.contains_key(&format!("ending-{i}-title")));
            assert!(known.contains_key(&format!("ending-{i}-text")));
        }
        for i in 0..sim::KEEPSAKE_KINDS {
            assert!(known.contains_key(&format!("keepsake-{i}")));
        }
        for i in 0..sim::KEEPSAKE_KINDS {
            assert!(known.contains_key(&format!("find-{i}")));
        }
        for i in 0..sim::RARITIES {
            assert!(known.contains_key(&format!("rarity-{i}")));
        }
        for i in 0..sim::MEETINGS {
            for part in ["", "-text", "-0", "-1"] {
                assert!(known.contains_key(&format!("meeting-{i}{part}")));
            }
        }
        for i in 0..sim::BURDENS {
            assert!(known.contains_key(&format!("burden-{i}")));
            assert!(known.contains_key(&format!("burden-{i}-does")));
        }
        for i in 0..sim::STRATA {
            assert!(known.contains_key(&format!("stratum-{i}")));
        }
        for i in 0..sim::MEMORIES {
            assert!(known.contains_key(&format!("memory-{i}-title")));
            assert!(known.contains_key(&format!("memory-{i}-text")));
        }
    }

    #[test]
    fn the_font_can_draw_every_character() {
        for language in Language::ALL {
            let covered = covered_characters(language.letters().font());
            // Every unit, and all that a number can be made of.
            let numbers: String = (0..25).map(|n| short_number(1.5 * 10f64.powi(n), language)).collect();
            let all = language.source().chars().chain(numbers.chars()).chain("0123456789.e%+-".chars());
            for c in all.filter(|&c| c != '\n') {
                let help = "run assets/fonts/subset.py";
                assert!(covered.contains(&(c as u32)), "{}: {c:?} has no glyph: {help}", language.tag());
            }
        }
    }

    /// Reads the format 4 (basic plane) table of the font's character map.
    fn covered_characters(font: &[u8]) -> BTreeSet<u32> {
        let u16_at = |at: usize| u32::from(u16::from_be_bytes([font[at], font[at + 1]]));
        let u32_at = |at: usize| (u16_at(at) << 16 | u16_at(at + 2)) as usize;
        let tables = u16_at(4) as usize;
        let cmap = (0..tables)
            .map(|t| 12 + t * 16)
            .find(|&t| &font[t..t + 4] == b"cmap")
            .map(|t| u32_at(t + 8))
            .expect("a font has a character map");
        let table = (0..u16_at(cmap + 2) as usize)
            .map(|t| cmap + u32_at(cmap + 4 + t * 8 + 4))
            .find(|&t| u16_at(t) == 4)
            .expect("a format 4 table");
        let segments = u16_at(table + 6) as usize;
        let mut covered = BTreeSet::new();
        for s in 0..segments / 2 {
            let end = u16_at(table + 14 + s * 2);
            let start = u16_at(table + 16 + segments + s * 2);
            covered.extend(start..=end);
        }
        covered
    }

    #[test]
    fn arguments_and_plurals_are_filled_in() {
        let english = Locale::new(Language::English);
        let falls = |n: u32| english.text(&Tr::new("journal-falls").count("count", n));
        assert!(falls(1).contains("once"), "{}", falls(1));
        assert!(falls(3).contains("3 times"), "{}", falls(3));
        let chinese = Locale::new(Language::TraditionalChinese);
        let cost = Tr::new("bond").amount("cost", 12_300.0);
        assert!(chinese.text(&cost).contains("1.23萬"));
    }

    #[test]
    fn numbers_are_short_in_each_language() {
        let en = |v| short_number(v, Language::English);
        assert_eq!(en(0.0), "0");
        assert_eq!(en(999.4), "999");
        assert_eq!(en(999.6), "1.00K");
        assert_eq!(en(12_345.0), "12.3K");
        assert_eq!(en(5e14), "500T");
        assert_eq!(en(5e16), "5.00e16");
        let zh = |v| short_number(v, Language::TraditionalChinese);
        assert_eq!(zh(9_999.0), "9999");
        assert_eq!(zh(12_345.0), "1.23萬");
        assert_eq!(zh(2.5e8), "2.50億");
        assert_eq!(short_number(12_345.0, Language::Japanese), "1.23万");
        assert_eq!(short_number(2.5e9, Language::German), "2.50Mrd");
        for language in Language::ALL {
            let top =
                if language.letters() == Letters::Traditional && language != Language::TraditionalChinese {
                    9.9996e14
                } else {
                    9.9996e19
                };
            assert_eq!(short_number(top, language), format!("{top:.2e}"), "{}", language.tag());
        }
        assert_eq!(short_number(2.5e9, Language::French), "2.50Md");
        assert_eq!(short_number(2.5e9, Language::Portuguese), "2.50bi");
        assert_eq!(short_number(2.5e8, Language::SimplifiedChinese), "2.50亿");
    }

    #[test]
    fn languages_have_a_tag_and_a_name() {
        for language in Language::ALL {
            assert_eq!(Language::of_tag(language.tag()), Some(language));
        }
        assert_eq!(Language::of_tag("tlh"), None);
        assert_eq!(
            Language::ALL.map(Language::name),
            [
                "English",
                "Deutsch",
                "Español",
                "Français",
                "Português (Brasil)",
                "日本語",
                "简体中文",
                "繁體中文"
            ]
        );
    }

    #[test]
    fn system_locales_map_to_a_language() {
        assert_eq!(Language::for_locale("zh-Hant-TW"), Language::TraditionalChinese);
        for locale in ["zh-TW", "zh-Hant-HK", "zh-HK", "zh_TW.UTF-8", "zh-Hant-CN"] {
            assert_eq!(Language::for_locale(locale), Language::TraditionalChinese, "{locale}");
        }
        for locale in ["zh-CN", "zh-Hans", "zh-Hans-HK", "zh-SG", "zh_CN.UTF-8", "zh"] {
            assert_eq!(Language::for_locale(locale), Language::SimplifiedChinese, "{locale}");
        }
        assert_eq!(Language::for_locale("en-GB"), Language::English);
        assert_eq!(Language::for_locale("es-419"), Language::Spanish);
        assert_eq!(Language::for_locale("es_MX.UTF-8"), Language::Spanish);
        assert_eq!(Language::for_locale("ja-JP"), Language::Japanese);
        for (locale, language) in [
            ("de-AT", Language::German),
            ("de_DE.UTF-8", Language::German),
            ("fr-CA", Language::French),
            ("pt-BR", Language::Portuguese),
            ("pt-PT", Language::Portuguese),
        ] {
            assert_eq!(Language::for_locale(locale), language, "{locale}");
        }
        // Estonian is not Spanish.
        assert_eq!(Language::for_locale("est"), Language::English);
        assert_eq!(Language::for_locale(""), Language::English);
    }
}            // Just below what the last unit can hold: 10^15 counted in thousands, 10^20 in myriads.
            let myriads = matches!(language, Language::Japanese | Language::SimplifiedChinese | Language::TraditionalChinese);
            let top = if myriads { 9.9996e19 } else { 9.9996e14 };
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

/// To add a language: its file in assets/locales, a variant here, a row in each match.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    #[serde(rename = "en")]
    English,
    #[serde(rename = "es")]
    Spanish,
    #[serde(rename = "de")]
    German,
    #[serde(rename = "fr")]
    French,
    #[serde(rename = "pt-BR")]
    Portuguese,
    #[serde(rename = "ja")]
    Japanese,
    #[serde(rename = "zh-CN")]
    SimplifiedChinese,
    #[serde(rename = "zh-TW")]
    TraditionalChinese,
}

/// A font. The same character is drawn in one way in Taiwan, in another in China and in a
/// third in Japan, so each has its own; assets/fonts/subset.py makes them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Letters {
    /// Traditional Chinese, and all that is written in Latin letters.
    Traditional,
    Japanese,
    Simplified,
}

impl Letters {
    pub const ALL: [Self; 3] = [Self::Traditional, Self::Japanese, Self::Simplified];

    pub fn font(self) -> &'static [u8] {
        match self {
            Self::Traditional => include_bytes!("../assets/fonts/traditional.ttf"),
            Self::Japanese => include_bytes!("../assets/fonts/japanese.ttf"),
            Self::Simplified => include_bytes!("../assets/fonts/simplified.ttf"),
        }
    }
}

impl Language {
    pub const ALL: [Self; 8] = [
        Self::English,
        Self::German,
        Self::Spanish,
        Self::French,
        Self::Portuguese,
        Self::Japanese,
        Self::SimplifiedChinese,
        Self::TraditionalChinese,
    ];

    pub fn tag(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Spanish => "es",
            Self::German => "de",
            Self::French => "fr",
            Self::Portuguese => "pt-BR",
            Self::Japanese => "ja",
            Self::SimplifiedChinese => "zh-CN",
            Self::TraditionalChinese => "zh-TW",
        }
    }

    fn source(self) -> &'static str {
        match self {
            Self::English => include_str!("../assets/locales/en.ftl"),
            Self::Spanish => include_str!("../assets/locales/es.ftl"),
            Self::German => include_str!("../assets/locales/de.ftl"),
            Self::French => include_str!("../assets/locales/fr.ftl"),
            Self::Portuguese => include_str!("../assets/locales/pt-BR.ftl"),
            Self::Japanese => include_str!("../assets/locales/ja.ftl"),
            Self::SimplifiedChinese => include_str!("../assets/locales/zh-CN.ftl"),
            Self::TraditionalChinese => include_str!("../assets/locales/zh-TW.ftl"),
        }
    }

    /// Picks the language for a system locale such as "zh-Hant-HK" or "en-GB".
    pub fn for_locale(locale: &str) -> Self {
        // Some systems write it as "es_MX.UTF-8".
        let locale = locale.to_ascii_lowercase();
        let mut parts = locale.split(['-', '_', '.']);
        match parts.next().unwrap_or_default() {
            "es" => Self::Spanish,
            "de" => Self::German,
            "fr" => Self::French,
            // Portugal writes much as Brazil does, and has no translation of its own.
            "pt" => Self::Portuguese,
            "ja" => Self::Japanese,
            // The script decides where it is named, and otherwise the region.
            "zh" => match parts.find(|part| ["hans", "hant", "tw", "hk", "mo"].contains(part)) {
                None | Some("hans") => Self::SimplifiedChinese,
                Some(_) => Self::TraditionalChinese,
            },
            _ => Self::English,
        }
    }

    /// An AI translated its texts, which the list of languages says.
    pub fn by_ai(self) -> bool {
        !matches!(self, Self::English | Self::TraditionalChinese)
    }

    pub fn letters(self) -> Letters {
        match self {
            Self::Japanese => Letters::Japanese,
            Self::SimplifiedChinese => Letters::Simplified,
            Self::English
            | Self::Spanish
            | Self::German
            | Self::French
            | Self::Portuguese
            | Self::TraditionalChinese => Letters::Traditional,
        }
    }

    pub fn of_system() -> Self {
        Self::for_locale(&sys_locale::get_locale().unwrap_or_default())
    }

    /// None for a language that this version does not know.
    pub fn of_tag(tag: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|language| language.tag() == tag)
    }

    /// What it calls itself, for those who cannot read the language the game is in.
    pub fn name(self) -> &'static str {
        self.source()
            .lines()
            .find_map(|line| line.strip_prefix("language-name = "))
            .expect("a language names itself")
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Arg {
    /// A whole number the message may choose a plural form by.
    Count(u64),
    /// A quantity shown short, such as 12.3K or 1.23萬.
    Amount(f64),
    /// With one decimal below ten, where a whole number would hide a difference.
    Percent(f64),
    /// Another message.
    Message(Cow<'static, str>),
    /// Another message with arguments of its own.
    Whole(Box<Tr>),
    /// The same in every language, such as a version.
    Text(&'static str),
}

/// A message id with its arguments.
#[derive(Component, Clone, Debug, PartialEq)]
#[require(Text)]
pub struct Tr {
    pub id: Cow<'static, str>,
    pub args: Vec<(&'static str, Arg)>,
}

impl Tr {
    pub fn new(id: impl Into<Cow<'static, str>>) -> Self {
        Self { id: id.into(), args: Vec::new() }
    }

    pub fn count(mut self, name: &'static str, value: impl Into<u64>) -> Self {
        self.args.push((name, Arg::Count(value.into())));
        self
    }

    pub fn amount(mut self, name: &'static str, value: f64) -> Self {
        self.args.push((name, Arg::Amount(value)));
        self
    }

    pub fn percent(mut self, name: &'static str, value: f64) -> Self {
        self.args.push((name, Arg::Percent(value)));
        self
    }

    pub fn text(mut self, name: &'static str, value: &'static str) -> Self {
        self.args.push((name, Arg::Text(value)));
        self
    }

    pub fn whole(mut self, name: &'static str, message: Self) -> Self {
        self.args.push((name, Arg::Whole(Box::new(message))));
        self
    }

    pub fn message(mut self, name: &'static str, id: impl Into<Cow<'static, str>>) -> Self {
        self.args.push((name, Arg::Message(id.into())));
        self
    }
}

#[derive(Resource)]
pub struct Locale {
    language: Language,
    bundle: FluentBundle<FluentResource>,
}

impl Locale {
    pub fn new(language: Language) -> Self {
        let resource = FluentResource::try_new(language.source().to_owned())
            .unwrap_or_else(|(_, errors)| panic!("{}: {errors:?}", language.tag()));
        let id = language.tag().parse().expect("language tags are valid");
        let mut bundle = FluentBundle::new_concurrent(vec![id]);
        // The isolation marks Fluent adds around arguments have no glyph in the font.
        bundle.set_use_isolating(false);
        bundle.add_resource(resource).expect("message ids are unique");
        Self { language, bundle }
    }

    pub fn language(&self) -> Language {
        self.language
    }

    pub fn text(&self, tr: &Tr) -> String {
        let mut args = FluentArgs::new();
        for (name, arg) in &tr.args {
            let value = match arg {
                Arg::Count(n) => FluentValue::from(*n as f64),
                Arg::Amount(n) => FluentValue::from(short_number(*n, self.language)),
                // What would round up to 10.0 is one of the larger ones.
                Arg::Percent(n) if *n < 9.95 => FluentValue::from(format!("{n:.1}")),
                Arg::Percent(n) => FluentValue::from(format!("{n:.0}")),
                Arg::Text(text) => FluentValue::from(*text),
                Arg::Whole(tr) => FluentValue::from(self.text(tr)),
                Arg::Message(id) => FluentValue::from(self.text(&Tr::new(id.clone()))),
            };
            args.set(*name, value);
        }
        let Some(pattern) = self.bundle.get_message(&tr.id).and_then(|m| m.value()) else {
            warn!("{}: no message {}", self.language.tag(), tr.id);
            return tr.id.to_string();
        };
        let mut errors = Vec::new();
        let text = self.bundle.format_pattern(pattern, Some(&args), &mut errors).into_owned();
        for error in errors {
            warn!("{}: {}: {error}", self.language.tag(), tr.id);
        }
        text
    }
}

/// Three significant digits with the unit the language counts in: thousands in the
/// languages in Latin letters, myriads (萬, 億, 兆) in Chinese and Japanese.
pub fn short_number(value: f64, language: Language) -> String {
    let (step, units): (f64, &[&str]) = match language {
        Language::English => (1e3, &["", "K", "M", "B", "T"]),
        // A thousand millions have no short name of their own, and "billón" is 10^12.
        Language::Spanish => (1e3, &["", "k", "M", "kM", "B"]),
        // Tausend, Million, Milliarde, Billion.
        Language::German => (1e3, &["", "k", "Mio", "Mrd", "Bio"]),
        // mille, million, milliard, billion.
        Language::French => (1e3, &["", "k", "M", "Md", "Bn"]),
        // mil, milhão, bilhão, trilhão.
        Language::Portuguese => (1e3, &["", "mil", "mi", "bi", "tri"]),
        Language::Japanese => (1e4, &["", "万", "億", "兆", "京"]),
        Language::SimplifiedChinese => (1e4, &["", "万", "亿", "兆", "京"]),
        Language::TraditionalChinese => (1e4, &["", "萬", "億", "兆", "京"]),
    };
    let mut scaled = value;
    let mut unit = 0;
    // The threshold is what would round up to a whole step.
    while scaled >= step - 0.5 && unit + 1 < units.len() {
        scaled /= step;
        unit += 1;
    }
    // Beyond the last unit, or what would round up to it.
    if scaled >= step - 0.5 {
        return format!("{value:.2e}");
    }
    let decimals = match scaled {
        _ if unit == 0 => 0,
        s if s < 9.995 => 2,
        s if s < 99.95 => 1,
        _ => 0,
    };
    format!("{scaled:.decimals$}{}", units[unit])
}

pub fn translate(locale: Res<Locale>, mut texts: Query<(Ref<Tr>, &mut Text)>) {
    for (tr, mut text) in &mut texts {
        if locale.is_changed() || tr.is_changed() {
            let new = locale.text(&tr);
            if text.0 != new {
                text.0 = new;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim;
    use std::collections::{BTreeMap, BTreeSet};

    /// Message id to the variables it uses.
    fn messages(language: Language) -> BTreeMap<String, BTreeSet<String>> {
        let mut found: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        let mut id = String::new();
        for line in language.source().lines().filter(|l| !l.starts_with('#')) {
            if let Some((name, _)) = line.split_once('=')
                && !line.starts_with(' ')
            {
                id = name.trim().to_owned();
                found.insert(id.clone(), BTreeSet::new());
            }
            for part in line.split('$').skip(1) {
                let end = part.find(|c: char| !c.is_alphanumeric()).unwrap_or(part.len());
                found.get_mut(&id).unwrap().insert(part[..end].to_owned());
            }
        }
        found
    }

    #[test]
    fn every_language_has_the_same_messages_and_variables() {
        let english = messages(Language::English);
        assert!(english.len() > 40);
        for language in Language::ALL {
            assert_eq!(messages(language), english, "{}", language.tag());
        }
    }

    #[test]
    fn every_message_the_code_asks_for_exists() {
        let known = messages(Language::English);
        // Every file but this one, so that a new one cannot be forgotten.
        let mut folders = vec![std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/src"))];
        let mut sources = Vec::new();
        while let Some(folder) = folders.pop() {
            for path in std::fs::read_dir(folder).unwrap().map(|entry| entry.unwrap().path()) {
                if path.is_dir() {
                    folders.push(path);
                } else if !path.ends_with("i18n.rs") {
                    sources.push(std::fs::read_to_string(path).unwrap());
                }
            }
        }
        let mut seen = 0;
        for source in &sources {
            for call in ["Tr::new(\"", "Page::new(\"", "Self::new(\"", ".message(\""] {
                for part in source.split(call).skip(1) {
                    // A message's first text is the argument it is for, the next one its id.
                    let nth = if call == ".message(\"" { 2 } else { 0 };
                    let literal = part.split('"').nth(nth).unwrap();
                    if literal.contains('{') {
                        continue; // a family of ids, checked below
                    }
                    assert!(known.contains_key(literal), "{literal}");
                    seen += 1;
                }
            }
        }
        assert!(seen > 60, "the scan found only {seen} ids");
        for i in 0..sim::HEROES {
            assert!(known.contains_key(&format!("hero-{i}")));
        }
        for i in 0..crate::hud::ENDING_PAGES {
            assert!(known.contains_key(&format!("ending-{i}-title")));
            assert!(known.contains_key(&format!("ending-{i}-text")));
        }
        for i in 0..sim::KEEPSAKE_KINDS {
            assert!(known.contains_key(&format!("keepsake-{i}")));
        }
        for i in 0..sim::KEEPSAKE_KINDS {
            assert!(known.contains_key(&format!("find-{i}")));
        }
        for i in 0..sim::RARITIES {
            assert!(known.contains_key(&format!("rarity-{i}")));
        }
        for i in 0..sim::MEETINGS {
            for part in ["", "-text", "-0", "-1"] {
                assert!(known.contains_key(&format!("meeting-{i}{part}")));
            }
        }
        for i in 0..sim::BURDENS {
            assert!(known.contains_key(&format!("burden-{i}")));
            assert!(known.contains_key(&format!("burden-{i}-does")));
        }
        for i in 0..sim::STRATA {
            assert!(known.contains_key(&format!("stratum-{i}")));
        }
        for i in 0..sim::MEMORIES {
            assert!(known.contains_key(&format!("memory-{i}-title")));
            assert!(known.contains_key(&format!("memory-{i}-text")));
        }
    }

    #[test]
    fn the_font_can_draw_every_character() {
        for language in Language::ALL {
            let covered = covered_characters(language.letters().font());
            // Every unit, and all that a number can be made of.
            let numbers: String = (0..25).map(|n| short_number(1.5 * 10f64.powi(n), language)).collect();
            let all = language.source().chars().chain(numbers.chars()).chain("0123456789.e%+-".chars());
            for c in all.filter(|&c| c != '\n') {
                let help = "run assets/fonts/subset.py";
                assert!(covered.contains(&(c as u32)), "{}: {c:?} has no glyph: {help}", language.tag());
            }
        }
    }

    /// Reads the format 4 (basic plane) table of the font's character map.
    fn covered_characters(font: &[u8]) -> BTreeSet<u32> {
        let u16_at = |at: usize| u32::from(u16::from_be_bytes([font[at], font[at + 1]]));
        let u32_at = |at: usize| (u16_at(at) << 16 | u16_at(at + 2)) as usize;
        let tables = u16_at(4) as usize;
        let cmap = (0..tables)
            .map(|t| 12 + t * 16)
            .find(|&t| &font[t..t + 4] == b"cmap")
            .map(|t| u32_at(t + 8))
            .expect("a font has a character map");
        let table = (0..u16_at(cmap + 2) as usize)
            .map(|t| cmap + u32_at(cmap + 4 + t * 8 + 4))
            .find(|&t| u16_at(t) == 4)
            .expect("a format 4 table");
        let segments = u16_at(table + 6) as usize;
        let mut covered = BTreeSet::new();
        for s in 0..segments / 2 {
            let end = u16_at(table + 14 + s * 2);
            let start = u16_at(table + 16 + segments + s * 2);
            covered.extend(start..=end);
        }
        covered
    }

    #[test]
    fn arguments_and_plurals_are_filled_in() {
        let english = Locale::new(Language::English);
        let falls = |n: u32| english.text(&Tr::new("journal-falls").count("count", n));
        assert!(falls(1).contains("once"), "{}", falls(1));
        assert!(falls(3).contains("3 times"), "{}", falls(3));
        let chinese = Locale::new(Language::TraditionalChinese);
        let cost = Tr::new("bond").amount("cost", 12_300.0);
        assert!(chinese.text(&cost).contains("1.23萬"));
    }

    #[test]
    fn numbers_are_short_in_each_language() {
        let en = |v| short_number(v, Language::English);
        assert_eq!(en(0.0), "0");
        assert_eq!(en(999.4), "999");
        assert_eq!(en(999.6), "1.00K");
        assert_eq!(en(12_345.0), "12.3K");
        assert_eq!(en(5e14), "500T");
        assert_eq!(en(5e16), "5.00e16");
        let zh = |v| short_number(v, Language::TraditionalChinese);
        assert_eq!(zh(9_999.0), "9999");
        assert_eq!(zh(12_345.0), "1.23萬");
        assert_eq!(zh(2.5e8), "2.50億");
        assert_eq!(short_number(12_345.0, Language::Japanese), "1.23万");
        assert_eq!(short_number(2.5e9, Language::German), "2.50Mrd");
        for language in Language::ALL {
            let top =
                if language.letters() == Letters::Traditional && language != Language::TraditionalChinese {
                    9.9996e14
                } else {
                    9.9996e19
                };
            assert_eq!(short_number(top, language), format!("{top:.2e}"), "{}", language.tag());
        }
        assert_eq!(short_number(2.5e9, Language::French), "2.50Md");
        assert_eq!(short_number(2.5e9, Language::Portuguese), "2.50bi");
        assert_eq!(short_number(2.5e8, Language::SimplifiedChinese), "2.50亿");
    }

    #[test]
    fn languages_have_a_tag_and_a_name() {
        for language in Language::ALL {
            assert_eq!(Language::of_tag(language.tag()), Some(language));
        }
        assert_eq!(Language::of_tag("tlh"), None);
        assert_eq!(
            Language::ALL.map(Language::name),
            [
                "English",
                "Deutsch",
                "Español",
                "Français",
                "Português (Brasil)",
                "日本語",
                "简体中文",
                "繁體中文"
            ]
        );
    }

    #[test]
    fn system_locales_map_to_a_language() {
        assert_eq!(Language::for_locale("zh-Hant-TW"), Language::TraditionalChinese);
        for locale in ["zh-TW", "zh-Hant-HK", "zh-HK", "zh_TW.UTF-8", "zh-Hant-CN"] {
            assert_eq!(Language::for_locale(locale), Language::TraditionalChinese, "{locale}");
        }
        for locale in ["zh-CN", "zh-Hans", "zh-Hans-HK", "zh-SG", "zh_CN.UTF-8", "zh"] {
            assert_eq!(Language::for_locale(locale), Language::SimplifiedChinese, "{locale}");
        }
        assert_eq!(Language::for_locale("en-GB"), Language::English);
        assert_eq!(Language::for_locale("es-419"), Language::Spanish);
        assert_eq!(Language::for_locale("es_MX.UTF-8"), Language::Spanish);
        assert_eq!(Language::for_locale("ja-JP"), Language::Japanese);
        for (locale, language) in [
            ("de-AT", Language::German),
            ("de_DE.UTF-8", Language::German),
            ("fr-CA", Language::French),
            ("pt-BR", Language::Portuguese),
            ("pt-PT", Language::Portuguese),
        ] {
            assert_eq!(Language::for_locale(locale), language, "{locale}");
        }
        // Estonian is not Spanish.
        assert_eq!(Language::for_locale("est"), Language::English);
        assert_eq!(Language::for_locale(""), Language::English);
    }
}
