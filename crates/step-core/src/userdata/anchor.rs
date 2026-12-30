//! Keeping a mark on its verse in every numbering. An item keeps the place it was made on and the
//! verses that place maps to in KJVA, the system all others are mapped through; the KJVA range
//! finds the candidates for a chapter, and each is then mapped from its own place.

use jsword_rs::mapping::map_verse;
use jsword_rs::versification::Versification;
use jsword_rs::VerseKey;

use super::Item;

#[expect(clippy::expect_used, reason = "the system is built into jsword-rs")]
pub(super) fn kjva() -> &'static Versification {
    Versification::by_name("KJVA").expect("KJVA is built in")
}

/// The verses of `target` that a range of `source` verses stands for, as `(book, chapter, verse)`.
/// A psalm title that maps to verse 0 counts as verse 1. A verse with no counterpart adds nothing.
pub(super) fn place(
    source: &'static Versification,
    book: &str,
    chapter: u32,
    (first, last): (u32, u32),
    target: &'static Versification,
) -> Vec<(&'static str, u32, u32)> {
    let mut out = Vec::new();
    for verse in first..=last {
        let Ok(key) = VerseKey::new(source, book, chapter, verse) else {
            continue;
        };
        let Ok(mapped) = map_verse(&key, target) else {
            continue;
        };
        for k in mapped.verses() {
            let at = (k.book(), k.chapter(), k.verse().max(1));
            if k.chapter() > 0 && !out.contains(&at) {
                out.push(at);
            }
        }
    }
    out
}

/// The first and last KJVA ordinal of a range, or `None` when KJVA has no counterpart.
pub(super) fn kjva_range(
    source: &'static Versification,
    book: &str,
    chapter: u32,
    verses: (u32, u32),
) -> Option<(u32, u32)> {
    let hub = kjva();
    let ordinals = place(source, book, chapter, verses, hub)
        .into_iter()
        .map(|(b, c, v)| hub.ordinal(b, c, v));
    ordinals.fold(None, |range, o| {
        let (lo, hi) = range.unwrap_or((o, o));
        Some((lo.min(o), hi.max(o)))
    })
}

/// Where an item stands in `target`. Empty when its numbering is unknown or has no counterpart.
pub(super) fn item_in(
    item: &Item,
    target: &'static Versification,
) -> Vec<(&'static str, u32, u32)> {
    Versification::by_name(&item.v11n).map_or_else(Vec::new, |source| {
        place(
            source,
            &item.book,
            item.chapter,
            (item.verse, item.end_verse),
            target,
        )
    })
}
