//! Phonetic keys: different Latin spellings of one Tamil word fold to one key.

use super::translit::transliterate;

/// Spelling folds, tried in this order at each position (longer patterns first).
const FOLDS: &[(&str, &str)] = &[
    // ன்ற written as ndr, nr, ntr or with an h: thendral, thenral, thentral.
    ("ndhr", "nr"),
    ("nthr", "nr"),
    ("ndr", "nr"),
    ("ntr", "nr"),
    ("tch", "s"),
    ("zh", "l"),
    ("th", "t"),
    ("dh", "t"),
    ("ph", "p"),
    ("bh", "p"),
    ("gh", "k"),
    ("kh", "k"),
    ("ch", "s"),
    ("sh", "s"),
    ("aa", "a"),
    ("ee", "i"),
    ("ii", "i"),
    ("oo", "u"),
    ("uu", "u"),
    ("ae", "e"),
    ("z", "l"),
    ("d", "t"),
    ("b", "p"),
    ("g", "k"),
    ("w", "v"),
];

/// Phonetic key of `input`: different spellings of one Tamil word give the same key.
///
/// The input is [transliterated](super::transliterate) (so Tamil script and Latin
/// spellings meet) and lowercased, then each word is folded:
///
/// - `zh`/`z` → `l`, `th`/`dh`/`d` → `t`, `ph`/`bh`/`b` → `p`, `gh`/`kh`/`g` → `k`,
///   `ch`/`sh`/`tch` → `s`, `w` → `v`;
/// - `aa` → `a`, `ee`/`ii` → `i`, `oo`/`uu` → `u`, `ae` → `e`;
/// - `ndr`/`ntr` (and `ndhr`/`nthr`) → `nr`, so ன்ற spelled any way meets;
/// - then doubled letters collapse (`kk` → `k`, `ll` → `l`); digits are kept as they are.
///
/// Words are separated by single spaces. Whitespace and punctuation such as
/// `-`, `_`, `/`, `,`, `(`, `&` separate words; apostrophes and periods are dropped
/// without splitting ("A.R." → `ar`, "Don't" → `tont`), as are other symbols.
///
/// ```
/// use rust_core::search::phonetic_key;
///
/// assert_eq!(phonetic_key("மழை"), "malai");
/// assert_eq!(phonetic_key("Mazai"), "malai");
/// assert_eq!(phonetic_key("thendral"), phonetic_key("thenral"));
/// assert_eq!(phonetic_key("Mazhai - Varum!"), "malai varum");
/// ```
pub fn phonetic_key(input: &str) -> String {
    let spelled = transliterate(input);
    let mut key = String::with_capacity(spelled.len());
    let mut word = String::new();
    for c in spelled.chars() {
        if c.is_alphanumeric() {
            word.extend(c.to_lowercase());
        } else if is_word_separator(c) {
            push_word(&mut key, &word);
            word.clear();
        }
        // Anything else (apostrophes, periods, marks, symbols) is dropped.
    }
    push_word(&mut key, &word);
    key
}

fn is_word_separator(c: char) -> bool {
    c.is_whitespace()
        || (c.is_ascii_punctuation() && !matches!(c, '.' | '\'' | '`'))
        || matches!(c, '\u{2010}'..='\u{2015}' | '\u{2022}')
}

/// Folds `word` and appends it to `key`, after a space when `key` is not empty.
fn push_word(key: &mut String, word: &str) {
    if word.is_empty() {
        return;
    }
    if !key.is_empty() {
        key.push(' ');
    }
    let mut folded = String::with_capacity(word.len());
    let mut rest = word;
    while !rest.is_empty() {
        let fold = FOLDS
            .iter()
            .find_map(|&(from, to)| rest.strip_prefix(from).map(|after| (after, to)));
        if let Some((after, to)) = fold {
            folded.push_str(to);
            rest = after;
        } else {
            let mut chars = rest.chars();
            if let Some(c) = chars.next() {
                folded.push(c);
            }
            rest = chars.as_str();
        }
    }
    let mut last = None;
    for c in folded.chars() {
        if c.is_alphabetic() && last == Some(c) {
            continue;
        }
        key.push(c);
        last = Some(c);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spellings_of_one_word_meet() {
        let groups: [&[&str]; 6] = [
            &["மழை", "mazhai", "mazai", "malai", "Mazhai"],
            &["மல்லி", "malli", "mali"],
            &["தென்றல்", "thendral", "tendral", "thenral", "thentral"],
            &["நிலா", "nilaa", "nila"],
            &["வணக்கம்", "vanakkam", "wanakkam", "vanakam"],
            &["காதல்", "kaadhal", "kathal", "kaathal", "kadhal"],
        ];
        for group in groups {
            let expected = phonetic_key(group[0]);
            for spelling in group {
                assert_eq!(phonetic_key(spelling), expected, "{spelling}");
            }
        }
    }

    #[test]
    fn known_keys() {
        assert_eq!(phonetic_key("மழை"), "malai");
        assert_eq!(phonetic_key("தென்றல்"), "tenral");
        assert_eq!(phonetic_key("வணக்கம்"), "vanakam");
        assert_eq!(phonetic_key("காதல்"), "katal");
        assert_eq!(
            phonetic_key("Bhaavam Ghatam Phone Show"),
            "pavam katam pone sov"
        );
        assert_eq!(phonetic_key("Kaatchi"), "kasi");
        assert_eq!(phonetic_key("Leaf Aeroplane"), "leaf eroplane");
    }

    #[test]
    fn keeps_word_boundaries_and_drops_punctuation() {
        assert_eq!(phonetic_key("  Mazhai   Varum! "), "malai varum");
        assert_eq!(phonetic_key("A.R. Rahman"), "ar rahman");
        assert_eq!(phonetic_key("Don’t Stop"), "tont stop");
        assert_eq!(phonetic_key("rock-n-roll"), "rock n rol");
        assert_eq!(phonetic_key("track_01 (live)"), "track 01 live");
        assert_eq!(phonetic_key("மழை வரும்"), "malai varum");
    }

    #[test]
    fn digits_are_not_collapsed() {
        assert_eq!(phonetic_key("2001"), "2001");
        assert_eq!(phonetic_key("௨௦௦௧"), "2001");
    }

    #[test]
    fn empty_and_symbol_only_input() {
        assert_eq!(phonetic_key(""), "");
        assert_eq!(phonetic_key("   "), "");
        assert_eq!(phonetic_key("?! -"), "");
    }
}
