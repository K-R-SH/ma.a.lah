//! Joining the verses found in several Bibles: two are one verse when the versification mapping
//! takes them to the same KJVA verse.

use std::collections::BTreeMap;

use jsword_rs::mapping::map_verse;
use jsword_rs::reference::VerseKey;
use jsword_rs::versification::Versification;

/// Where a row goes. A verse the mapping cannot place stays a row of its own, where its own book,
/// chapter and verse would put it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Key {
    /// A KJVA ordinal.
    at: u32,
    /// 0 for a mapped verse; otherwise which Bible the unmapped verse is from, counted from 1.
    alone: usize,
    /// The unmapped verse's ordinal in its own Bible.
    own: u32,
}

/// One verse found in one Bible.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Found {
    /// The Bible, by its place among those searched.
    pub bible: usize,
    pub ordinal: u32,
}

/// The numbering the rows are joined and listed in.
pub(crate) fn joined() -> &'static Versification {
    Versification::by_name("KJVA").unwrap_or_else(Versification::kjv)
}

fn key(from: &'static Versification, bible: usize, ordinal: u32) -> Key {
    let to = joined();
    let (book, chapter, verse) = from.decode_ordinal(ordinal);
    let mapped = VerseKey::new(from, book, chapter, verse)
        .and_then(|k| map_verse(&k, to))
        .ok()
        .and_then(|p| {
            // A psalm's title has no verse of its own here: it goes with the first verse.
            p.verses()
                .next()
                .map(|k| to.ordinal(k.book(), k.chapter(), k.verse().max(1)))
        });
    match mapped {
        Some(at) => Key {
            at,
            alone: 0,
            own: 0,
        },
        None => Key {
            at: if to.is_valid(book, chapter, verse) {
                to.ordinal(book, chapter, verse)
            } else {
                u32::MAX
            },
            alone: bible + 1,
            own: ordinal,
        },
    }
}

/// One row of the results.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Row {
    /// The KJVA verse the row stands for. `None` when the verses keep their own numbering: one
    /// Bible was searched, or the mapping cannot place the verse.
    pub at: Option<u32>,
    pub found: Vec<Found>,
}

/// One row a verse, in KJVA order. `found` is the verses of each Bible: its place among those
/// searched, its numbering, and the ordinals.
pub(crate) fn rows<'a>(
    found: impl IntoIterator<Item = (usize, &'static Versification, &'a [u32])>,
) -> Vec<Row> {
    let mut rows: BTreeMap<Key, Vec<Found>> = BTreeMap::new();
    for (bible, v11n, ordinals) in found {
        for &ordinal in ordinals {
            rows.entry(key(v11n, bible, ordinal))
                .or_default()
                .push(Found { bible, ordinal });
        }
    }
    rows.into_iter()
        .map(|(key, found)| Row {
            at: (key.alone == 0).then_some(key.at),
            found,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v11n(name: &str) -> &'static Versification {
        Versification::by_name(name).unwrap()
    }

    #[test]
    fn a_verse_numbered_differently_is_one_row() {
        let (kjv, mt) = (v11n("KJV"), v11n("MT"));
        // Malachi 4:1 is Malachi 3:19 in Hebrew numbering.
        let english = [kjv.ordinal("Mal", 4, 1)];
        let hebrew = [mt.ordinal("Mal", 3, 19)];
        let rows = rows([(0, kjv, &english[..]), (1, mt, &hebrew[..])]);
        assert_eq!(rows.len(), 1, "{rows:?}");
        assert_eq!(rows[0].found.len(), 2);
    }

    #[test]
    fn a_psalm_title_goes_with_the_first_verse() {
        let (kjv, mt) = (v11n("KJV"), v11n("MT"));
        let english = [kjv.ordinal("Ps", 51, 1)];
        // The title is two verses of its own in Hebrew numbering, and the first verse the third.
        let hebrew = [mt.ordinal("Ps", 51, 1), mt.ordinal("Ps", 51, 3)];
        let rows = rows([(0, kjv, &english[..]), (1, mt, &hebrew[..])]);
        assert_eq!(rows.len(), 1, "{rows:?}");
        assert_eq!(rows[0].found.len(), 3);
    }
}
