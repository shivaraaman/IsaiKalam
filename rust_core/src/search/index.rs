//! The search index and its ranking (described in the [module docs](super)).

use crate::models::{Track, TrackId};

use super::phonetic::phonetic_key;
use super::translit::normalize;

/// Points added for matching the spelling; phonetic matches get the tier points only.
const SPELLING_POINTS: u32 = 400;
/// Most points closeness can add inside a tier.
const CLOSENESS_MAX: usize = 29;

/// The track field a [`SearchHit`] matched in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MatchField {
    /// The track title.
    Title,
    /// The artist.
    Artist,
    /// The album.
    Album,
}

impl MatchField {
    /// Points added inside a tier, so a title beats an artist beats an album.
    fn bonus(self) -> u32 {
        match self {
            MatchField::Title => 60,
            MatchField::Artist => 30,
            MatchField::Album => 0,
        }
    }
}

/// One search result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchHit {
    /// Id of the matching track.
    pub track_id: TrackId,
    /// Relevance, higher is better; the scale is in the [module docs](super).
    pub score: u32,
    /// The field that matched best.
    pub field: MatchField,
}

/// How a needle sits in a field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tier {
    Exact,
    Prefix,
    WordPrefix,
    Substring,
}

impl Tier {
    fn points(self) -> u32 {
        match self {
            Tier::Exact => 400,
            Tier::Prefix => 300,
            Tier::WordPrefix => 200,
            Tier::Substring => 100,
        }
    }
}

/// Text in both searchable forms.
#[derive(Debug, Clone)]
struct Forms {
    /// Lowercase, transliterated, whitespace collapsed.
    spelled: String,
    /// The [`phonetic_key`].
    key: String,
}

impl Forms {
    fn new(text: &str) -> Self {
        Self {
            spelled: normalize(text),
            key: phonetic_key(text),
        }
    }
}

/// One indexed track.
#[derive(Debug, Clone)]
struct Entry {
    track_id: TrackId,
    /// Lowercase title: the first tie-breaker.
    sort_title: String,
    /// Title, artist and album, when present and not blank.
    fields: Vec<(MatchField, Forms)>,
}

impl Entry {
    fn new(track: &Track) -> Self {
        let sources = [
            (MatchField::Title, Some(track.title.as_str())),
            (MatchField::Artist, track.artist.as_deref()),
            (MatchField::Album, track.album.as_deref()),
        ];
        let fields = sources
            .into_iter()
            .filter_map(|(field, text)| Some((field, Forms::new(text?))))
            .filter(|(_, forms)| !forms.spelled.is_empty())
            .collect();
        Self {
            track_id: track.id.clone(),
            sort_title: track.title.to_lowercase(),
            fields,
        }
    }
}

/// A parsed query.
#[derive(Debug)]
struct Query {
    /// The whole query as one phrase.
    phrase: Forms,
    /// The words that hold a letter or digit; each must match some field.
    words: Vec<Forms>,
}

impl Query {
    /// `None` when the query has no letter or digit (empty, blank or symbols only).
    fn parse(query: &str) -> Option<Self> {
        let phrase = Forms::new(query);
        let words: Vec<Forms> = phrase
            .spelled
            .split(' ')
            .filter(|word| word.chars().any(char::is_alphanumeric))
            .map(Forms::new)
            .collect();
        if words.is_empty() {
            return None;
        }
        Some(Self { phrase, words })
    }

    /// Score and best field of `entry`, or `None` when it does not match.
    fn score(&self, entry: &Entry) -> Option<(u32, MatchField)> {
        let phrase = best_field(entry, &self.phrase);
        if matches!(self.words.as_slice(), [word] if word.spelled == self.phrase.spelled) {
            return phrase;
        }
        better(phrase, all_words(entry, &self.words))
    }
}

/// A precomputed search index over a list of tracks.
///
/// Building it transliterates and keys every title, artist and album once, so
/// each [`search`](SearchIndex::search) only compares strings. Rebuild it when the
/// library changes. Ranking is described in the [module docs](super).
#[derive(Debug, Clone, Default)]
pub struct SearchIndex {
    entries: Vec<Entry>,
}

impl SearchIndex {
    /// Indexes `tracks`: the spelling (lowercase, transliterated) and the phonetic
    /// key of each title, artist and album.
    pub fn new(tracks: &[Track]) -> Self {
        Self {
            entries: tracks.iter().map(Entry::new).collect(),
        }
    }

    /// Number of indexed tracks.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// True when no tracks are indexed.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The best `limit` hits for `query`: highest score first, then title
    /// (case-insensitive), then track id. An empty or blank query gives no hits.
    pub fn search(&self, query: &str, limit: usize) -> Vec<SearchHit> {
        if limit == 0 {
            return Vec::new();
        }
        let Some(query) = Query::parse(query) else {
            return Vec::new();
        };
        let mut hits: Vec<(&Entry, u32, MatchField)> = self
            .entries
            .iter()
            .filter_map(|entry| {
                query
                    .score(entry)
                    .map(|(score, field)| (entry, score, field))
            })
            .collect();
        hits.sort_by(|a, b| {
            b.1.cmp(&a.1)
                .then_with(|| a.0.sort_title.cmp(&b.0.sort_title))
                .then_with(|| a.0.track_id.cmp(&b.0.track_id))
        });
        hits.into_iter()
            .take(limit)
            .map(|(entry, score, field)| SearchHit {
                track_id: entry.track_id.clone(),
                score,
                field,
            })
            .collect()
    }
}

/// One-shot search over `tracks`; builds a [`SearchIndex`] and queries it once.
/// Keep a `SearchIndex` instead when searching the same tracks repeatedly.
pub fn search(tracks: &[Track], query: &str, limit: usize) -> Vec<SearchHit> {
    if limit == 0 || Query::parse(query).is_none() {
        return Vec::new();
    }
    SearchIndex::new(tracks).search(query, limit)
}

/// The best-scoring field of `entry` for `needle`.
fn best_field(entry: &Entry, needle: &Forms) -> Option<(u32, MatchField)> {
    entry.fields.iter().fold(None, |best, (field, forms)| {
        let hit = field_points(forms, needle).map(|points| (points + field.bonus(), *field));
        better(best, hit)
    })
}

/// Every word must match some field; the score is the mean of the words' best scores
/// and the field is the best single word's.
fn all_words(entry: &Entry, words: &[Forms]) -> Option<(u32, MatchField)> {
    let mut total: u64 = 0;
    let mut best = None;
    for word in words {
        let hit = best_field(entry, word)?;
        total += u64::from(hit.0);
        best = better(best, Some(hit));
    }
    let (_, field) = best?;
    let count = u64::try_from(words.len()).ok()?.max(1);
    let mean = u32::try_from(total / count).unwrap_or(u32::MAX);
    Some((mean, field))
}

/// The higher-scoring of two optional hits; `a` on a tie.
fn better(a: Option<(u32, MatchField)>, b: Option<(u32, MatchField)>) -> Option<(u32, MatchField)> {
    match (a, b) {
        (Some(x), Some(y)) => Some(if y.0 > x.0 { y } else { x }),
        (x, None) => x,
        (None, y) => y,
    }
}

/// Points for `needle` in one field (without the field bonus): spelling first,
/// then the phonetic key.
fn field_points(field: &Forms, needle: &Forms) -> Option<u32> {
    if let Some(tier) = match_tier(&field.spelled, &needle.spelled) {
        return Some(SPELLING_POINTS + tier.points() + closeness(&needle.spelled, &field.spelled));
    }
    let tier = match_tier(&field.key, &needle.key)?;
    Some(tier.points() + closeness(&needle.key, &field.key))
}

fn match_tier(haystack: &str, needle: &str) -> Option<Tier> {
    if needle.is_empty() || !haystack.contains(needle) {
        None
    } else if haystack == needle {
        Some(Tier::Exact)
    } else if haystack.starts_with(needle) {
        Some(Tier::Prefix)
    } else if starts_a_later_word(haystack, needle) {
        Some(Tier::WordPrefix)
    } else {
        Some(Tier::Substring)
    }
}

/// True when `needle` occurs right after a character that is not a letter or digit.
fn starts_a_later_word(haystack: &str, needle: &str) -> bool {
    let mut prev_is_word_char = true;
    for (i, c) in haystack.char_indices() {
        if !prev_is_word_char
            && haystack
                .get(i..)
                .is_some_and(|rest| rest.starts_with(needle))
        {
            return true;
        }
        prev_is_word_char = c.is_alphanumeric();
    }
    false
}

/// 0..=29: how much of the field the needle covers.
fn closeness(needle: &str, field: &str) -> u32 {
    let needle_len = needle.chars().count();
    let field_len = field.chars().count().max(1);
    let share = (needle_len.saturating_mul(CLOSENESS_MAX) / field_len).min(CLOSENESS_MAX);
    u32::try_from(share).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn track(id: &str, title: &str) -> Track {
        Track::new(id, format!("content://media/{id}"), title)
    }

    fn library() -> Vec<Track> {
        vec![
            track("rain", "மழை").with_artist("Test Artist"),
            track("jasmine", "மல்லி"),
            track("breeze", "தென்றல்"),
            track("moon", "நிலா"),
            track("hello", "வணக்கம்"),
            track("love", "காதல்"),
            track("sea", "கடல்"),
            track("rain-latin", "Mazhai Varum"),
            track("ny", "New York")
                .with_artist("Night Owls")
                .with_album("City Lights"),
            track("raga", "Morning Raga")
                .with_artist("A.R. Rahman")
                .with_album("Roja"),
        ]
    }

    fn find(query: &str) -> Vec<SearchHit> {
        search(&library(), query, 50)
    }

    fn ids(hits: &[SearchHit]) -> Vec<&str> {
        hits.iter().map(|hit| hit.track_id.as_str()).collect()
    }

    fn first_id(query: &str) -> Option<String> {
        find(query).first().map(|hit| hit.track_id.clone())
    }

    #[test]
    fn mazhai_spellings_find_the_tamil_title() {
        for query in ["mazhai", "mazai", "malai", "Mazhai", "MAZAI"] {
            assert_eq!(first_id(query).as_deref(), Some("rain"), "{query}");
        }
    }

    #[test]
    fn malli_finds_the_tamil_title() {
        let hits = find("malli");
        assert_eq!(ids(&hits), ["jasmine"]);
        assert_eq!(hits[0].field, MatchField::Title);
    }

    #[test]
    fn thendral_spellings_find_the_tamil_title() {
        for query in ["thendral", "tendral", "thenral"] {
            assert_eq!(first_id(query).as_deref(), Some("breeze"), "{query}");
        }
    }

    #[test]
    fn nila_finds_the_tamil_title() {
        assert_eq!(first_id("nila").as_deref(), Some("moon"));
    }

    #[test]
    fn vanakkam_spellings_find_the_tamil_title() {
        for query in ["vanakkam", "wanakkam"] {
            assert_eq!(first_id(query).as_deref(), Some("hello"), "{query}");
        }
    }

    #[test]
    fn kaadhal_spellings_find_the_tamil_title() {
        for query in ["kaadhal", "kathal", "kaathal"] {
            assert!(ids(&find(query)).contains(&"love"), "{query}");
        }
        assert_eq!(first_id("kaathal").as_deref(), Some("love"));
        assert_eq!(first_id("kadal").as_deref(), Some("sea"));
    }

    #[test]
    fn tamil_query_finds_latin_title() {
        let hits = find("மழை");
        assert_eq!(ids(&hits), ["rain", "rain-latin"]);
        assert!(ids(&find("மழை வரும்")).contains(&"rain-latin"));
        let latin = [track("1", "Thendral Vanthu")];
        assert_eq!(ids(&search(&latin, "தென்றல்", 10)), ["1"]);
    }

    #[test]
    fn english_word_inside_a_title() {
        let hits = find("york");
        assert_eq!(ids(&hits), ["ny"]);
        assert_eq!(hits[0].field, MatchField::Title);
    }

    #[test]
    fn search_is_case_insensitive() {
        let upper = find("NEW YORK");
        let lower = find("new york");
        assert_eq!(upper, lower);
        assert_eq!(ids(&upper), ["ny"]);
    }

    #[test]
    fn artist_only_and_album_only_matches() {
        let artist = find("rahman");
        assert_eq!(ids(&artist), ["raga"]);
        assert_eq!(artist[0].field, MatchField::Artist);

        let album = find("roja");
        assert_eq!(ids(&album), ["raga"]);
        assert_eq!(album[0].field, MatchField::Album);

        let owls = find("owls");
        assert_eq!(ids(&owls), ["ny"]);
        assert_eq!(owls[0].field, MatchField::Artist);
    }

    #[test]
    fn exact_beats_prefix_beats_word_prefix_beats_substring_beats_phonetic() {
        let tracks = [
            track("phonetic", "Lowe"),
            track("substring", "Gloves"),
            track("word-prefix", "My Love"),
            track("prefix", "Love Story"),
            track("exact", "Love"),
        ];
        let hits = search(&tracks, "love", 10);
        assert_eq!(
            ids(&hits),
            ["exact", "prefix", "word-prefix", "substring", "phonetic"]
        );
        assert!(hits.windows(2).all(|pair| pair[0].score > pair[1].score));
    }

    #[test]
    fn title_beats_artist_beats_album_in_the_same_tier() {
        let tracks = [
            track("by-album", "Aaa").with_album("Nila"),
            track("by-artist", "Bbb").with_artist("Nila"),
            track("by-title", "Nila"),
        ];
        let hits = search(&tracks, "nila", 10);
        assert_eq!(ids(&hits), ["by-title", "by-artist", "by-album"]);
        let fields: Vec<MatchField> = hits.iter().map(|hit| hit.field).collect();
        assert_eq!(
            fields,
            [MatchField::Title, MatchField::Artist, MatchField::Album]
        );
    }

    #[test]
    fn every_word_of_a_multi_word_query_must_match() {
        let tracks = [
            track("both", "Mazhai").with_artist("A.R. Rahman"),
            track("title-only", "Mazhai").with_artist("Other Singer"),
            track("artist-only", "Roja Theme").with_artist("A.R. Rahman"),
        ];
        assert_eq!(ids(&search(&tracks, "mazhai rahman", 10)), ["both"]);
        assert_eq!(ids(&search(&tracks, "rahman mazhai", 10)), ["both"]);
        assert_eq!(ids(&search(&tracks, "roja rahman", 10)), ["artist-only"]);
        assert!(search(&tracks, "mazhai roja", 10).is_empty());
        assert_eq!(ids(&search(&tracks, "mazhai", 10)), ["both", "title-only"]);
    }

    #[test]
    fn whole_phrase_ranks_first() {
        let hits = find("mazhai varum");
        assert_eq!(ids(&hits), ["rain-latin"]);
        let tracks = [
            track("split", "Varum Mazhai"),
            track("phrase", "Mazhai Varum"),
        ];
        assert_eq!(
            ids(&search(&tracks, "mazhai varum", 10)),
            ["phrase", "split"]
        );
    }

    #[test]
    fn limit_is_respected() {
        assert!(find("a").len() > 3);
        assert_eq!(search(&library(), "a", 3).len(), 3);
        assert!(search(&library(), "a", 0).is_empty());
        assert_eq!(search(&library(), "a", 3), find("a")[..3].to_vec());
    }

    #[test]
    fn empty_query_gives_no_hits() {
        for query in ["", "   ", "\t\n", "?!", " - "] {
            assert!(find(query).is_empty(), "{query:?}");
        }
    }

    #[test]
    fn unmatched_query_gives_no_hits() {
        assert!(find("xyzzy").is_empty());
        assert!(search(&[], "mazhai", 10).is_empty());
    }

    #[test]
    fn ties_are_ordered_by_title_then_id() {
        let tracks = [
            track("b", "Song"),
            track("c", "SONG"),
            track("a", "song"),
            track("2", "Beta Rhythm"),
            track("1", "alfa Rhythm"),
        ];
        let songs = search(&tracks, "song", 10);
        assert_eq!(ids(&songs), ["a", "b", "c"]);
        assert!(songs.iter().all(|hit| hit.score == songs[0].score));

        let rhythms = search(&tracks, "rhythm", 10);
        assert_eq!(ids(&rhythms), ["1", "2"]);
        assert_eq!(rhythms[0].score, rhythms[1].score);

        let mut reversed = tracks.to_vec();
        reversed.reverse();
        for query in ["song", "rhythm", "a"] {
            assert_eq!(
                search(&tracks, query, 10),
                search(&reversed, query, 10),
                "{query}"
            );
        }
    }

    #[test]
    fn index_matches_one_shot_search() {
        let tracks = library();
        let index = SearchIndex::new(&tracks);
        assert_eq!(index.len(), tracks.len());
        assert!(!index.is_empty());
        assert!(SearchIndex::default().is_empty());
        assert!(SearchIndex::new(&[]).search("mazhai", 10).is_empty());
        for query in ["mazai", "மழை", "york", "rahman", "a", ""] {
            assert_eq!(index.search(query, 5), search(&tracks, query, 5), "{query}");
        }
    }

    #[test]
    fn blank_fields_are_ignored() {
        let tracks = [track("blank", "Song").with_artist("  ").with_album("")];
        let hits = search(&tracks, "song", 10);
        assert_eq!(ids(&hits), ["blank"]);
        assert_eq!(hits[0].field, MatchField::Title);
    }
}
