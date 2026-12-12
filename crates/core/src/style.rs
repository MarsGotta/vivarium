//! The author's style caps and the work's dialogue dialect, checked without a model.
//!
//! The caps live in a Markdown file the author can edit (one section for everything they write and
//! one per work); this module parses and rewrites it, and measures a part against it. Every finding
//! carries a quote and a place, and nothing here blocks anything: the author decides.

use std::collections::{BTreeMap, BTreeSet};

use unicode_segmentation::UnicodeSegmentation;

use crate::{
    BlockKind, Document, MentionNames,
    blocks::fixed_is_prose,
    craft::{fold_plain, phrase_words},
    inline::publishing_runs,
};

/// The heading of the section that holds the caps every work shares.
pub const EVERYWHERE: &str = "Todas mis obras";

/// How much of a sentence a finding quotes, in characters.
const QUOTE_CHARS: usize = 200;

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
        match fold_plain(word.trim()).as_str() {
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

/// A trait the author wants to see who it is given to, and the words that show it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraitSpec {
    /// How the author names it.
    pub name: String,
    /// The words and phrases that attribute it.
    pub terms: Vec<String>,
}

/// The caps of one scope. Anything the author did not write is `None` or empty.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Caps {
    /// The most words a sentence has on average in one part.
    pub sentence_mean: Option<usize>,
    /// The most uses of «como» in one part.
    pub comparisons: Option<usize>,
    /// The most «y» in one sentence.
    pub chained: Option<usize>,
    /// Words and phrases that should not appear at all.
    pub forbidden: Vec<String>,
    /// Words and phrases with the most uses each in one part.
    pub limits: Vec<(String, usize)>,
    /// Traits to follow across the characters.
    pub traits: Vec<TraitSpec>,
    /// The dialect of the dialogue.
    pub dialect: Option<Dialect>,
}

impl Caps {
    /// The caps that apply when `over` is the work's own and `self` is the author's.
    #[must_use]
    pub fn with(&self, over: &Caps) -> Caps {
        let mut merged = self.clone();
        merged.sentence_mean = over.sentence_mean.or(merged.sentence_mean);
        merged.comparisons = over.comparisons.or(merged.comparisons);
        merged.chained = over.chained.or(merged.chained);
        merged.dialect = over.dialect.or(merged.dialect);
        for word in &over.forbidden {
            if !merged.forbidden.contains(word) {
                merged.forbidden.push(word.clone());
            }
        }
        for (word, most) in &over.limits {
            merged.limits.retain(|(known, _)| known != word);
            merged.limits.push((word.clone(), *most));
        }
        for item in &over.traits {
            merged.traits.retain(|known| known.name != item.name);
            merged.traits.push(item.clone());
        }
        merged
    }

    /// Whether nothing is capped, forbidden or followed.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        *self == Caps::default()
    }
}

/// Reads the lines of one scope, `- Frase media: 18` and the like. A line this cannot read is an
/// error naming it, so what the author typed is never silently dropped.
///
/// # Errors
/// The first line that is not a known cap or has a value it cannot read.
pub fn parse_caps(body: &str) -> Result<Caps, String> {
    let mut caps = Caps::default();
    for raw in body.lines() {
        let line = raw.trim().trim_start_matches(['-', '*']).trim();
        if line.is_empty() || line.starts_with("<!--") {
            continue;
        }
        apply_line(&mut caps, line).ok_or_else(|| format!("No entiendo la línea «{line}»."))?;
    }
    Ok(caps)
}

/// Reads one `key: value` line into the caps; `None` when it is not a cap or its value is not readable.
fn apply_line(caps: &mut Caps, line: &str) -> Option<()> {
    let (key, value) = line.split_once(':')?;
    let value = value.trim();
    let key = fold_plain(key.trim());
    match key.as_str() {
        "frase media" | "comparaciones" | "y encadenadas" => {
            return apply_number(caps, &key, value);
        }
        "prohibido" => caps.forbidden.extend(list(value)),
        "limite" => caps.limits.push(limit_of(value)?),
        "rasgo" => caps.traits.push(trait_of(value)?),
        "dialecto" => caps.dialect = Some(Dialect::parse(value)?),
        _ => return None,
    }
    Some(())
}

fn apply_number(caps: &mut Caps, key: &str, value: &str) -> Option<()> {
    let number = Some(value.parse().ok()?);
    match key {
        "frase media" => caps.sentence_mean = number,
        "comparaciones" => caps.comparisons = number,
        _ => caps.chained = number,
    }
    Some(())
}

fn limit_of(value: &str) -> Option<(String, usize)> {
    let (word, most) = value.rsplit_once('=')?;
    let word = word.trim();
    (!word.is_empty()).then_some(())?;
    Some((word.to_owned(), most.trim().parse().ok()?))
}

fn trait_of(value: &str) -> Option<TraitSpec> {
    let (name, terms) = value.split_once('=')?;
    let terms = list(terms);
    (!name.trim().is_empty() && !terms.is_empty()).then_some(())?;
    Some(TraitSpec {
        name: name.trim().to_owned(),
        terms,
    })
}

fn list(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(str::to_owned)
        .collect()
}

/// The file the caps start in: front matter, a title and the section for every work.
#[must_use]
pub fn new_caps_file() -> String {
    format!(
        "---\ntype: Style\n---\n\n# Topes\n\nLo que no quieres pasar al escribir. Una sección para todas tus obras y una por obra; la de la obra manda sobre la general.\n\n## {EVERYWHERE}\n"
    )
}

/// One `## ` section of the file: its title and the byte range of its body.
pub(crate) fn sections(file: &str) -> Vec<(String, std::ops::Range<usize>)> {
    let mut found: Vec<(String, usize, usize)> = Vec::new();
    let mut at = 0;
    for line in file.split_inclusive('\n') {
        let end = at + line.len();
        if let Some(title) = line.strip_prefix("## ") {
            if let Some(last) = found.last_mut() {
                last.2 = at;
            }
            found.push((title.trim().to_owned(), end, file.len()));
        }
        at = end;
    }
    found
        .into_iter()
        .map(|(title, start, end)| (title, start..end))
        .collect()
}

/// The lines the author wrote under the section of `scope` (`None` is every work), or nothing.
#[must_use]
pub fn scope_text(file: &str, scope: Option<&[&str]>) -> String {
    let titles = titles(scope);
    sections(file)
        .into_iter()
        .find(|(title, _)| titles.iter().any(|wanted| same(wanted, title)))
        .map(|(_, range)| file[range].trim().to_owned())
        .unwrap_or_default()
}

fn titles<'a>(scope: Option<&[&'a str]>) -> Vec<&'a str> {
    scope.map_or_else(|| vec![EVERYWHERE], <[&str]>::to_vec)
}

fn same(a: &str, b: &str) -> bool {
    fold_plain(a) == fold_plain(b)
}

/// The file with the section of the scope holding `body`, every other byte as it was. The section is
/// added at the end when the file has none; `title` is what a new section is called.
#[must_use]
pub fn with_scope(file: &str, scope: Option<&[&str]>, title: &str, body: &str) -> String {
    let titles = titles(scope);
    let body = body.trim();
    let text = if body.is_empty() {
        String::new()
    } else {
        format!("{body}\n\n")
    };
    if let Some((_, range)) = sections(file)
        .into_iter()
        .find(|(name, _)| titles.iter().any(|wanted| same(wanted, name)))
    {
        let rest = &file[range.end..];
        return format!(
            "{}{text}{}",
            &file[..range.start],
            if rest.is_empty() { "" } else { rest }
        );
    }
    let mut out = file.trim_end().to_owned();
    out.push_str(&format!("\n\n## {title}\n{text}"));
    out
}

/// The caps of a scope as the file holds them, ready to merge: `None` reads the shared section.
#[must_use]
pub fn caps_in(file: &str, scope: Option<&[&str]>) -> Caps {
    parse_caps(&scope_text(file, scope)).unwrap_or_default()
}

/// What a check found that the author capped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StyleKind {
    /// The part's sentences are longer on average than the cap.
    MeanSentence,
    /// More «como» than the cap.
    Comparison,
    /// A sentence chains more «y» than the cap.
    Chained,
    /// A form the author forbade.
    Forbidden,
    /// A word used more often in the part than its limit.
    Limit,
}

/// One place where a part goes past a cap.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StyleFinding {
    /// Which cap.
    pub kind: StyleKind,
    /// The block (counting every block of the part, from 0) it is in.
    pub block: usize,
    /// The paragraph, counting those that hold sentences, from 1.
    pub paragraph: usize,
    /// The sentence it is in.
    pub quote: String,
    /// The forbidden or limited word, when it is one.
    pub term: Option<String>,
    /// How much the part has of it.
    pub count: usize,
    /// How much the cap allows.
    pub limit: usize,
}

struct Sentence {
    block: usize,
    paragraph: usize,
    text: String,
    words: Vec<String>,
    count: usize,
}

fn prose_of(document: &Document) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    for (index, block) in document.blocks().iter().enumerate() {
        if block.kind != BlockKind::Paragraph && !fixed_is_prose(document.text_of(block)) {
            continue;
        }
        let prose: String = publishing_runs(document.text_of(block))
            .into_iter()
            .map(|run| run.text)
            .collect();
        out.push((index, prose));
    }
    out
}

fn sentences(document: &Document) -> Vec<Sentence> {
    let mut out = Vec::new();
    let mut paragraph = 0;
    for (block, prose) in prose_of(document) {
        let flat = prose.replace(['\n', '\r'], " ");
        let mut any = false;
        for sentence in flat.unicode_sentences() {
            let count = sentence.unicode_words().count();
            if count == 0 {
                continue;
            }
            if !any {
                any = true;
                paragraph += 1;
            }
            out.push(Sentence {
                block,
                paragraph,
                text: clip(sentence.trim()),
                words: phrase_words(sentence),
                count,
            });
        }
    }
    out
}

fn clip(text: &str) -> String {
    if text.chars().count() <= QUOTE_CHARS {
        return text.to_owned();
    }
    let cut: String = text.chars().take(QUOTE_CHARS).collect();
    format!("{}…", cut.trim_end())
}

fn find_in(words: &[String], wanted: &[String]) -> usize {
    if wanted.is_empty() {
        return 0;
    }
    words
        .windows(wanted.len())
        .filter(|window| *window == wanted)
        .count()
}

fn finding(
    sentence: &Sentence,
    kind: StyleKind,
    term: Option<String>,
    count: usize,
    limit: usize,
) -> StyleFinding {
    StyleFinding {
        kind,
        block: sentence.block,
        paragraph: sentence.paragraph,
        quote: sentence.text.clone(),
        term,
        count,
        limit,
    }
}

/// One finding for each use of `wanted` past the `most` the part may have.
fn past_limit(
    all: &[Sentence],
    wanted: &[String],
    term: &str,
    kind: StyleKind,
    most: usize,
) -> Vec<StyleFinding> {
    let total: usize = all.iter().map(|s| find_in(&s.words, wanted)).sum();
    let mut seen = 0;
    let mut out = Vec::new();
    for sentence in all {
        for _ in 0..find_in(&sentence.words, wanted) {
            seen += 1;
            if seen > most {
                out.push(finding(sentence, kind, Some(term.to_owned()), total, most));
            }
        }
    }
    out
}

fn mean_finding(all: &[Sentence], cap: usize) -> Option<StyleFinding> {
    let mean = (all.iter().map(|s| s.count).sum::<usize>() * 10 / all.len().max(1) + 5) / 10;
    let longest = all.iter().max_by_key(|s| s.count)?;
    (mean > cap).then(|| finding(longest, StyleKind::MeanSentence, None, mean, cap))
}

fn chained_findings(all: &[Sentence], cap: usize) -> Vec<StyleFinding> {
    let wanted = vec!["y".to_owned()];
    all.iter()
        .filter_map(|sentence| {
            let chained = find_in(&sentence.words, &wanted);
            (chained > cap)
                .then(|| finding(sentence, StyleKind::Chained, Some("y".into()), chained, cap))
        })
        .collect()
}

fn forbidden_findings(all: &[Sentence], form: &str) -> Vec<StyleFinding> {
    let wanted = phrase_words(form);
    all.iter()
        .filter_map(|sentence| {
            let count = find_in(&sentence.words, &wanted);
            (count > 0).then(|| {
                finding(
                    sentence,
                    StyleKind::Forbidden,
                    Some(form.to_owned()),
                    count,
                    0,
                )
            })
        })
        .collect()
}

/// Every place the part goes past the author's caps, in the order of the text.
#[must_use]
pub fn style_findings(document: &Document, caps: &Caps) -> Vec<StyleFinding> {
    let all = sentences(document);
    let mut out = Vec::new();
    out.extend(caps.sentence_mean.and_then(|cap| mean_finding(&all, cap)));
    if let Some(cap) = caps.comparisons {
        let wanted = vec!["como".to_owned()];
        out.extend(past_limit(
            &all,
            &wanted,
            "como",
            StyleKind::Comparison,
            cap,
        ));
    }
    out.extend(
        caps.chained
            .into_iter()
            .flat_map(|cap| chained_findings(&all, cap)),
    );
    for form in &caps.forbidden {
        out.extend(forbidden_findings(&all, form));
    }
    for (word, most) in &caps.limits {
        out.extend(past_limit(
            &all,
            &phrase_words(word),
            word,
            StyleKind::Limit,
            *most,
        ));
    }
    out.sort_by_key(|finding| (finding.block, finding.paragraph));
    out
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
];

/// Words that end like a voseo verb and are not one.
const NOT_VOSEO: &[&str] = &[
    "estás",
    "además",
    "demás",
    "atrás",
    "detrás",
    "jamás",
    "quizás",
    "compás",
    "después",
    "interés",
    "través",
    "revés",
    "cortés",
    "francés",
    "inglés",
    "japonés",
    "portugués",
    "irlandés",
    "holandés",
    "país",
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

fn classify_form(word: &str) -> Option<(DialectKind, Option<String>)> {
    if let Some((_, suggestion)) = VOSEO.iter().find(|(form, _)| *form == word) {
        let kind = if word.ends_with("ís") {
            DialectKind::Both
        } else {
            DialectKind::Voseo
        };
        return Some((kind, Some((*suggestion).to_owned())));
    }
    if let Some((_, suggestion)) = VOSOTROS.iter().find(|(form, _)| *form == word) {
        return Some((DialectKind::Vosotros, suggestion.map(str::to_owned)));
    }
    if word.chars().count() < 4 || NOT_VOSEO.contains(&word) {
        return None;
    }
    classify_ending(word)
}

/// The family of a verb form by how it ends: the accented endings are the voseo's and the vosotros'.
fn classify_ending(word: &str) -> Option<(DialectKind, Option<String>)> {
    let long = word.chars().count() >= 5;
    [
        ("ás", "as", DialectKind::Voseo, true),
        ("és", "es", DialectKind::Voseo, true),
        ("ís", "es", DialectKind::Both, true),
        ("áis", "an", DialectKind::Vosotros, long),
        ("éis", "en", DialectKind::Vosotros, long),
    ]
    .into_iter()
    .find_map(|(ending, plain, kind, allowed)| {
        let stem = word.strip_suffix(ending).filter(|_| allowed)?;
        Some((kind, Some(format!("{stem}{plain}"))))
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
    for (block, prose) in prose_of(document) {
        if prose.unicode_words().next().is_none() {
            continue;
        }
        paragraph += 1;
        for line in prose.lines() {
            let mut seen = BTreeSet::new();
            for speech in spoken(line) {
                for word in speech.unicode_words() {
                    let lower = word.to_lowercase();
                    let Some((kind, suggestion)) = classify_form(&lower) else {
                        continue;
                    };
                    if dialect.allows(kind) || !seen.insert(lower.clone()) {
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

/// The prose of one part, for the tracking that compares parts.
#[derive(Debug, Clone)]
pub struct PartText {
    /// How the part is named.
    pub id: String,
    /// What it says, one entry per paragraph.
    pub paragraphs: Vec<String>,
}

impl PartText {
    /// The prose paragraphs of a part.
    #[must_use]
    pub fn of(id: &str, document: &Document) -> Self {
        Self {
            id: id.to_owned(),
            paragraphs: prose_of(document)
                .into_iter()
                .map(|(_, text)| text)
                .collect(),
        }
    }
}

/// A phrase told again and again across the parts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Motif {
    /// The phrase as the first part writes it, lowercase.
    pub phrase: String,
    /// The parts that tell it and how often each does, in the order given.
    pub parts: Vec<(String, usize)>,
}

const MOTIF_WORDS: usize = 3;

fn weak(word: &str) -> bool {
    word.chars().count() < 4
        || matches!(
            word,
            "para"
                | "pero"
                | "como"
                | "esto"
                | "esta"
                | "este"
                | "esos"
                | "esas"
                | "estaba"
                | "estaban"
                | "habia"
                | "hacia"
                | "desde"
                | "entre"
                | "sobre"
                | "cuando"
                | "donde"
                | "porque"
                | "aunque"
                | "tenia"
                | "cada"
                | "solo"
                | "sino"
                | "todo"
                | "toda"
                | "todos"
                | "todas"
                | "bien"
                | "algo"
                | "nada"
                | "ella"
                | "ellos"
                | "ellas"
                | "luego"
                | "ahora"
                | "puedo"
                | "quiero"
                | "vamos"
                | "dijo"
                | "tiene"
                | "muy"
                | "mas"
        )
}

/// The phrases of three words (two of them with weight) that at least `min_parts` parts tell,
/// the most told first, without two phrases that share a pair of words.
#[must_use]
pub fn repeated_motifs(parts: &[PartText], min_parts: usize, limit: usize) -> Vec<Motif> {
    let mut ranked: Vec<_> = count_phrases(parts)
        .into_iter()
        .filter(|(_, (_, counts))| counts.len() >= min_parts)
        .collect();
    ranked.sort_by(|(ak, (_, a)), (bk, (_, b))| {
        b.len()
            .cmp(&a.len())
            .then_with(|| b.values().sum::<usize>().cmp(&a.values().sum::<usize>()))
            .then_with(|| ak.cmp(bk))
    });
    let mut pairs: BTreeSet<(String, String)> = BTreeSet::new();
    let mut out = Vec::new();
    for (key, (phrase, counts)) in ranked {
        let mine: Vec<(String, String)> = key
            .windows(2)
            .map(|pair| (pair[0].clone(), pair[1].clone()))
            .collect();
        if mine.iter().any(|pair| pairs.contains(pair)) {
            continue;
        }
        pairs.extend(mine);
        let parts = counts
            .into_iter()
            .map(|(index, count)| (parts[index].id.clone(), count))
            .collect();
        out.push(Motif { phrase, parts });
        if out.len() == limit {
            break;
        }
    }
    out
}

type Phrases = BTreeMap<Vec<String>, (String, BTreeMap<usize, usize>)>;

/// Every phrase of three words with weight, how it is written first and how often each part tells it.
fn count_phrases(parts: &[PartText]) -> Phrases {
    let mut found = Phrases::new();
    for (index, part) in parts.iter().enumerate() {
        for paragraph in &part.paragraphs {
            let flat = paragraph.replace(['\n', '\r'], " ");
            for sentence in flat.unicode_sentences() {
                let shown: Vec<String> = sentence
                    .unicode_words()
                    .filter(|word| word.chars().any(char::is_alphabetic))
                    .map(str::to_lowercase)
                    .collect();
                let folded: Vec<String> = shown.iter().map(|word| fold_plain(word)).collect();
                for (at, window) in folded.windows(MOTIF_WORDS).enumerate() {
                    if window.iter().filter(|word| !weak(word)).count() < 2 {
                        continue;
                    }
                    let entry = found.entry(window.to_vec()).or_insert_with(|| {
                        (shown[at..at + MOTIF_WORDS].join(" "), BTreeMap::new())
                    });
                    *entry.1.entry(index).or_insert(0) += 1;
                }
            }
        }
    }
    found
}

/// A character a trait is given to, with the sentence that gives it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraitHit {
    /// The trait the author follows.
    pub name: String,
    /// The root the sentence names.
    pub root: String,
    /// The sentence.
    pub quote: String,
    /// The block it is in.
    pub block: usize,
    /// The paragraph, counting those that hold sentences, from 1.
    pub paragraph: usize,
}

/// Every sentence that carries one of the traits and the roots it names.
#[must_use]
pub fn trait_hits(document: &Document, specs: &[TraitSpec], names: &MentionNames) -> Vec<TraitHit> {
    let mut out = Vec::new();
    if specs.is_empty() {
        return out;
    }
    let wanted: Vec<(&TraitSpec, Vec<Vec<String>>)> = specs
        .iter()
        .map(|spec| {
            (
                spec,
                spec.terms.iter().map(|term| phrase_words(term)).collect(),
            )
        })
        .collect();
    for sentence in sentences(document) {
        for (spec, terms) in &wanted {
            if !terms.iter().any(|term| find_in(&sentence.words, term) > 0) {
                continue;
            }
            let roots: BTreeSet<&str> = names
                .appearances(&sentence.text)
                .into_iter()
                .map(|appearance| appearance.root)
                .collect();
            for root in roots {
                out.push(TraitHit {
                    name: spec.name.clone(),
                    root: root.to_owned(),
                    quote: sentence.text.clone(),
                    block: sentence.block,
                    paragraph: sentence.paragraph,
                });
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc(text: &str) -> Document {
        Document::parse(text.to_owned())
    }

    #[test]
    fn caps_round_trip_through_their_lines() {
        let caps = parse_caps(
            "- Frase media: 14\n- Comparaciones: 2\n- Y encadenadas: 3\n- Prohibido: de repente, como si\n- Límite: despacio = 5\n- Rasgo: insomnio = insomnio, no podía dormir\n- Dialecto: neutro\n",
        )
        .unwrap_or_default();
        assert_eq!(caps.sentence_mean, Some(14));
        assert_eq!(caps.forbidden, ["de repente", "como si"]);
        assert_eq!(caps.limits, [("despacio".to_owned(), 5)]);
        assert_eq!(caps.traits[0].terms, ["insomnio", "no podía dormir"]);
        assert_eq!(caps.dialect, Some(Dialect::Neutral));
        assert!(parse_caps("- Frase larga: 3").is_err());
        assert!(parse_caps("- Frase media: mucho").is_err());
        assert!(parse_caps("- Dialecto: klingon").is_err());
    }

    #[test]
    fn a_scope_is_replaced_and_every_other_byte_stays() {
        let file = new_caps_file();
        let one = with_scope(&file, None, EVERYWHERE, "- Comparaciones: 3");
        let two = with_scope(
            &one,
            Some(&["Tidewater", "tidewater"]),
            "Tidewater",
            "- Dialecto: peninsular",
        );
        let three = with_scope(&two, None, EVERYWHERE, "- Comparaciones: 4");
        assert_eq!(scope_text(&three, None), "- Comparaciones: 4");
        assert_eq!(
            scope_text(&three, Some(&["Tidewater"])),
            "- Dialecto: peninsular"
        );
        assert!(three.starts_with("---\ntype: Style\n---"));
        let merged = caps_in(&three, None).with(&caps_in(&three, Some(&["Tidewater"])));
        assert_eq!(
            (merged.comparisons, merged.dialect),
            (Some(4), Some(Dialect::Peninsular))
        );
        let cleared = with_scope(&three, Some(&["Tidewater"]), "Tidewater", "");
        assert_eq!(scope_text(&cleared, Some(&["Tidewater"])), "");
    }

    #[test]
    fn the_mean_the_comparisons_the_chains_and_the_words_are_counted() {
        let part = doc(
            "La casa era grande como un barco y vieja y fría y húmeda. Llegó despacio. Salió despacio como si nada.\n\nCaminó despacio, de repente.\n",
        );
        let caps = parse_caps(
            "- Frase media: 3\n- Comparaciones: 1\n- Y encadenadas: 2\n- Prohibido: de repente\n- Límite: despacio = 2\n",
        )
        .unwrap_or_default();
        let found = style_findings(&part, &caps);
        let kinds: Vec<_> = found.iter().map(|f| f.kind).collect();
        assert!(kinds.contains(&StyleKind::MeanSentence));
        assert!(kinds.contains(&StyleKind::Chained));
        assert!(kinds.contains(&StyleKind::Forbidden));
        let limit = found.iter().find(|f| f.kind == StyleKind::Limit);
        assert_eq!(
            limit.map(|f| (f.count, f.limit, f.paragraph)),
            Some((3, 2, 2))
        );
        let comparison = found.iter().find(|f| f.kind == StyleKind::Comparison);
        assert_eq!(comparison.map(|f| f.count), Some(2));
        assert!(comparison.is_some_and(|f| f.quote.contains("como si nada")));
        assert!(style_findings(&part, &Caps::default()).is_empty());
    }

    #[test]
    fn voseo_and_vosotros_are_found_in_dialogue_only() {
        let part = doc(
            "—Vos tenés razón —dijo ella—. Mirá lo que querés.\n\nTenés razón, pensó ella sin decirlo.\n\n—Vosotros tenéis prisa. Y os lo digo. Estás bien, además.\n",
        );
        let neutral = dialect_slips(&part, Dialect::Neutral);
        let forms: Vec<_> = neutral.iter().map(|s| s.form.as_str()).collect();
        assert_eq!(
            forms,
            ["Vos", "tenés", "Mirá", "querés", "Vosotros", "tenéis", "os"]
        );
        assert_eq!(neutral[1].suggestion.as_deref(), Some("tienes"));
        assert!(neutral.iter().all(|s| s.paragraph != 2));
        let peninsular = dialect_slips(&part, Dialect::Peninsular);
        assert_eq!(peninsular.len(), 4);
        let river = dialect_slips(&part, Dialect::Rioplatense);
        assert_eq!(
            river.iter().map(|s| s.form.as_str()).collect::<Vec<_>>(),
            ["Vosotros", "tenéis", "os"]
        );
    }

    #[test]
    fn a_phrase_told_in_three_parts_is_a_motif_and_two_is_not() {
        let parts: Vec<PartText> = [
            "Sentía la mano en la nuca. Nada más.",
            "Ella sentía la mano en la nuca otra vez.",
            "Él sentía la mano en la nuca de nuevo. La puerta cerró.",
        ]
        .iter()
        .enumerate()
        .map(|(index, text)| PartText::of(&format!("p{index}"), &doc(text)))
        .collect();
        let motifs = repeated_motifs(&parts, 3, 10);
        assert_eq!(motifs.len(), 1, "{motifs:?}");
        assert!(motifs[0].phrase.contains("mano"));
        assert_eq!(motifs[0].parts.len(), 3);
        assert!(repeated_motifs(&parts[..2], 3, 10).is_empty());
    }

    #[test]
    fn a_trait_is_given_to_each_root_its_sentence_names() {
        let names = MentionNames::new([("elise", "Elise"), ("marc", "Marc")]);
        let part = doc(
            "Elise no podía dormir esa noche. Marc, con insomnio, miraba el techo. Nadie más lo notó.\n",
        );
        let spec = [TraitSpec {
            name: "insomnio".into(),
            terms: vec!["no podía dormir".into(), "insomnio".into()],
        }];
        let hits = trait_hits(&part, &spec, &names);
        let roots: Vec<_> = hits.iter().map(|hit| hit.root.as_str()).collect();
        assert_eq!(roots, ["elise", "marc"]);
        assert!(hits[1].quote.contains("techo"));
    }
}
