//! One Bible's index on disk: `<indexes>/<module>/<digest>-v<N>/`. A directory is finished when it
//! holds `built.json`, which is written last; it is built under `.tmp` and renamed into place.

use crate::cleanup;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use jsword_rs::sword::Module;
use serde::{Deserialize, Serialize};
use tantivy::schema::{
    Field, IndexRecordOption, Schema, TextFieldIndexing, TextOptions, FAST, STORED, STRING,
};
use tantivy::tokenizer::{TextAnalyzer, WhitespaceTokenizer};
use tantivy::{doc, Index, TantivyDocument};

use super::stem::Stemming;
use super::text::{headings, verse_text};
use super::tokens::{tokens, FoldTokenizer};
use crate::error::{Error, ErrorCode, Result};
use crate::reading::read_err;
use crate::study::augmented;

/// Bumped when the schema, the tokenizer or [`verse_text`] changes, so old indexes are rebuilt.
const VERSION: u32 = 4;
const TOKENIZER: &str = "fold";
/// The stems arrive already cut into words.
const STEMS: &str = "stems";
/// Not `meta.json`: Tantivy keeps its own file of that name.
const META: &str = "built.json";
/// The smallest memory budget Tantivy accepts for its one writing thread, with room to spare.
const WRITER_BYTES: usize = 30_000_000;

#[derive(Debug, Clone, Copy)]
pub(crate) struct Fields {
    pub ord: Field,
    pub text: Field,
    pub strongs: Field,
    /// The stems of the words; empty where the language has no stemmer.
    pub stem: Field,
    /// The headings of the verse as written, which no other mode searches.
    pub heading: Field,
    /// The words of those headings, as [`heading_terms`] gives them.
    pub heading_terms: Field,
}

pub(super) fn schema() -> (Schema, Fields) {
    let mut b = Schema::builder();
    let ord = b.add_u64_field("ord", FAST | STORED);
    let text = b.add_text_field(
        "text",
        TextOptions::default().set_indexing_options(
            TextFieldIndexing::default()
                .set_tokenizer(TOKENIZER)
                .set_index_option(IndexRecordOption::WithFreqsAndPositions),
        ),
    );
    let strongs = b.add_text_field("strongs", STRING);
    let stem = b.add_text_field(
        "stem",
        TextOptions::default().set_indexing_options(
            TextFieldIndexing::default()
                .set_tokenizer(STEMS)
                .set_index_option(IndexRecordOption::WithFreqs),
        ),
    );
    let heading = b.add_text_field("heading", STORED);
    let heading_terms = b.add_text_field(
        "heading_terms",
        TextOptions::default().set_indexing_options(
            TextFieldIndexing::default()
                .set_tokenizer(STEMS)
                .set_index_option(IndexRecordOption::Basic),
        ),
    );
    let fields = Fields {
        ord,
        text,
        strongs,
        stem,
        heading,
        heading_terms,
    };
    (b.build(), fields)
}

/// The words a heading is found by: stems where the language has a stemmer.
pub(crate) fn heading_terms(heading: &str, stemming: Option<&Stemming>) -> Vec<String> {
    tokens(heading)
        .into_iter()
        .filter_map(|w| match stemming {
            Some(stemming) => Some(stemming.stem(heading.get(w.start..w.end)?)),
            None => Some(w.folded),
        })
        .collect()
}

/// What a heading is indexed under: its words, and their stems where there are any.
pub(crate) fn indexed_terms(heading: &str, stemming: Option<&Stemming>) -> Vec<String> {
    let mut terms = heading_terms(heading, None);
    if stemming.is_some() {
        terms.extend(heading_terms(heading, stemming));
    }
    terms
}

/// What is known of a finished index without opening it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Meta {
    pub verses: u32,
    pub verses_with_strongs: u32,
    pub words_with_strongs: u32,
    pub digest: String,
    /// The `Lang` the words were stemmed for, when it has a stemmer.
    #[serde(default)]
    pub language: Option<String>,
}

pub(crate) fn dir_name(digest: &str) -> String {
    format!("{}-v{VERSION}", digest.get(..16).unwrap_or(digest))
}

/// The finished index in `dir`, if there is one.
pub(crate) fn meta(dir: &Path) -> Option<Meta> {
    serde_json::from_slice(&std::fs::read(dir.join(META)).ok()?).ok()
}

pub(crate) fn failed(e: impl std::fmt::Display) -> Error {
    Error::new(
        ErrorCode::IndexFailed,
        format!("The search index failed: {e}."),
    )
}

pub(super) fn register(index: &Index) {
    index.tokenizers().register(
        TOKENIZER,
        TextAnalyzer::builder(FoldTokenizer::default()).build(),
    );
    index.tokenizers().register(
        STEMS,
        TextAnalyzer::builder(WhitespaceTokenizer::default()).build(),
    );
}

pub(crate) fn open(dir: &Path) -> Result<(Index, Fields)> {
    let index = Index::open_in_dir(dir).map_err(failed)?;
    register(&index);
    let (_, fields) = schema();
    Ok((index, fields))
}

pub(crate) enum Built {
    Done,
    Cancelled,
}

/// Index every verse of `module` (verse numbers 1 and up: the headings at verse 0 are not verses)
/// into `target`. `progress` is told the verses done and the total.
pub(crate) fn build(
    module: &Module,
    target: &Path,
    digest: &str,
    language: &str,
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(u32, u32),
) -> Result<Built> {
    let mut tmp: PathBuf = target.to_path_buf();
    tmp.set_extension("tmp");
    let io = |what: &str, e| Error::io(what, e);
    if tmp.exists() {
        std::fs::remove_dir_all(&tmp).map_err(|e| io("clear a half-built index", e))?;
    }
    std::fs::create_dir_all(&tmp).map_err(|e| io("create the index folder", e))?;
    let done = write(module, &tmp, digest, language, cancel, progress);
    if !matches!(done, Ok(Built::Done)) {
        cleanup::report("remove a folder", std::fs::remove_dir_all(&tmp));
        return done;
    }
    if target.exists() {
        std::fs::remove_dir_all(target).map_err(|e| io("replace the index", e))?;
    }
    std::fs::rename(&tmp, target).map_err(|e| io("move the index into place", e))?;
    done
}

fn write(
    module: &Module,
    dir: &Path,
    digest: &str,
    language: &str,
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(u32, u32),
) -> Result<Built> {
    let v11n = module.versification();
    let ordinals: Vec<u32> = module
        .entry_ordinals()
        .map_err(|e| read_err(module.id(), e))?
        .into_iter()
        .filter(|&o| v11n.decode_ordinal(o).2 > 0)
        .collect();
    let total = u32::try_from(ordinals.len()).unwrap_or(u32::MAX);
    let (schema, f) = schema();
    let index = Index::create_in_dir(dir, schema).map_err(failed)?;
    register(&index);
    let mut writer = index
        .writer_with_num_threads::<TantivyDocument>(1, WRITER_BYTES)
        .map_err(failed)?;
    let mut meta = Meta {
        verses: 0,
        verses_with_strongs: 0,
        words_with_strongs: 0,
        digest: digest.to_owned(),
        language: None,
    };
    let stemming = Stemming::for_language(language);
    if stemming.is_some() {
        meta.language = Some(language.to_owned());
    }
    for (done, &ordinal) in (0u32..).zip(&ordinals) {
        if cancel.load(Ordering::Relaxed) {
            return Ok(Built::Cancelled);
        }
        progress(done, total);
        let mut parsed = module
            .read_ordinal_doc(ordinal)
            .map_err(|e| read_err(module.id(), e))?;
        augmented::apply(&mut parsed, v11n, ordinal);
        let verse = verse_text(&parsed);
        if verse.text.trim().is_empty() {
            continue;
        }
        let mut document = doc!(f.ord => u64::from(ordinal), f.text => verse.text.as_str());
        if let Some(stemming) = &stemming {
            document.add_text(f.stem, stemming.stems(&verse.text));
        }
        for heading in headings(&parsed) {
            let terms = indexed_terms(&heading, stemming.as_ref()).join(" ");
            document.add_text(f.heading_terms, terms);
            document.add_text(f.heading, heading);
        }
        for (_, numbers) in &verse.tagged {
            meta.words_with_strongs += 1;
            for n in numbers {
                // an extended number is found with and without its letter
                document.add_text(f.strongs, n.entry().to_string());
                if n.suffix.is_some() {
                    document.add_text(f.strongs, n.to_string());
                }
            }
        }
        meta.verses += 1;
        meta.verses_with_strongs += u32::from(!verse.tagged.is_empty());
        writer.add_document(document).map_err(failed)?;
    }
    writer.commit().map_err(failed)?;
    writer.wait_merging_threads().map_err(failed)?;
    let json = serde_json::to_vec(&meta).map_err(failed)?;
    std::fs::write(dir.join(META), json).map_err(|e| Error::io("write the index's notes", e))?;
    progress(total, total);
    Ok(Built::Done)
}
