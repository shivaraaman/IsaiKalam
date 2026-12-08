//! Tamil script to the everyday Latin spelling people type.

use std::iter::Peekable;
use std::str::Chars;

/// Pulli (virama, ்): the consonant before it has no vowel.
const PULLI: char = '\u{0BCD}';
/// Vowel sign AA (ா); also the second half of the two-part signs ொ and ோ.
const SIGN_AA: char = '\u{0BBE}';
/// Vowel sign E (ெ); also the first half of the two-part signs ொ and ௌ.
const SIGN_E: char = '\u{0BC6}';
/// Vowel sign EE (ே); also the first half of the two-part sign ோ.
const SIGN_EE: char = '\u{0BC7}';
/// AU length mark (ௗ); the second half of the two-part forms of ௌ and ஔ.
const AU_LENGTH_MARK: char = '\u{0BD7}';
/// Aytham (ஃ).
const AYTHAM: char = '\u{0B83}';
/// Independent vowel O (ஒ); with the AU length mark it spells ஔ.
const LETTER_O: char = '\u{0B92}';

/// Consonants that the spelling rules look at.
const KA: char = '\u{0B95}'; // க
const NGA: char = '\u{0B99}'; // ங
const CA: char = '\u{0B9A}'; // ச
const NYA: char = '\u{0B9E}'; // ஞ
const TTA: char = '\u{0B9F}'; // ட
const NNA: char = '\u{0BA3}'; // ண
const NA: char = '\u{0BA8}'; // ந
const NNNA: char = '\u{0BA9}'; // ன
const PA: char = '\u{0BAA}'; // ப
const MA: char = '\u{0BAE}'; // ம
const RRA: char = '\u{0BB1}'; // ற

/// A Tamil vowel, independent or as a sign on a consonant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Vowel {
    A,
    Aa,
    I,
    Ii,
    U,
    Uu,
    E,
    Ee,
    Ai,
    O,
    Oo,
    Au,
}

impl Vowel {
    fn latin(self) -> &'static str {
        match self {
            Vowel::A => "a",
            Vowel::Aa => "aa",
            Vowel::I => "i",
            Vowel::Ii => "ee",
            Vowel::U => "u",
            Vowel::Uu => "oo",
            Vowel::E | Vowel::Ee => "e",
            Vowel::Ai => "ai",
            Vowel::O | Vowel::Oo => "o",
            Vowel::Au => "au",
        }
    }
}

/// One spelled unit of the input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Unit {
    /// A consonant letter with its vowel; `None` means it carries a pulli.
    Consonant { letter: char, vowel: Option<Vowel> },
    /// An independent vowel letter (or a stray vowel sign).
    Vowel(Vowel),
    /// ஃ: "k", or nothing before ப (ஃப spells "f").
    Aytham,
    /// Tamil digits, numbers and signs with a fixed spelling.
    Fixed(&'static str),
    /// Anything else: lowercased on output.
    Other(char),
}

/// Transliterates Tamil script to lowercase ASCII in the common Tamil-English
/// spelling (not strict ISO 15919), and lowercases everything else.
///
/// - A consonant alone carries "a" (ம → `ma`), with a pulli it is bare (ம் → `m`),
///   with a vowel sign it takes that vowel (மா → `maa`).
/// - Vowels: அ `a`, ஆ `aa`, இ `i`, ஈ `ee`, உ `u`, ஊ `oo`, எ/ஏ `e`, ஐ `ai`, ஒ/ஓ `o`,
///   ஔ `au`; vowel signs alike, also in their two-part (decomposed) forms.
/// - Consonants: க `k`, ங `ng`, ச `s`/`ch`, ஞ `nj`, ட `d`/`t`, ண `n`, த `th`,
///   ந `n`, ப `p`, ம `m`, ய `y`, ர `r`, ல `l`, வ `v`, ழ `zh`, ள `l`, ற `r`, ன `n`;
///   Grantha ஜ `j`, ஷ `sh`, ஸ `s`, ஹ `h`, ஶ `sh` (so க்ஷ is `ksh`).
/// - Clusters: ன்ற `ndr` (தென்றல் → `thendral`), ற்ற `tr` (காற்று → `kaatru`),
///   ங்க `ng` (தங்கம் → `thangam`), ஞ்ச `nj` (நெஞ்சம் → `nenjam`), ப after a nasal
///   `b` (அன்பு → `anbu`), ஃப `f`. ச is `s` at the start of a word and between
///   vowels (இசை → `isai`), `ch` after a consonant (பச்சை → `pachchai`). ட is `t`
///   with a pulli or doubled (பாட்டு → `paattu`), `d` elsewhere (கண்டு → `kandu`).
/// - Tamil digits ௦..௯ become 0..9 (௰ 10, ௱ 100, ௲ 1000), ஃ alone is `k`, ௐ `om`.
/// - Zero-width (non-)joiners inside Tamil words are dropped. Other characters,
///   including Tamil symbols such as ௹, pass through lowercased.
///
/// ```
/// use rust_core::search::transliterate;
///
/// assert_eq!(transliterate("மழை"), "mazhai");
/// assert_eq!(transliterate("தென்றல்"), "thendral");
/// assert_eq!(transliterate("Love மல்லி 2"), "love malli 2");
/// ```
pub fn transliterate(input: &str) -> String {
    render(&parse(input))
}

/// The spelling used for indexing and queries: transliterated, lowercase, with
/// invisible characters removed and whitespace collapsed to single spaces.
pub(super) fn normalize(text: &str) -> String {
    let spelled: String = transliterate(text)
        .chars()
        .filter(|&c| !is_invisible(c))
        .collect();
    spelled.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn is_invisible(c: char) -> bool {
    matches!(
        c,
        '\u{00AD}' | '\u{200B}'..='\u{200D}' | '\u{2060}' | '\u{FEFF}'
    )
}

fn is_tamil(c: char) -> bool {
    ('\u{0B80}'..='\u{0BFF}').contains(&c)
}

fn parse(input: &str) -> Vec<Unit> {
    let mut units = Vec::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    let mut after_tamil = false;
    while let Some(c) = chars.next() {
        let unit = if consonant_latin(c).is_some() {
            Unit::Consonant {
                letter: c,
                vowel: consonant_vowel(&mut chars),
            }
        } else if let Some(vowel) = independent_vowel(c) {
            if c == LETTER_O && chars.peek() == Some(&AU_LENGTH_MARK) {
                chars.next();
                Unit::Vowel(Vowel::Au)
            } else {
                Unit::Vowel(vowel)
            }
        } else if let Some(vowel) = vowel_sign(c) {
            Unit::Vowel(vowel)
        } else if c == AYTHAM {
            Unit::Aytham
        } else if let Some(text) = fixed(c) {
            Unit::Fixed(text)
        } else if after_tamil && matches!(c, '\u{200C}' | '\u{200D}') {
            // Joiners only pick glyph shapes inside a Tamil word; they have no sound.
            continue;
        } else {
            Unit::Other(c)
        };
        after_tamil = is_tamil(c);
        units.push(unit);
    }
    units
}

/// Reads what follows a consonant: a pulli (`None`), a vowel sign, or nothing
/// (the inherent "a").
fn consonant_vowel(chars: &mut Peekable<Chars<'_>>) -> Option<Vowel> {
    let Some(&next) = chars.peek() else {
        return Some(Vowel::A);
    };
    if next == PULLI {
        chars.next();
        return None;
    }
    let Some(vowel) = vowel_sign(next) else {
        return Some(Vowel::A);
    };
    chars.next();
    // Two-part vowel signs (as typed or after NFD normalization).
    let joined = match (next, chars.peek().copied()) {
        (SIGN_E, Some(SIGN_AA)) => Some(Vowel::O),
        (SIGN_EE, Some(SIGN_AA)) => Some(Vowel::Oo),
        (SIGN_E, Some(AU_LENGTH_MARK)) => Some(Vowel::Au),
        _ => None,
    };
    if joined.is_some() {
        chars.next();
    }
    Some(joined.unwrap_or(vowel))
}

fn render(units: &[Unit]) -> String {
    let mut out = String::with_capacity(units.len() * 2);
    for (i, unit) in units.iter().enumerate() {
        let prev = i.checked_sub(1).and_then(|p| units.get(p)).copied();
        let next = units.get(i + 1).copied();
        match *unit {
            Unit::Consonant { letter, vowel } => {
                out.push_str(consonant_spelling(letter, vowel.is_none(), prev, next));
                if let Some(vowel) = vowel {
                    out.push_str(vowel.latin());
                }
            }
            Unit::Vowel(vowel) => out.push_str(vowel.latin()),
            Unit::Aytham => {
                if !matches!(next, Some(Unit::Consonant { letter: PA, .. })) {
                    out.push('k');
                }
            }
            Unit::Fixed(text) => out.push_str(text),
            Unit::Other(c) => out.extend(c.to_lowercase()),
        }
    }
    out
}

/// Spelling of one consonant, given whether it carries a pulli and its neighbours.
fn consonant_spelling(
    letter: char,
    dead: bool,
    prev: Option<Unit>,
    next: Option<Unit>,
) -> &'static str {
    let prev_dead = match prev {
        Some(Unit::Consonant {
            letter,
            vowel: None,
        }) => Some(letter),
        _ => None,
    };
    let next_letter = match next {
        Some(Unit::Consonant { letter, .. }) => Some(letter),
        _ => None,
    };
    match letter {
        // ங்க is "ng" (thangam), ஞ்ச is "nj" (nenjam).
        NGA if dead && next_letter == Some(KA) => "n",
        KA if prev_dead == Some(NGA) => "g",
        NYA if dead && next_letter == Some(CA) => "n",
        CA if prev_dead == Some(NYA) => "j",
        // ச: "s" word-initially and between vowels (isai), "ch" in clusters (pachchai).
        CA if dead || prev_dead.is_some() => "ch",
        // ட: "t" with a pulli or doubled (paattu, kaatchi), else "d" (paadal, kandu).
        TTA if dead || prev_dead == Some(TTA) => "t",
        // ன்ற is "ndr" (thendral), ற்ற is "tr" (kaatru).
        NNNA if dead && next_letter == Some(RRA) => "nd",
        RRA if dead && next_letter == Some(RRA) => "t",
        // ஃப is "f"; ப after a nasal is "b" (anbu, nambikkai).
        PA if prev == Some(Unit::Aytham) => "f",
        PA if matches!(prev_dead, Some(MA | NNNA | NNA | NA)) => "b",
        _ => consonant_latin(letter).unwrap_or(""),
    }
}

/// Default spelling of a consonant letter; `None` when `c` is not one.
fn consonant_latin(c: char) -> Option<&'static str> {
    let latin = match c {
        KA => "k",
        NGA => "ng",
        CA => "s",
        '\u{0B9C}' => "j", // ஜ
        NYA => "nj",
        TTA => "d",
        NNA => "n",
        '\u{0BA4}' => "th", // த
        NA | NNNA => "n",
        PA => "p",
        MA => "m",
        '\u{0BAF}' => "y",               // ய
        '\u{0BB0}' | RRA => "r",         // ர ற
        '\u{0BB2}' | '\u{0BB3}' => "l",  // ல ள
        '\u{0BB4}' => "zh",              // ழ
        '\u{0BB5}' => "v",               // வ
        '\u{0BB6}' | '\u{0BB7}' => "sh", // ஶ ஷ
        '\u{0BB8}' => "s",               // ஸ
        '\u{0BB9}' => "h",               // ஹ
        _ => return None,
    };
    Some(latin)
}

fn independent_vowel(c: char) -> Option<Vowel> {
    let vowel = match c {
        '\u{0B85}' => Vowel::A,  // அ
        '\u{0B86}' => Vowel::Aa, // ஆ
        '\u{0B87}' => Vowel::I,  // இ
        '\u{0B88}' => Vowel::Ii, // ஈ
        '\u{0B89}' => Vowel::U,  // உ
        '\u{0B8A}' => Vowel::Uu, // ஊ
        '\u{0B8E}' => Vowel::E,  // எ
        '\u{0B8F}' => Vowel::Ee, // ஏ
        '\u{0B90}' => Vowel::Ai, // ஐ
        LETTER_O => Vowel::O,    // ஒ
        '\u{0B93}' => Vowel::Oo, // ஓ
        '\u{0B94}' => Vowel::Au, // ஔ
        _ => return None,
    };
    Some(vowel)
}

fn vowel_sign(c: char) -> Option<Vowel> {
    let vowel = match c {
        SIGN_AA => Vowel::Aa,
        '\u{0BBF}' => Vowel::I,
        '\u{0BC0}' => Vowel::Ii,
        '\u{0BC1}' => Vowel::U,
        '\u{0BC2}' => Vowel::Uu,
        SIGN_E => Vowel::E,
        SIGN_EE => Vowel::Ee,
        '\u{0BC8}' => Vowel::Ai,
        '\u{0BCA}' => Vowel::O,
        '\u{0BCB}' => Vowel::Oo,
        '\u{0BCC}' | AU_LENGTH_MARK => Vowel::Au,
        _ => return None,
    };
    Some(vowel)
}

/// Tamil characters with a fixed spelling: digits, numbers, signs, a stray pulli.
fn fixed(c: char) -> Option<&'static str> {
    let text = match c {
        '\u{0B82}' => "m",  // anusvara
        PULLI => "",        // a pulli with no consonant before it
        '\u{0BD0}' => "om", // ௐ
        '\u{0BE6}' => "0",
        '\u{0BE7}' => "1",
        '\u{0BE8}' => "2",
        '\u{0BE9}' => "3",
        '\u{0BEA}' => "4",
        '\u{0BEB}' => "5",
        '\u{0BEC}' => "6",
        '\u{0BED}' => "7",
        '\u{0BEE}' => "8",
        '\u{0BEF}' => "9",
        '\u{0BF0}' => "10",
        '\u{0BF1}' => "100",
        '\u{0BF2}' => "1000",
        _ => return None,
    };
    Some(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spells_the_reference_words() {
        let cases = [
            ("மழை", "mazhai"),
            ("மல்லி", "malli"),
            ("தென்றல்", "thendral"),
            ("நிலா", "nilaa"),
            ("வணக்கம்", "vanakkam"),
            ("இசைக்காலம்", "isaikkaalam"),
            ("காதல்", "kaathal"),
            ("கடல்", "kadal"),
        ];
        for (tamil, latin) in cases {
            assert_eq!(transliterate(tamil), latin, "{tamil}");
        }
    }

    #[test]
    fn independent_vowels() {
        assert_eq!(
            transliterate("அ ஆ இ ஈ உ ஊ எ ஏ ஐ ஒ ஓ ஔ"),
            "a aa i ee u oo e e ai o o au"
        );
    }

    #[test]
    fn consonants_carry_an_inherent_a() {
        assert_eq!(
            transliterate("க ங ச ஞ ட ண த ந ப ம ய ர ல வ ழ ள ற ன"),
            "ka nga sa nja da na tha na pa ma ya ra la va zha la ra na"
        );
    }

    #[test]
    fn pulli_removes_the_vowel() {
        assert_eq!(transliterate("க்"), "k");
        assert_eq!(transliterate("ம்"), "m");
        assert_eq!(transliterate("ல்"), "l");
        assert_eq!(transliterate("ழ்"), "zh");
        // A pulli with nothing to attach to is dropped.
        assert_eq!(transliterate("\u{0BCD}a"), "a");
    }

    #[test]
    fn vowel_signs() {
        assert_eq!(
            transliterate("கா கி கீ கு கூ கெ கே கை கொ கோ கௌ"),
            "kaa ki kee ku koo ke ke kai ko ko kau"
        );
    }

    #[test]
    fn two_part_vowel_signs() {
        assert_eq!(transliterate("க\u{0BC6}\u{0BBE}"), "ko");
        assert_eq!(transliterate("க\u{0BC7}\u{0BBE}"), "ko");
        assert_eq!(transliterate("க\u{0BC6}\u{0BD7}"), "kau");
        assert_eq!(transliterate("\u{0B92}\u{0BD7}"), "au");
        assert_eq!(transliterate("\u{0BBE}"), "aa");
    }

    #[test]
    fn grantha_letters() {
        assert_eq!(transliterate("ஜ ஷ ஸ ஹ ஶ"), "ja sha sa ha sha");
        assert_eq!(transliterate("க்ஷ"), "ksha");
        assert_eq!(transliterate("லக்ஷ்மி"), "lakshmi");
        assert_eq!(transliterate("ஸ்ரீ"), "sree");
        assert_eq!(transliterate("ஜனனி"), "janani");
        // A zero-width non-joiner inside the cluster changes nothing.
        assert_eq!(transliterate("க்\u{200C}ஷ"), "ksha");
    }

    #[test]
    fn digits_and_signs() {
        assert_eq!(transliterate("௦௧௨௩௪௫௬௭௮௯"), "0123456789");
        assert_eq!(transliterate("௰ ௱ ௲"), "10 100 1000");
        assert_eq!(transliterate("ஃ"), "k");
        assert_eq!(transliterate("எஃகு"), "ekku");
        assert_eq!(transliterate("ஃபேன்"), "fen");
        assert_eq!(transliterate("ௐ"), "om");
    }

    #[test]
    fn digraphs() {
        assert_eq!(transliterate("நன்றி"), "nandri");
        assert_eq!(transliterate("என்று"), "endru");
        assert_eq!(transliterate("காற்று"), "kaatru");
        assert_eq!(transliterate("வெற்றி"), "vetri");
    }

    #[test]
    fn context_dependent_consonants() {
        assert_eq!(transliterate("இசை"), "isai");
        assert_eq!(transliterate("சிலை"), "silai");
        assert_eq!(transliterate("பச்சை"), "pachchai");
        assert_eq!(transliterate("காட்சி"), "kaatchi");
        assert_eq!(transliterate("நெஞ்சம்"), "nenjam");
        assert_eq!(transliterate("தங்கம்"), "thangam");
        assert_eq!(transliterate("பாட்டு"), "paattu");
        assert_eq!(transliterate("பாடல்"), "paadal");
        assert_eq!(transliterate("கண்டு"), "kandu");
        assert_eq!(transliterate("அன்பு"), "anbu");
        assert_eq!(transliterate("நம்பிக்கை"), "nambikkai");
    }

    #[test]
    fn mixed_and_non_tamil_text() {
        assert_eq!(transliterate("Mazhai மழை 2024!"), "mazhai mazhai 2024!");
        assert_eq!(transliterate("NEW York"), "new york");
        assert_eq!(transliterate("Café"), "café");
        assert_eq!(transliterate("A.R. Rahman - நிலா"), "a.r. rahman - nilaa");
        assert_eq!(transliterate(""), "");
    }

    #[test]
    fn normalize_collapses_whitespace_and_invisibles() {
        assert_eq!(normalize("  Mazhai \t Varum \u{200B}"), "mazhai varum");
        assert_eq!(normalize("மழை   வரும்"), "mazhai varum");
        assert_eq!(normalize("   "), "");
    }
}
