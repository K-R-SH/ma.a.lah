//! What a verse number offers: the words of the verse with how often each occurs, and the verses
//! related to it, by vocabulary as STEP finds them or by meaning from STEP's list.
//!
//! `data/related-meaning.bin.gz`, made by `tools/related/build.py`, holds for each verse (NRSV
//! numbering) the verses STEP's similarity model put beside it.

use std::collections::{BTreeSet, HashMap};
use std::io::Read;
use std::sync::{Arc, OnceLock};

use jsword_rs::mapping::map_verse;
use jsword_rs::osis::Node;
use jsword_rs::reference::VerseKey;
use jsword_rs::versification::Versification;
use serde::{Deserialize, Serialize};
use tantivy::query::{BooleanQuery, Occur, Query};
use ts_rs::TS;

use super::index::{self, failed};
use super::query::{alone, hit, matching, ranked, Searched, Sought};
use super::{BuildingBible, Progress, SearchResults, SearchState};
use crate::count::count;
use crate::error::{Error, ErrorCode, Result};
use crate::library::Library;
use crate::reading::{read_err, Handle, Place};
use crate::search::Search;
use crate::study::step_lexicon;
use crate::study::{matched, Matched, StrongsLanguage, StrongsNumber};

/// A number found in this many verses or more says too little about a verse to compare by.
const COMMON: usize = 200;
/// How many verses are listed for a vocabulary.
const MOST: usize = 50;
/// STEP's rule: a verse is related when it matches twice, by two of the numbers or by one that the
/// verse asked about has twice.
const MATCHES: usize = 2;

/// One number of a verse.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct VerseWord {
    pub number: String,
    /// The morphology codes of the first word of the verse that has the number.
    pub morph: Vec<String>,
    /// What the Hebrew or Greek text says of it, where that word has no code of its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub matched: Option<Matched>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub gloss: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub headword: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub transliteration: Option<String>,
    /// In how many verses of the verse's book the number is. None while the index is built, and for
    /// the words of a variant reading, which the index does not hold.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub in_book: Option<u32>,
    /// The same in the whole Bible.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub in_bible: Option<u32>,
}

/// The words of a verse, each number once, in verse order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct VerseWords {
    pub words: Vec<VerseWord>,
    /// Whether the counts are ready.
    pub state: SearchState,
    /// Why there are no counts, when the search index could not be built.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub failed: Option<String>,
}

/// The module's verse at a place.
fn ordinal_of(h: &Handle, place: &Place) -> Result<u32> {
    let v11n = h.v11n();
    let key = place
        .verse
        .and_then(|verse| VerseKey::new(v11n, &place.book, place.chapter, verse).ok())
        .ok_or_else(|| {
            Error::new(
                ErrorCode::InvalidReference,
                format!("{} has no such verse.", h.description),
            )
        })?;
    Ok(v11n.ordinal(key.book(), key.chapter(), key.verse()))
}

/// One number of one word.
struct Tag {
    number: StrongsNumber,
    /// The word's morphology codes.
    morph: Vec<String>,
    /// The word is in a title that is part of the text, as a psalm's is.
    in_title: bool,
}

/// The numbers tagged in a verse, one for each time.
struct Tagged {
    numbers: Vec<Tag>,
    /// They are of a variant reading, which the search index does not hold.
    variant: bool,
}

/// The numbers of the text the reader shows. A verse made only of variant readings, as some of the
/// Septuagint's are, gives those of its first reading.
fn tagged(nodes: &[Node]) -> Tagged {
    fn walk(nodes: &[Node], first_reading: bool, in_title: bool, out: &mut Vec<Tag>) {
        for node in nodes {
            match node {
                Node::Word(w) => {
                    for number in w.strongs.iter().filter_map(|s| StrongsNumber::parse(s)) {
                        out.push(Tag {
                            number: number.entry(),
                            morph: w.morph.clone(),
                            in_title,
                        });
                    }
                    walk(&w.children, first_reading, in_title, out);
                }
                // What is not part of the verse's text: see `verse_text`.
                Node::Heading(heading)
                    if !heading
                        .attrs
                        .iter()
                        .any(|(k, v)| k == "canonical" && v == "true") => {}
                Node::Heading(heading) => walk(&heading.children, first_reading, true, out),
                Node::Note(_) => {}
                Node::Variant(variant) => {
                    let first = variant
                        .attrs
                        .iter()
                        .any(|(k, v)| k == "subType" && v == "x-1");
                    if first_reading && first {
                        walk(&variant.children, first_reading, in_title, out);
                    }
                }
                node => walk(node.children(), first_reading, in_title, out),
            }
        }
    }
    let mut out = Vec::new();
    walk(nodes, false, false, &mut out);
    let variant = out.is_empty();
    if variant {
        walk(nodes, true, false, &mut out);
    }
    Tagged {
        numbers: out,
        variant,
    }
}

/// `STEPBible`'s own numbers for prefixes, endings and punctuation, which the lexicon has no words
/// for. A row of one would say nothing.
fn affix(number: StrongsNumber) -> bool {
    number.language == StrongsLanguage::Hebrew && number.number >= 9000
}

/// The numbers of one verse in verse order, as [`tagged`] gives them.
fn numbers_of(h: &Handle, ordinal: u32) -> Result<Tagged> {
    let doc = h
        .module
        .read_ordinal_doc(ordinal)
        .map_err(|e| read_err(h.id(), e))?;
    Ok(tagged(&doc.nodes))
}

/// STEP's list: the references, and for each the places of its related verses among them.
struct Meaning {
    refs: Vec<String>,
    place: HashMap<String, usize>,
    related: Vec<Vec<u16>>,
}

fn parse_meaning(data: &[u8]) -> Option<Meaning> {
    let (head, mut rest) = data.split_first_chunk::<4>()?;
    let len = usize::try_from(u32::from_le_bytes(*head)).ok()?;
    let mut refs = Vec::with_capacity(len);
    for _ in 0..len {
        let end = rest.iter().position(|&b| b == b'\n')?;
        refs.push(std::str::from_utf8(rest.get(..end)?).ok()?.to_owned());
        rest = rest.get(end + 1..)?;
    }
    let mut related = Vec::with_capacity(len);
    for _ in 0..len {
        let (&n, after) = rest.split_first()?;
        let (list, after) = after.split_at_checked(usize::from(n) * 2)?;
        related.push(
            list.as_chunks::<2>()
                .0
                .iter()
                .map(|&b| u16::from_le_bytes(b))
                .collect(),
        );
        rest = after;
    }
    let place = refs.iter().cloned().zip(0..).collect();
    Some(Meaning {
        refs,
        place,
        related,
    })
}

#[expect(
    clippy::expect_used,
    reason = "the data is built into the app, and the tests read it"
)]
fn meaning() -> &'static Meaning {
    static MEANING: OnceLock<Meaning> = OnceLock::new();
    MEANING.get_or_init(|| {
        let mut data = Vec::new();
        flate2::read::GzDecoder::new(&include_bytes!("../../data/related-meaning.bin.gz")[..])
            .read_to_end(&mut data)
            .expect("the data is built by tools/related/build.py");
        parse_meaning(&data).expect("the data is built by tools/related/build.py")
    })
}

/// Where a verse of one numbering is in another: nowhere, one verse or several.
fn mapped(
    from: &'static Versification,
    to: &'static Versification,
    book: &str,
    chapter: u32,
    verse: u32,
) -> Vec<(String, u32, u32)> {
    if from.name == to.name {
        return vec![(book.to_owned(), chapter, verse)];
    }
    let Ok(found) = VerseKey::new(from, book, chapter, verse).and_then(|key| map_verse(&key, to))
    else {
        return Vec::new();
    };
    found
        .verses()
        .map(|k| (k.book().to_owned(), k.chapter(), k.verse()))
        .collect()
}

/// The verses the list gives for one verse of the module, in the module's order, without it.
fn by_meaning(h: &Handle, ordinal: u32) -> Result<Vec<u32>> {
    let v11n = h.v11n();
    let nrsv = Versification::by_name("NRSV")
        .ok_or_else(|| Error::new(ErrorCode::Module, "The NRSV numbering is missing."))?;
    let (book, chapter, verse) = v11n.decode_ordinal(ordinal);
    let list = meaning();
    let mut found = BTreeSet::new();
    for (book, chapter, verse) in mapped(v11n, nrsv, book, chapter, verse) {
        let Some(related) = list
            .place
            .get(&format!("{book}.{chapter}.{verse}"))
            .and_then(|&i| list.related.get(i))
        else {
            continue;
        };
        for reference in related
            .iter()
            .filter_map(|&i| list.refs.get(usize::from(i)))
        {
            let mut parts = reference.split('.');
            let (Some(book), Some(Ok(chapter)), Some(Ok(verse))) = (
                parts.next(),
                parts.next().map(str::parse),
                parts.next().map(str::parse),
            ) else {
                continue;
            };
            for (book, chapter, verse) in mapped(nrsv, v11n, book, chapter, verse) {
                if let Ok(key) = VerseKey::new(v11n, &book, chapter, verse) {
                    found.insert(v11n.ordinal(key.book(), key.chapter(), key.verse()));
                }
            }
        }
    }
    found.remove(&ordinal);
    let held = h.module.entry_ordinals().map_err(|e| read_err(h.id(), e))?;
    let held: BTreeSet<u32> = held.into_iter().collect();
    Ok(verses_with_text(v11n, found, &held))
}

/// The verses among `found` that the module has. A verse of one numbering can be a chapter's
/// heading in another, which has no text to show.
fn verses_with_text(v11n: &Versification, found: BTreeSet<u32>, held: &BTreeSet<u32>) -> Vec<u32> {
    found
        .into_iter()
        .filter(|&o| held.contains(&o) && v11n.decode_ordinal(o).2 > 0)
        .collect()
}

/// Verses of one Bible as an answer, unmarked or marked where `sought` matches.
fn listed(
    module: &str,
    h: Arc<Handle>,
    found: &[u32],
    sought: Option<Sought>,
) -> Result<SearchResults> {
    let mut results = SearchResults::empty();
    results.total = count(found.len());
    let mut bible = Searched::unmarked(module, h, found.to_vec());
    bible.mark(sought);
    let bibles = [bible];
    for row in alone(found.iter()) {
        results.hits.push(hit(&bibles, &row)?);
    }
    Ok(results)
}

impl Search {
    /// The words of a verse with their counts. Never waits for an index: without one the counts
    /// are left out and a build is queued. A Bible without Strong's numbers has no words.
    pub fn verse_words(
        &self,
        library: &Library,
        module: &str,
        place: &Place,
    ) -> Result<VerseWords> {
        let h = library.handle(module)?;
        let ordinal = ordinal_of(&h, place)?;
        let Tagged { numbers, variant } = numbers_of(&h, ordinal)?;
        let mut state = SearchState::Ready;
        let mut counted = None;
        let mut failed = None;
        if !numbers.is_empty() && !variant {
            if let Some((dir, _)) = self.finished(module)? {
                counted = index::open(&dir).ok();
                if counted.is_none() {
                    self.rebuild(module)?;
                    state = SearchState::Building;
                }
            } else {
                // The words need no index: they are listed without their counts.
                if let Some(e) = self.failure(module) {
                    failed = Some(e.message);
                } else {
                    self.ensure_index(module, true)?;
                    state = SearchState::Building;
                }
            }
        }
        let v11n = h.v11n();
        let mut words = Vec::new();
        let mut seen = BTreeSet::new();
        for Tag {
            number,
            morph,
            in_title,
        } in numbers
        {
            if !seen.insert(number.to_string()) {
                continue;
            }
            let found = match &counted {
                Some((index, fields)) => {
                    let sought = Sought::Strongs(vec![number]);
                    Some(matching(index, sought.queries(*fields)?.0.as_ref())?)
                }
                None => None,
            };
            let matched = morph
                .is_empty()
                .then(|| matched::of(h.id(), v11n, ordinal, number, in_title))
                .flatten();
            let mut senses = step_lexicon::senses(number);
            if senses.is_empty() && affix(number) {
                continue;
            }
            // The sense the text means, as Joshua for G2424 in Heb 4:8, or else the first.
            let meant = matched
                .as_ref()
                .and_then(|m| m.sense.as_deref())
                .and_then(|sense| senses.iter().position(|s| s.number == sense));
            let sense = (!senses.is_empty()).then(|| senses.swap_remove(meant.unwrap_or(0)));
            let (gloss, headword, transliteration) = sense.map_or_else(Default::default, |s| {
                let full = |text: String| (!text.is_empty()).then_some(text);
                (full(s.gloss), full(s.headword), full(s.transliteration))
            });
            words.push(VerseWord {
                number: number.to_string(),
                morph,
                matched,
                gloss,
                headword,
                transliteration,
                in_book: found.as_ref().map(|f| {
                    count(
                        f.iter()
                            .filter(|&&o| v11n.decode_ordinal(o).0 == place.book)
                            .count(),
                    )
                }),
                in_bible: found.map(|f| count(f.len())),
            });
        }
        Ok(VerseWords {
            words,
            state,
            failed,
        })
    }

    /// The verses the list of meanings puts beside a verse, in Bible order. Needs neither Strong's
    /// numbers nor an index.
    pub fn related_by_meaning(
        &self,
        library: &Library,
        module: &str,
        place: &Place,
    ) -> Result<SearchResults> {
        let h = library.handle(module)?;
        let found = by_meaning(&h, ordinal_of(&h, place)?)?;
        let none = found.is_empty();
        let mut results = listed(module, h, &found, None)?;
        if none {
            results.scope_note = Some("The list has nothing for this verse.".to_owned());
        }
        Ok(results)
    }

    /// Up to 50 verses that match the verse's less common numbers twice, the most relevant first.
    pub fn related_by_vocabulary(
        &self,
        library: &Library,
        module: &str,
        place: &Place,
    ) -> Result<SearchResults> {
        let h = library.handle(module)?;
        let ordinal = ordinal_of(&h, place)?;
        let note = |note: String| {
            let mut results = SearchResults::empty();
            results.scope_note = Some(note);
            results
        };
        let numbers = numbers_of(&h, ordinal)?.numbers;
        if numbers.is_empty() {
            return Ok(note(format!(
                "{} gives this verse no Strong's numbers.",
                h.description
            )));
        }
        let building = || {
            let mut results = SearchResults::empty();
            results.state = SearchState::Building;
            results.building.push(BuildingBible {
                module: module.to_owned(),
                progress: self
                    .progress(module)
                    .unwrap_or(Progress { done: 0, total: 0 }),
            });
            results
        };
        let Some((dir, _)) = self.finished(module)? else {
            if let Some(e) = self.failure(module) {
                return Err(e);
            }
            self.ensure_index(module, true)?;
            return Ok(building());
        };
        let Ok((index, fields)) = index::open(&dir) else {
            self.rebuild(module)?;
            return Ok(building());
        };
        let mut kept = Vec::new();
        let mut any: Vec<(Occur, Box<dyn Query>)> = Vec::new();
        let mut matches: HashMap<u32, usize> = HashMap::new();
        for Tag { number, .. } in numbers {
            let sought = Sought::Strongs(vec![number]);
            let query = sought.queries(fields)?.0;
            let found = matching(&index, query.as_ref())?;
            if found.len() < COMMON {
                for o in found {
                    *matches.entry(o).or_default() += 1;
                }
                kept.push(number);
                any.push((Occur::Should, query));
            }
        }
        if kept.is_empty() {
            return Ok(note(
                "Every word of this verse is too common to compare by.".to_owned(),
            ));
        }
        let mut found = ranked(&index, &BooleanQuery::new(any)).map_err(failed)?;
        found.retain(|&o| o != ordinal && matches.get(&o).is_some_and(|&n| n >= MATCHES));
        found.truncate(MOST);
        if found.is_empty() {
            return Ok(note(
                "No other verse shares enough of this verse's less common words.".to_owned(),
            ));
        }
        let mut results = listed(module, h, &found, Some(Sought::Strongs(kept)))?;
        results.has_strongs_data = true;
        Ok(results)
    }
}

#[cfg(test)]
mod tests {
    use jsword_rs::osis::{Variant, Word};

    use super::*;

    fn word(number: &str) -> Node {
        Node::Word(Word {
            strongs: vec![number.to_owned()],
            ..Word::default()
        })
    }

    fn reading(which: &str, number: &str) -> Node {
        Node::Variant(Variant {
            tag: "seg".to_owned(),
            attrs: vec![("subType".to_owned(), which.to_owned())],
            children: vec![word(number)],
            ..Variant::default()
        })
    }

    fn numbers(nodes: &[Node]) -> Vec<String> {
        tagged(nodes)
            .numbers
            .iter()
            .map(|n| n.number.to_string())
            .collect()
    }

    #[test]
    fn numbers_from_9000_are_prefixes_and_endings() {
        let parsed = |text| StrongsNumber::parse(text).unwrap();
        assert!(affix(parsed("H9003")));
        assert!(!affix(parsed("H7225")));
        assert!(!affix(parsed("G9003")));
    }

    #[test]
    fn a_chapter_heading_is_not_a_related_verse() {
        let v11n = Versification::kjv();
        let (heading, verse) = (v11n.ordinal("Lev", 6, 0), v11n.ordinal("Lev", 6, 1));
        let held = BTreeSet::from([heading, verse]);
        assert_eq!(verses_with_text(v11n, held.clone(), &held), [verse]);
    }

    #[test]
    fn variant_readings_are_left_out_of_a_verse_that_has_text_of_its_own() {
        let nodes = [word("G25"), reading("x-1", "G26"), reading("x-2", "G27")];
        assert_eq!(numbers(&nodes), ["G25"]);
        assert!(!tagged(&nodes).variant);
    }

    #[test]
    fn a_verse_made_only_of_variants_gives_its_first_reading() {
        let nodes = [reading("x-1", "G26"), reading("x-2", "G27")];
        assert_eq!(numbers(&nodes), ["G26"]);
        assert!(tagged(&nodes).variant);
    }
}
