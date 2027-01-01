//! The dialect of the dialogue: which second-person forms it may use, and the ones it uses besides.

use std::collections::BTreeSet;

use unicode_segmentation::UnicodeSegmentation;

use crate::base::letters::bare;
use crate::language::style::sentences::clip;
use crate::text::document::Document;

/// The language the characters of a work speak in: which second-person forms its dialogue may use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dialect {
    /// Neither voseo nor vosotros forms.
    Neutral,
    /// Vosotros forms are the work's own; voseo is not.
    Peninsular,
    /// Voseo is the work's own; vosotros forms are not.
    Rioplatense,
}

impl Dialect {
    /// The word the author writes in the file.
    #[must_use]
    pub fn id(self) -> &'static str {
        match self {
            Self::Neutral => "neutro",
            Self::Peninsular => "peninsular",
            Self::Rioplatense => "rioplatense",
        }
    }

    /// Reads the author's word for a dialect, with any capitals or accents.
    #[must_use]
    pub fn parse(word: &str) -> Option<Self> {
        match bare(word.trim()).as_str() {
            "neutro" | "neutral" => Some(Self::Neutral),
            "peninsular" => Some(Self::Peninsular),
            "rioplatense" => Some(Self::Rioplatense),
            _ => None,
        }
    }

    fn allows(self, kind: DialectKind) -> bool {
        match (self, kind) {
            (Self::Neutral, _) => false,
            (Self::Peninsular, DialectKind::Vosotros | DialectKind::Both) => true,
            (Self::Rioplatense, DialectKind::Voseo | DialectKind::Both) => true,
            _ => false,
        }
    }
}

/// Which second-person family a dialogue form belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DialectKind {
    /// Voseo: vos, tenés, decime.
    Voseo,
    /// Vosotros: vosotros, tenéis, os.
    Vosotros,
    /// A form both families share, such as «vivís».
    Both,
}

/// A dialogue form the work's dialect does not use.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DialectSlip {
    /// The block it is in.
    pub block: usize,
    /// The paragraph, counting those that hold sentences, from 1.
    pub paragraph: usize,
    /// The dialogue line.
    pub quote: String,
    /// The form as written.
    pub form: String,
    /// Its family.
    pub kind: DialectKind,
    /// What the neutral form would be, when one is known.
    pub suggestion: Option<String>,
}

const VOSEO: &[(&str, &str)] = &[
    ("vos", "tú"),
    ("sos", "eres"),
    ("andá", "ve"),
    ("vení", "ven"),
    ("mirá", "mira"),
    ("decime", "dime"),
    ("mandame", "mándame"),
    ("fijate", "fíjate"),
    ("poné", "pon"),
    ("salí", "sal"),
    ("sentate", "siéntate"),
    ("acordate", "acuérdate"),
    ("contame", "cuéntame"),
    ("avisame", "avísame"),
    ("dejame", "déjame"),
    ("llamame", "llámame"),
    ("esperá", "espera"),
    ("tomá", "toma"),
    ("dejá", "deja"),
    ("hacé", "haz"),
    ("pasá", "pasa"),
    ("escuchá", "escucha"),
    ("ayudame", "ayúdame"),
    ("quedate", "quédate"),
    ("callate", "cállate"),
    ("tenés", "tienes"),
    ("querés", "quieres"),
    ("podés", "puedes"),
    ("sabés", "sabes"),
    ("hacés", "haces"),
    ("decís", "dices"),
    ("pensás", "piensas"),
    ("venís", "vienes"),
    ("volvés", "vuelves"),
    ("contás", "cuentas"),
    ("encontrás", "encuentras"),
    ("empezás", "empiezas"),
    ("entendés", "entiendes"),
    ("perdés", "pierdes"),
    ("dormís", "duermes"),
    ("seguís", "sigues"),
    ("pedís", "pides"),
    ("sentís", "sientes"),
    // The ones whose stem reads as an infinitive, which the ending rule takes for a future.
    ("mirás", "miras"),
    ("esperás", "esperas"),
    ("tirás", "tiras"),
    ("parás", "paras"),
    ("respirás", "respiras"),
    ("preparás", "preparas"),
    ("separás", "separas"),
    ("disparás", "disparas"),
    ("comparás", "comparas"),
    ("declarás", "declaras"),
    ("aclarás", "aclaras"),
    ("reparás", "reparas"),
    ("encarás", "encaras"),
    ("enterás", "enteras"),
    ("desesperás", "desesperas"),
    ("considerás", "consideras"),
    ("exagerás", "exageras"),
    ("superás", "superas"),
    ("recuperás", "recuperas"),
    ("liberás", "liberas"),
    ("tolerás", "toleras"),
    ("admirás", "admiras"),
    ("retirás", "retiras"),
    ("estirás", "estiras"),
    ("suspirás", "suspiras"),
    ("girás", "giras"),
];

/// Words that end like a voseo or vosotros verb and are not one.
const NOT_VOSEO: &[&str] = &[
    "estás",
    "además",
    "demás",
    "atrás",
    "detrás",
    "jamás",
    "quizás",
    "compás",
    "papás",
    "mamás",
    "sofás",
    "nicolás",
    "después",
    "interés",
    "través",
    "revés",
    "estrés",
    "cortés",
    "francés",
    "inglés",
    "japonés",
    "portugués",
    "irlandés",
    "holandés",
    "finlandés",
    "escocés",
    "danés",
    "arnés",
    "cafés",
    "bebés",
    "purés",
    "comités",
    "clichés",
    "veintitrés",
    "país",
    "parís",
    "maíz",
    "raíz",
    "anís",
    "estés",
    "inés",
    "andrés",
    "moisés",
    "cantabría",
    "adrés",
    "ciprés",
    "mercés",
    "marqués",
    "burgués",
    "montés",
    "pedrés",
    "gascón",
    "dieciséis",
    "veintiséis",
];

/// How the stem of a future ends: an infinitive, or what an irregular verb takes in its place.
const FUTURE_STEMS: &[&str] = &[
    "ar", "er", "ir", "ír", "vendr", "tendr", "pondr", "saldr", "valdr", "podr", "sabr", "habr",
    "cabr", "querr",
];

const VOSOTROS: &[(&str, Option<&str>)] = &[
    ("vosotros", Some("ustedes")),
    ("vosotras", Some("ustedes")),
    ("vuestro", Some("su")),
    ("vuestra", Some("su")),
    ("vuestros", Some("sus")),
    ("vuestras", Some("sus")),
    ("os", None),
    ("sois", Some("son")),
    ("vais", Some("van")),
    ("veis", Some("ven")),
];

/// A form the tables know, with the word the work's dialect would use when there is one.
fn known_form(word: &str) -> Option<(DialectKind, Option<String>)> {
    if let Some((_, suggestion)) = VOSEO.iter().find(|(form, _)| *form == word) {
        let kind = if word.ends_with("ís") {
            DialectKind::Both
        } else {
            DialectKind::Voseo
        };
        return Some((kind, Some((*suggestion).to_owned())));
    }
    VOSOTROS
        .iter()
        .find(|(form, _)| *form == word)
        .map(|(_, suggestion)| (DialectKind::Vosotros, suggestion.map(str::to_owned)))
}

/// The family of a verb form by how it ends: the accented endings are the voseo's and the vosotros'.
/// No correction comes of it: cutting the accent would write another tense, or no word at all.
fn family_by_ending(word: &str) -> Option<DialectKind> {
    if word.chars().count() < 4 || NOT_VOSEO.contains(&word) || is_future(word) {
        return None;
    }
    let long = word.chars().count() >= 5;
    [
        ("ás", DialectKind::Voseo, true),
        ("és", DialectKind::Voseo, true),
        ("ís", DialectKind::Both, true),
        ("áis", DialectKind::Vosotros, long),
        ("éis", DialectKind::Vosotros, long),
    ]
    .into_iter()
    .find(|(ending, _, allowed)| *allowed && word.ends_with(ending))
    .map(|(_, kind, _)| kind)
}

/// «hablarás», «vendrás»: the future of «tú», which every dialect uses. The one of «vosotros» is not.
fn is_future(word: &str) -> bool {
    word.strip_suffix("ás")
        .is_some_and(|stem| FUTURE_STEMS.iter().any(|end| stem.ends_with(end)))
}

/// Whether a word that follows `before` is the first of its sentence.
fn opens_sentence(before: &str) -> bool {
    let before = before.trim_end_matches(|c: char| c.is_whitespace() || "¿¡«“‘\"'(".contains(c));
    before.is_empty() || before.ends_with(['.', '!', '?', '…'])
}

/// Which family a spoken word belongs to, given what was said before it. A capital inside a sentence
/// is a name, unless the tables know the word.
fn classify_word(word: &str, before: &str) -> Option<(DialectKind, Option<String>)> {
    let lower = word.to_lowercase();
    known_form(&lower).or_else(|| {
        let name = word.starts_with(char::is_uppercase) && !opens_sentence(before);
        let kind = family_by_ending(&lower).filter(|_| !name)?;
        Some((kind, None))
    })
}

/// The stretches of a line that are spoken: the line opens with an em dash, and each further dash
/// switches between what a character says and what the narrator says.
fn spoken(line: &str) -> Vec<&str> {
    let line = line.trim_start();
    if !line.starts_with('—') {
        return Vec::new();
    }
    line.split('—').skip(1).step_by(2).collect()
}

/// Every form in the dialogue of the part that the dialect does not use, in the order of the text.
#[must_use]
pub fn dialect_slips(document: &Document, dialect: Dialect) -> Vec<DialectSlip> {
    let mut out = Vec::new();
    let mut paragraph = 0;
    for (block, prose) in document.prose() {
        if prose.unicode_words().next().is_none() {
            continue;
        }
        paragraph += 1;
        for line in prose.lines() {
            let mut seen = BTreeSet::new();
            for speech in spoken(line) {
                for (at, word) in speech.unicode_word_indices() {
                    let Some((kind, suggestion)) = classify_word(word, &speech[..at]) else {
                        continue;
                    };
                    if dialect.allows(kind) || !seen.insert(word.to_lowercase()) {
                        continue;
                    }
                    out.push(DialectSlip {
                        block,
                        paragraph,
                        quote: clip(line.trim()),
                        form: word.to_owned(),
                        kind,
                        suggestion,
                    });
                }
            }
        }
    }
    out
}
