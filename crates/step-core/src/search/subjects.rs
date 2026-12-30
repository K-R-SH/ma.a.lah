//! Search by subject: the topics of Nave's Topical Bible, and the section headings of the chosen
//! Bibles. `tools/subjects/build.py` makes the data file from STEP's copy of Nave. The topics are
//! English whatever the Bibles are, and need no index; the headings are in each Bible's index.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::io::Read;
use std::sync::{Arc, OnceLock};

use jsword_rs::mapping::map_verse;
use jsword_rs::reference::VerseKey;
use jsword_rs::versification::Versification;
use serde::{Deserialize, Serialize};
use tantivy::query::{BooleanQuery, Occur, Query, TermQuery};
use tantivy::schema::{IndexRecordOption, Value};
use tantivy::{Index, TantivyDocument, Term};
use ts_rs::TS;

use super::index::{self, failed, heading_terms, indexed_terms, Fields};
use super::merge;
use super::query::{allowed, alone, hit, matching, place, Allowed, Searched};
use super::stem::Stemming;
use super::{BuildingBible, Progress, Scope, Search, SearchResults, SkippedBible};
use crate::count::count;
use crate::error::{Error, ErrorCode, Result};
use crate::library::Library;
use crate::reading::{read_err, Handle, Place};

/// What a subject search found.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SubjectResults {
    /// Nave's topics with a matching subheading that the chosen Bibles have verses for.
    pub topics: Vec<SubjectTopic>,
    /// The matching headings of each Bible that has any, in the order chosen.
    pub headings: Vec<BibleHeadings>,
    /// Bibles whose headings are not in the results yet.
    pub building: Vec<BuildingBible>,
    pub skipped: Vec<SkippedBible>,
    /// Why there is nothing to search: the Bible lacks the testament.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub scope_note: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct SubjectTopic {
    pub name: String,
    pub entries: Vec<SubjectEntry>,
}

/// One subheading of a topic.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct SubjectEntry {
    /// What [`Search::subject_verses`] opens. It holds for one version of the app.
    pub id: u32,
    pub title: String,
    /// How many of its verses the chosen Bibles have in the scope, in KJV numbering.
    pub verses: u32,
    /// Topics Nave says to see also.
    pub see: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct BibleHeadings {
    pub module: String,
    pub headings: Vec<SubjectHeading>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct SubjectHeading {
    /// The verse the heading stands at, in the Bible's own numbering.
    pub place: Place,
    pub text: String,
}

/// One line of the data file.
struct Entry {
    topic: &'static str,
    title: &'static str,
    /// Stretches of KJV ordinals.
    verses: Vec<(u32, u32)>,
    see: Vec<&'static str>,
    /// The English stems of the topic and the subheading.
    stems: HashSet<String>,
}

fn english() -> Option<Stemming> {
    Stemming::for_language("en")
}

/// Unpacked the first time a subject is searched.
#[expect(
    clippy::expect_used,
    reason = "the file is part of the build, and the tests read every line"
)]
fn nave() -> &'static [Entry] {
    static TEXT: OnceLock<String> = OnceLock::new();
    static ENTRIES: OnceLock<Vec<Entry>> = OnceLock::new();
    ENTRIES.get_or_init(|| {
        let text = TEXT.get_or_init(|| {
            let mut text = String::new();
            flate2::read::GzDecoder::new(&include_bytes!("../../data/nave.tsv.gz")[..])
                .read_to_string(&mut text)
                .expect("the data is built by tools/subjects/build.py");
            text
        });
        let stemming = english();
        let mut entries: Vec<Entry> = text
            .lines()
            .map(|line| {
                let mut cells = line.split('\t');
                let mut cell = || cells.next().expect("four cells a line");
                let (topic, title) = (cell(), cell());
                let verses = cell().split_whitespace().map(stretch).collect();
                let see = cell().split(';').filter(|s| !s.is_empty()).collect();
                let stems = [topic, title]
                    .iter()
                    .flat_map(|t| heading_terms(t, stemming.as_ref()))
                    .collect();
                Entry {
                    topic,
                    title,
                    verses,
                    see,
                    stems,
                }
            })
            .collect();
        resolve_see(&mut entries, stemming.as_ref());
        entries
    })
}

/// Makes every "see also" one that a search finds. Nave names some subheadings and topics it does
/// not have: the topic alone is offered then, and nothing when that is missing too.
fn resolve_see(entries: &mut [Entry], stemming: Option<&Stemming>) {
    let mut holding: HashMap<&str, HashSet<usize>> = HashMap::new();
    for (i, entry) in entries.iter().enumerate() {
        for stem in &entry.stems {
            holding.entry(stem).or_default().insert(i);
        }
    }
    // A target is searched for with `:-` read as a space.
    let finds = |target: &str| {
        let sought = heading_terms(&target.replace(":-", " "), stemming);
        let mut sets: Vec<_> = sought.iter().map(|s| holding.get(s.as_str())).collect();
        sets.sort_by_key(|set| set.map_or(0, HashSet::len));
        let Some((Some(fewest), others)) = sets.split_first() else {
            return false;
        };
        fewest
            .iter()
            .any(|i| others.iter().all(|set| set.is_some_and(|s| s.contains(i))))
    };
    let mut known: HashMap<&'static str, Option<&'static str>> = HashMap::new();
    let resolved: Vec<Vec<&'static str>> = entries
        .iter()
        .map(|entry| {
            let mut see: Vec<&'static str> = Vec::new();
            for &target in &entry.see {
                let found = *known.entry(target).or_insert_with(|| {
                    let topic = target.split_once(":-").map(|(topic, _)| topic.trim());
                    [Some(target), topic]
                        .into_iter()
                        .flatten()
                        .find(|t| finds(t))
                });
                see.extend(found.filter(|f| !see.contains(f)));
            }
            see
        })
        .collect();
    for (entry, see) in entries.iter_mut().zip(resolved) {
        entry.see = see;
    }
}

/// `Book.chapter` or `Book.chapter.first[-last]` as KJV ordinals.
#[expect(
    clippy::expect_used,
    reason = "the file is part of the build, and the tests read every line"
)]
fn stretch(text: &str) -> (u32, u32) {
    let kjv = Versification::kjv();
    let mut parts = text.split('.');
    let book = parts.next().expect("a book");
    let chapter: u32 = parts
        .next()
        .and_then(|c| c.parse().ok())
        .expect("a chapter");
    let (first, last) = match parts.next() {
        None => (1, kjv.last_verse(book, chapter)),
        Some(verses) => {
            let (first, last) = verses.split_once('-').unwrap_or((verses, verses));
            (
                first.parse().expect("a verse"),
                last.parse().expect("a verse"),
            )
        }
    };
    assert!(
        kjv.is_valid(book, chapter, last) && first <= last,
        "no such verses: {text}"
    );
    (
        kjv.ordinal(book, chapter, first),
        kjv.ordinal(book, chapter, last),
    )
}

/// A name without the other names Nave gives in brackets, which are searched but not shown.
fn shown(name: &str) -> String {
    let mut out = String::new();
    let mut depth = 0u32;
    for c in name.chars() {
        match c {
            '[' => depth += 1,
            ']' => depth = depth.saturating_sub(1),
            _ if depth == 0 => out.push(c),
            _ => {}
        }
    }
    let out = out.split_whitespace().collect::<Vec<_>>().join(" ");
    out.replace(" ,", ",")
}

/// A chosen Bible that has text in the scope, and where its verses are.
struct Within<'a> {
    module: &'a str,
    h: Arc<Handle>,
    /// The ordinals of its verses in the scope.
    verses: HashSet<u32>,
    /// What each KJV verse asked for so far is here.
    mapped: HashMap<u32, Vec<u32>>,
}

impl Within<'_> {
    /// The verses of this Bible that hold a KJV verse.
    fn has(&mut self, kjv_ordinal: u32) -> &[u32] {
        let Within {
            h, verses, mapped, ..
        } = self;
        mapped.entry(kjv_ordinal).or_insert_with(|| {
            let (from, to) = (Versification::kjv(), h.v11n());
            let (book, chapter, verse) = from.decode_ordinal(kjv_ordinal);
            VerseKey::new(from, book, chapter, verse)
                .and_then(|k| map_verse(&k, to))
                .map(|p| {
                    p.verses()
                        // A psalm's title has no verse of its own: it goes with the first verse.
                        .map(|k| to.ordinal(k.book(), k.chapter(), k.verse().max(1)))
                        .filter(|o| verses.contains(o))
                        .collect()
                })
                .unwrap_or_default()
        })
    }
}

/// The chosen Bibles that can show verses in the scope.
struct Chosen<'a> {
    bibles: Vec<Within<'a>>,
    skipped: Vec<SkippedBible>,
    scope_note: Option<String>,
}

/// As [`Search::search`]: with one Bible what cannot be searched is an error or a note, with
/// several that Bible is skipped with the reason as long as another can answer.
fn chosen<'a>(library: &Library, modules: &'a [String], scope: &Scope) -> Result<Chosen<'a>> {
    let mut ids: Vec<&str> = Vec::new();
    for m in modules {
        if !ids.contains(&m.as_str()) {
            ids.push(m);
        }
    }
    let several = ids.len() > 1;
    let mut out = Chosen {
        bibles: Vec::new(),
        skipped: Vec::new(),
        scope_note: None,
    };
    let mut refused = None;
    for module in ids {
        let h = library.handle(module)?;
        let why = match allowed(&h, scope) {
            Ok(Allowed::Nothing(why)) => {
                out.scope_note.get_or_insert_with(|| why.clone());
                why
            }
            Ok(allowed) => {
                let v11n = h.v11n();
                let verses = h
                    .module
                    .entry_ordinals()
                    .map_err(|e| read_err(h.id(), e))?
                    .into_iter()
                    .filter(|&o| v11n.decode_ordinal(o).2 > 0 && allowed.holds(o))
                    .collect();
                out.bibles.push(Within {
                    module,
                    h,
                    verses,
                    mapped: HashMap::new(),
                });
                continue;
            }
            Err(e) if several && e.code == ErrorCode::InvalidScope => {
                let why = e.message.clone();
                refused.get_or_insert(e);
                why
            }
            Err(e) => return Err(e),
        };
        if several {
            out.skipped.push(SkippedBible {
                module: module.to_owned(),
                reason: why,
            });
        }
    }
    if !out.bibles.is_empty() {
        out.scope_note = None;
    } else if let Some(e) = refused {
        return Err(e);
    }
    Ok(out)
}

/// The topics whose name or subheading holds every one of the stems.
fn topics(sought: &[String], bibles: &mut [Within<'_>]) -> Vec<SubjectTopic> {
    let mut out: Vec<SubjectTopic> = Vec::new();
    // Where each topic is in `out`: Nave mixes the subheadings of some. By the name as written,
    // so that two topics that read alike stay two.
    let mut listed: HashMap<&str, usize> = HashMap::new();
    for (id, entry) in (0u32..).zip(nave()) {
        if !sought.iter().all(|s| entry.stems.contains(s)) {
            continue;
        }
        let verses = entry
            .verses
            .iter()
            .flat_map(|&(a, b)| a..=b)
            .collect::<BTreeSet<_>>();
        let present = count(
            verses
                .iter()
                .filter(|&&v| bibles.iter_mut().any(|b| !b.has(v).is_empty()))
                .count(),
        );
        // One that only points to other topics has no verses to lack, but it must point somewhere.
        if present == 0 && (!entry.verses.is_empty() || entry.see.is_empty()) {
            continue;
        }
        let found = SubjectEntry {
            id,
            title: shown(entry.title),
            verses: present,
            see: entry.see.iter().map(|s| (*s).to_owned()).collect(),
        };
        let at = *listed.entry(entry.topic).or_insert_with(|| {
            out.push(SubjectTopic {
                name: shown(entry.topic),
                entries: Vec::new(),
            });
            out.len() - 1
        });
        if let Some(topic) = out.get_mut(at) {
            topic.entries.push(found);
        }
    }
    // The topic that is named comes first: `god` is in hundreds of others. A "see also" names
    // its topic before the subheading. Otherwise Nave's order stands.
    let stemming = english();
    out.sort_by_cached_key(|topic| {
        let name = heading_terms(&topic.name, stemming.as_ref());
        if name == sought {
            0
        } else if sought.starts_with(&name) {
            1
        } else {
            2
        }
    });
    out
}

/// The headings of one index that hold every word typed, in Bible order.
fn headings_in(
    index: &Index,
    fields: Fields,
    text: &str,
    stemming: Option<&Stemming>,
    h: &Handle,
    within: &HashSet<u32>,
) -> Result<Vec<SubjectHeading>> {
    // As in the Words search, the word as typed counts beside its stem: a stemmer can take it
    // apart differently once its accents are left off.
    let sought: Vec<(String, String)> = heading_terms(text, stemming)
        .into_iter()
        .zip(heading_terms(text, None))
        .collect();
    let term = |word: &str| -> Box<dyn Query> {
        Box::new(TermQuery::new(
            Term::from_field_text(fields.heading_terms, word),
            IndexRecordOption::Basic,
        ))
    };
    let query = BooleanQuery::new(
        sought
            .iter()
            .map(|(stem, typed)| {
                let either = BooleanQuery::new(vec![
                    (Occur::Should, term(stem)),
                    (Occur::Should, term(typed)),
                ]);
                (Occur::Must, Box::new(either) as Box<dyn Query>)
            })
            .collect(),
    );
    let mut found = matching(index, &query)?;
    found.retain(|o| within.contains(o));
    let searcher = index.reader().map_err(failed)?.searcher();
    let mut out = Vec::new();
    for ordinal in found {
        let of_verse = TermQuery::new(
            Term::from_field_u64(fields.ord, u64::from(ordinal)),
            IndexRecordOption::Basic,
        );
        let documents = searcher
            .search(&of_verse, &tantivy::collector::DocSetCollector)
            .map_err(failed)?;
        for address in documents {
            let document: TantivyDocument = searcher.doc(address).map_err(failed)?;
            for heading in document.get_all(fields.heading).filter_map(|v| v.as_str()) {
                // The words can be spread over two headings of one verse: each must have all.
                let words = indexed_terms(heading, stemming);
                if sought
                    .iter()
                    .all(|(stem, typed)| words.contains(stem) || words.contains(typed))
                {
                    out.push(SubjectHeading {
                        place: place(h.v11n(), ordinal),
                        text: heading.to_owned(),
                    });
                }
            }
        }
    }
    Ok(out)
}

impl Search {
    /// The topics and headings that hold every word of `text`. Never waits for a build: a Bible
    /// without an index is queued and named, and the topics are told all the same.
    pub fn search_subjects(
        &self,
        library: &Library,
        modules: &[String],
        text: &str,
        scope: &Scope,
    ) -> Result<SubjectResults> {
        let mut chosen = chosen(library, modules, scope)?;
        let mut results = SubjectResults {
            skipped: chosen.skipped,
            scope_note: chosen.scope_note,
            ..SubjectResults::default()
        };
        let sought = heading_terms(text, english().as_ref());
        if sought.is_empty() {
            return Ok(results);
        }
        results.topics = topics(&sought, &mut chosen.bibles);
        for bible in &chosen.bibles {
            match self.headings(bible, text) {
                Ok(Some(headings)) if headings.is_empty() => {}
                Ok(Some(headings)) => results.headings.push(BibleHeadings {
                    module: bible.module.to_owned(),
                    headings,
                }),
                Ok(None) => results.building.push(BuildingBible {
                    module: bible.module.to_owned(),
                    progress: self
                        .progress(bible.module)
                        .unwrap_or(Progress { done: 0, total: 0 }),
                }),
                // The topics are still an answer: the Bible is named and its headings left out.
                Err(e) if e.code == ErrorCode::IndexFailed => results.skipped.push(SkippedBible {
                    module: bible.module.to_owned(),
                    reason: e.message,
                }),
                Err(e) => return Err(e),
            }
        }
        Ok(results)
    }

    /// One Bible's matching headings; `None` while its index is being built.
    fn headings(&self, bible: &Within<'_>, text: &str) -> Result<Option<Vec<SubjectHeading>>> {
        let Some((dir, meta)) = self.finished(bible.module)? else {
            if let Some(e) = self.failure(bible.module) {
                return Err(e);
            }
            self.ensure_index(bible.module, true)?;
            return Ok(None);
        };
        let stemming = meta.language.as_deref().and_then(Stemming::for_language);
        let found = index::open(&dir).and_then(|(index, fields)| {
            headings_in(
                &index,
                fields,
                text,
                stemming.as_ref(),
                &bible.h,
                &bible.verses,
            )
        });
        if let Ok(found) = found {
            return Ok(Some(found));
        }
        self.rebuild(bible.module)?;
        Ok(None)
    }

    /// A page of the verses of one subheading, as the rows of a search, nothing marked.
    pub fn subject_verses(
        &self,
        library: &Library,
        modules: &[String],
        id: u32,
        scope: &Scope,
        offset: u32,
        limit: u32,
    ) -> Result<SearchResults> {
        let entry = nave()
            .get(id as usize)
            .ok_or_else(|| Error::new(ErrorCode::NoSuchEntry, "There is no such subject."))?;
        let mut chosen = chosen(library, modules, scope)?;
        let several = chosen.bibles.len() + chosen.skipped.len() > 1;
        let bibles: Vec<Searched<'_>> = chosen
            .bibles
            .iter_mut()
            .map(|bible| {
                let found: BTreeSet<u32> = entry
                    .verses
                    .iter()
                    .flat_map(|&(a, b)| a..=b)
                    .flat_map(|v| bible.has(v).to_vec())
                    .collect();
                Searched::unmarked(bible.module, bible.h.clone(), found.into_iter().collect())
            })
            .collect();
        let rows = if several {
            merge::rows(
                bibles
                    .iter()
                    .enumerate()
                    .map(|(i, b)| (i, b.v11n(), b.found())),
            )
        } else {
            alone(bibles.iter().flat_map(Searched::found))
        };
        let mut results = SearchResults::empty();
        results.skipped = chosen.skipped;
        results.scope_note = chosen.scope_note;
        results.total = count(rows.len());
        for row in rows.iter().skip(offset as usize).take(limit as usize) {
            results.hits.push(hit(&bibles, row)?);
        }
        Ok(results)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_see_also_is_one_a_search_finds() {
        let stemming = english();
        let targets: BTreeSet<&str> = nave().iter().flat_map(|e| e.see.iter().copied()).collect();
        for target in &targets {
            let sought = heading_terms(&target.replace(":-", " "), stemming.as_ref());
            assert!(
                nave()
                    .iter()
                    .any(|e| sought.iter().all(|s| e.stems.contains(s))),
                "{target} finds nothing"
            );
        }
        // A subheading Nave does not have leaves its topic.
        assert!(!targets.contains("GOD:- Omniscient") && targets.contains("GOD"));
    }

    #[test]
    fn every_line_of_the_data_is_read() {
        let entries = nave();
        assert_eq!(entries.len(), 22_271);
        // STEP's line for this one starts with a tab.
        assert!(entries
            .iter()
            .any(|e| e.topic == "ART" && e.title.starts_with("Artisans") && !e.see.is_empty()));
        // All but the few whose only "see also" is one Nave does not have.
        let bare = entries
            .iter()
            .filter(|e| e.verses.is_empty() && e.see.is_empty());
        assert!(bare.count() < 30);
    }

    #[test]
    fn the_commonest_word_is_matched_at_once() {
        let entries = nave();
        let start = std::time::Instant::now();
        let sought = heading_terms("of", english().as_ref());
        let found = entries
            .iter()
            .filter(|e| sought.iter().all(|s| e.stems.contains(s)))
            .count();
        assert!(found > 1000);
        assert!(start.elapsed() < std::time::Duration::from_secs(1));
    }

    #[test]
    fn other_names_are_not_shown() {
        assert_eq!(shown("TEETOTLISM [TOTAL ABSTINENCE]"), "TEETOTLISM");
        assert_eq!(shown("Staff [Rod] of, buds"), "Staff of, buds");
    }
}
