//! Tamil-aware search over the track library.
//!
//! Tamil song names reach the library in Tamil script ("மழை") or in one of many
//! Latin spellings ("Mazhai", "Mazai"), and people type them either way. Search
//! meets them in three layers:
//!
//! 1. [`transliterate`] turns Tamil script into the everyday Latin spelling
//!    (மழை → `mazhai`, தென்றல் → `thendral`) and lowercases everything else, so a
//!    Tamil query finds a Latin title and a Latin query finds a Tamil title.
//! 2. [`phonetic_key`] folds spelling variants of one word together (`zh`/`z` → `l`,
//!    `th`/`dh`/`d` → `t`, `w` → `v`, long vowels → short, doubled letters
//!    collapse, `ndr`/`ntr` → `nr`, ...): `mazhai`, `mazai` and `malai` all become
//!    `malai`; `thendral`, `tendral` and `thenral` all become `tenral`.
//! 3. [`SearchIndex`] keeps both forms of every title, artist and album and ranks
//!    the matches; [`search`] is the one-shot version for a plain track slice.
//!
//! # Ranking
//!
//! Every title, artist and album is kept in two forms: its *spelling* (lowercase,
//! Tamil transliterated, whitespace collapsed) and its [`phonetic_key`]. A query is
//! compared with the spelling first and with the phonetic key only when the
//! spelling does not match. Each comparison lands in one tier:
//!
//! | tier                                  | spelling | phonetic key |
//! |---------------------------------------|---------:|-------------:|
//! | exact: the whole field                |      800 |          400 |
//! | prefix: the start of the field        |      700 |          300 |
//! | word prefix: the start of a later word|      600 |          200 |
//! | substring: anywhere else              |      500 |          100 |
//!
//! Inside a tier the field adds a bonus (title +60, artist +30, album +0) and
//! *closeness* adds 0 to 29 points: the share of the field the query covers, so a
//! short title that starts with the query ranks above a long one. The bands never
//! overlap, which gives a strict order: any spelling match beats any phonetic
//! match, a better tier beats a worse tier, and within one tier a title beats an
//! artist beats an album. A track scores its best field, and
//! [`SearchHit::field`] names that field.
//!
//! A query of several words is first tried as one phrase. A track also qualifies
//! when *every* word (ignoring words with no letter or digit, such as `&`) matches
//! some field, title, artist or album; it then scores the mean of the words' best
//! scores. The better of the two counts. A track with neither is not a hit, so
//! "mazhai rahman" finds the song "Mazhai" by "A.R. Rahman" and nothing else.
//!
//! Hits are sorted by score (highest first), then by title (case-insensitive),
//! then by track id, so equal scores always come out in the same order. An empty
//! or whitespace-only query, or a `limit` of 0, gives no hits.
//!
//! ```
//! use rust_core::search::{search, MatchField};
//! use rust_core::Track;
//!
//! let tracks = vec![
//!     Track::new("1", "content://media/1", "மழை"),
//!     Track::new("2", "content://media/2", "Mazhai Varum"),
//! ];
//! let hits = search(&tracks, "mazai", 10);
//! assert_eq!(hits.len(), 2);
//! assert_eq!(hits[0].field, MatchField::Title);
//! ```

mod index;
mod phonetic;
mod translit;

pub use index::{search, MatchField, SearchHit, SearchIndex};
pub use phonetic::phonetic_key;
pub use translit::transliterate;
