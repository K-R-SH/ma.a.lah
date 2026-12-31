//! Passages: normalised sets of verses from one versification.
//!
//! `JSword` has several passage classes (bitwise, ranged, distinct, rocket) with one contract. This is that
//! contract as one type: a sorted list of disjoint, non-adjacent ranges of ordinals.

use crate::error::{Error, Result};
use crate::reference::{
    normalize_reference, parse_list, parse_list_from, parse_readable, pos_of, range_name,
    range_osis_ref, validate, VerseKey,
};
use crate::versification::Versification;

#[derive(Debug, Clone)]
pub struct Passage {
    v11n: &'static Versification,
    /// Sorted, inclusive, and never overlapping or touching.
    ranges: Vec<(u32, u32)>,
}

impl PartialEq for Passage {
    fn eq(&self, other: &Self) -> bool {
        self.v11n.name == other.v11n.name && self.ranges == other.ranges
    }
}
impl Eq for Passage {}

fn same_system(a: &Passage, b: &Passage) -> Result<()> {
    if a.v11n.name != b.v11n.name {
        return Err(Error::NoSuchKey(format!(
            "cannot combine passages of {} and {}; map one first",
            a.v11n.name, b.v11n.name
        )));
    }
    Ok(())
}

impl Passage {
    #[must_use]
    pub fn empty(v11n: &'static Versification) -> Passage {
        Passage {
            v11n,
            ranges: Vec::new(),
        }
    }

    /// Parse a reference list such as `John 3:16-18; Rom 1`. Like `JSword`, a failed first attempt is retried
    /// with run-together numbers separated, and then with spaces read as `;` (OSIS style).
    pub fn parse(v11n: &'static Versification, text: &str) -> Result<Passage> {
        let attempt = |t: &str| parse_list(v11n, t);
        let ranges = attempt(text)
            .or_else(|_| attempt(&normalize_reference(text)))
            .or_else(|_| attempt(&text.replace(' ', ";")))?;
        let mut p = Passage::empty(v11n);
        for (s, e) in ranges {
            p.add_range(s, e);
        }
        Ok(p)
    }

    /// Like [`Passage::parse`] for a reference written inside the text of a verse, as `JSword` reads
    /// it with that verse as the basis: `15` is a verse of its chapter and `8:22` a chapter and
    /// verse of its book.
    pub fn parse_from(
        v11n: &'static Versification,
        text: &str,
        basis: &VerseKey,
    ) -> Result<Passage> {
        let attempt = |t: &str| parse_list_from(v11n, t, basis.pos());
        let ranges = attempt(text)
            .or_else(|_| attempt(&normalize_reference(text)))
            .or_else(|_| attempt(&text.replace(' ', ";")))?;
        let mut p = Passage::empty(v11n);
        for (s, e) in ranges {
            p.add_range(s, e);
        }
        Ok(p)
    }

    /// The parts of a list that [`Passage::parse_from`] can read, for a list it cannot read as a
    /// whole. After a part with words that cannot be read, a bare number has no book to go by and
    /// is left out too.
    #[must_use]
    pub fn parse_readable_from(
        v11n: &'static Versification,
        text: &str,
        basis: &VerseKey,
    ) -> Passage {
        let mut p = Passage::empty(v11n);
        for (s, e) in parse_readable(v11n, text, basis.pos()) {
            p.add_range(s, e);
        }
        p
    }

    pub fn from_ordinals(
        v11n: &'static Versification,
        ordinals: impl IntoIterator<Item = u32>,
    ) -> Passage {
        let mut p = Passage::empty(v11n);
        for o in ordinals {
            p.add_range(o, o);
        }
        p
    }

    #[must_use]
    pub fn versification(&self) -> &'static Versification {
        self.v11n
    }

    /// Add an inclusive ordinal range, merging with anything it overlaps or touches.
    pub fn add_range(&mut self, start: u32, end: u32) {
        let (mut s, mut e) = (start.min(end), start.max(end));
        let mut out = Vec::with_capacity(self.ranges.len() + 1);
        let mut placed = false;
        for &(rs, re) in &self.ranges {
            if re + 1 < s {
                out.push((rs, re));
            } else if e + 1 < rs {
                if !placed {
                    out.push((s, e));
                    placed = true;
                }
                out.push((rs, re));
            } else {
                s = s.min(rs);
                e = e.max(re);
            }
        }
        if !placed {
            out.push((s, e));
        }
        self.ranges = out;
    }

    pub fn add(&mut self, key: &VerseKey) -> Result<()> {
        if key.versification().name != self.v11n.name {
            return Err(Error::NoSuchKey(format!(
                "cannot add a {} key to a {} passage",
                key.versification().name,
                self.v11n.name
            )));
        }
        self.add_range(key.ordinal(), key.ordinal());
        Ok(())
    }

    #[must_use]
    pub fn contains(&self, key: &VerseKey) -> bool {
        key.versification().name == self.v11n.name && self.contains_ordinal(key.ordinal())
    }

    #[must_use]
    pub fn contains_ordinal(&self, ordinal: u32) -> bool {
        self.ranges
            .binary_search_by(|&(s, e)| {
                if ordinal < s {
                    std::cmp::Ordering::Greater
                } else if ordinal > e {
                    std::cmp::Ordering::Less
                } else {
                    std::cmp::Ordering::Equal
                }
            })
            .is_ok()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.ranges.is_empty()
    }

    #[must_use]
    pub fn count_verses(&self) -> u32 {
        self.ranges.iter().map(|(s, e)| e - s + 1).sum()
    }

    /// The ranges as inclusive ordinal pairs, in canonical order.
    #[must_use]
    pub fn ranges(&self) -> &[(u32, u32)] {
        &self.ranges
    }

    /// Verses in canonical order, each once.
    pub fn verses(&self) -> impl Iterator<Item = VerseKey> + '_ {
        let v = self.v11n;
        self.ranges
            .iter()
            .flat_map(|&(s, e)| s..=e)
            .map(move |o| VerseKey::from_ordinal(v, o))
    }

    pub fn union(&self, other: &Passage) -> Result<Passage> {
        same_system(self, other)?;
        let mut p = self.clone();
        for &(s, e) in &other.ranges {
            p.add_range(s, e);
        }
        Ok(p)
    }

    pub fn intersection(&self, other: &Passage) -> Result<Passage> {
        same_system(self, other)?;
        let mut out = Passage::empty(self.v11n);
        let (mut i, mut j) = (0, 0);
        while let (Some(&a), Some(&b)) = (self.ranges.get(i), other.ranges.get(j)) {
            let (s, e) = (a.0.max(b.0), a.1.min(b.1));
            if s <= e {
                out.ranges.push((s, e));
            }
            if a.1 < b.1 {
                i += 1;
            } else {
                j += 1;
            }
        }
        Ok(out)
    }

    pub fn difference(&self, other: &Passage) -> Result<Passage> {
        same_system(self, other)?;
        let mut out = Passage::empty(self.v11n);
        for &(s, e) in &self.ranges {
            let mut cur = s;
            let mut done = false;
            for &(os, oe) in &other.ranges {
                if oe < cur {
                    continue;
                }
                if os > e {
                    break;
                }
                if os > cur {
                    out.ranges.push((cur, os - 1));
                }
                if oe >= e {
                    done = true;
                    break;
                }
                cur = oe + 1;
            }
            if !done {
                out.ranges.push((cur, e));
            }
        }
        Ok(out)
    }

    /// The reference text `JSword` prints (`John 3:16-18, Romans 1`). Empty passage gives empty text.
    #[must_use]
    pub fn name(&self) -> String {
        let mut out = String::new();
        let mut current = None;
        for (n, &(s, e)) in self.ranges.iter().enumerate() {
            let (sp, ep) = (pos_of(self.v11n, s), pos_of(self.v11n, e));
            out.push_str(&range_name(self.v11n, sp, ep, current));
            if n + 1 < self.ranges.len() {
                out.push_str(", ");
            }
            current = Some(sp);
        }
        out
    }

    /// OSIS `osisRef` text (`John.3.16-John.3.18 Rom.1`).
    #[must_use]
    pub fn osis_ref(&self) -> String {
        self.osis_ref_of(&self.ranges)
    }

    /// [`Passage::osis_ref`] as `JSword` writes a reference list it has read, such as a commentary's:
    /// one range across the end of a chapter or book.
    pub(crate) fn joined_osis_ref(&self) -> String {
        self.osis_ref_of(&self.joined())
    }

    fn osis_ref_of(&self, ranges: &[(u32, u32)]) -> String {
        ranges
            .iter()
            .map(|&(s, e)| range_osis_ref(self.v11n, pos_of(self.v11n, s), pos_of(self.v11n, e)))
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// The ranges with neighbours joined: the last verse of a chapter and the first of the next
    /// are neighbours, so only introductions (verse 0) between two ranges do not part them. The
    /// two testaments stay apart.
    fn joined(&self) -> Vec<(u32, u32)> {
        let mut out: Vec<(u32, u32)> = Vec::with_capacity(self.ranges.len());
        for &(s, e) in &self.ranges {
            match out.last_mut() {
                Some((_, end))
                    if self.v11n.testament(*end) == self.v11n.testament(s)
                        && (*end + 1..s).all(|o| pos_of(self.v11n, o).verse == 0) =>
                {
                    *end = e;
                }
                _ => out.push((s, e)),
            }
        }
        out
    }
}

impl std::fmt::Display for Passage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.name())
    }
}

/// Check a reference exists (used by callers that build keys by hand).
pub fn check(v11n: &Versification, book: &str, chapter: u32, verse: u32) -> Result<()> {
    validate(v11n, Some(book), chapter, verse)
}
