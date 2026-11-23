//! Finnish text → phoneme segments and sung syllables. Finnish spelling is close to one letter per
//! sound, so letters map to sounds by rule and no dictionary is needed (Suomi, Toivanen & Ylitalo
//! 2008, Finnish Sound Structure):
//! - a ä e i o u y ö are [ɑ æ e i o u y ø]; å (Swedish names) is a long [oː].
//! - A doubled letter is one long sound: "tuuli" [tuːli], "tulli" [tulːi]. Quantity is what tells
//!   tuli / tuuli / tulli apart. A long vowel lasts [`LONG_NUCLEUS`] times the duration rules'
//!   length (Lehtonen 1970 measured V:VV 1:2.00 in the first syllable), a long consonant its own
//!   ratio from his measurements ([`geminate`]: a long [r] is 2.8 times a short one, a long [p] 1.9).
//! - The diphthongs, written with the non-syllabic mark the planner keys them by: any vowel + i;
//!   au eu iu ou ey iy äy öy, but in a later syllable not before a final s ("rakkaus" rak-ka-us),
//!   falling ("ɑi̯": the first vowel holds the note); ie uo yö only in the first syllable ("tie",
//!   "suo", "yö", but "lukio" lu-ki-o), rising ("u̯o": the second vowel holds it, Kahara 2010).
//!   Two other vowels side by side are two syllables ("koe" ko-e).
//! - p t k are unaspirated; v is [ʋ] and r a trill. n takes the place of what follows: [ŋ] before
//!   k ("kenkä"), [m] before p b m ("menenpä", "Ahvenanmaa" with a long [mː]); ng is [ŋː] and gn
//!   [ŋn] ("magneetti").
//! - h is breathy-voiced [ɦ] between vowels and before a voiced consonant ("raha", "vihma",
//!   "tehdä"), before a voiceless one [x] after a back vowel and [ç] after i or y ("mahti",
//!   "lyhty"), and [h] elsewhere (Wikipedia, "Finnish phonology", after Suomi et al. 2008; Kahara
//!   2010 hears ihme's h as palatal).
//! - Loan letters: b d f g as written, c [k] ([s] before e i y), q [k], w [ʋ], x [ks], z [ts],
//!   š [ʃ], ž [ʒ].
//!
//! Stress is on the first syllable, with a secondary stress on each later odd-numbered one (the
//! third, the fifth...) unless it is the word's last; a light one before a heavy one passes it on
//! ([`stresses`]). Unstressed vowels don't reduce, and every
//! phrase takes statement intonation: a question doesn't rise (Kahara 2010).
//!
//! Spoken, each sound is scaled to Finnish lengths ([`tempo`]): the duration rules are English's
//! (Klatt), which gave a stressed short [ɑ] 172 ms and a single [r] 103 ms where Lehtonen (1970)
//! measured 79 and 45 in the same sentence.
//!
//! Speak reads numbers out ([`expand_numbers`]): "3721" is kolme tuhatta seitsemän sataa kaksi
//! kymmentä yksi. Finnish writes that as one word but stresses each part's first syllable, so each
//! part is said as a word of its own.

use super::durations::LONG_NUCLEUS;
use super::english::{Phrase, is_phrase_punct, split_keeping};
use super::mandarin::MandarinLexicon;
use super::syllables::{FrontEnd, Lang, lyrics_in};
use super::{Intonation, Segment, Syllable};

fn is_vowel_letter(c: char) -> bool {
    "aäeioöuyå".contains(c)
}

/// A voiceless consonant letter (before one, h is a fricative).
fn is_voiceless(c: char) -> bool {
    "ptkscfqxšz".contains(c)
}

fn vowel_ipa(c: char) -> &'static str {
    match c {
        'a' => "ɑ",
        'ä' => "æ",
        'e' => "e",
        'i' => "i",
        'o' | 'å' => "o",
        'ö' => "ø",
        'u' => "u",
        _ => "y",
    }
}

/// The two vowel letters `a b` as a diphthong's key in the planner (the glide non-syllabic), when
/// Finnish reads them as one: `first` says they are in the word's first syllable,
/// `before_final_s` that a word-final s follows them.
fn diphthong(a: char, b: char, first: bool, before_final_s: bool) -> Option<&'static str> {
    let closing_u_y = first || !before_final_s;
    Some(match (a, b) {
        ('a', 'i') => "ɑi̯",
        ('e', 'i') => "ei̯",
        ('o', 'i') => "oi̯",
        ('u', 'i') => "ui̯",
        ('y', 'i') => "yi̯",
        ('ä', 'i') => "æi̯",
        ('ö', 'i') => "øi̯",
        ('a', 'u') if closing_u_y => "ɑu̯",
        ('e', 'u') if closing_u_y => "eu̯",
        ('i', 'u') if closing_u_y => "iu̯",
        ('o', 'u') if closing_u_y => "ou̯",
        ('e', 'y') if closing_u_y => "ey̯",
        ('i', 'y') if closing_u_y => "iy̯",
        ('ä', 'y') if closing_u_y => "æy̯",
        ('ö', 'y') if closing_u_y => "øy̯",
        ('i', 'e') if first => "i̯e",
        ('u', 'o') if first => "u̯o",
        ('y', 'ö') if first => "y̯ø",
        _ => return None,
    })
}

/// The sounds of a consonant letter, by the letters around it (c, h and n depend on them).
fn consonant_ipa(c: char, prev: Option<char>, next: Option<char>) -> &'static [&'static str] {
    match c {
        'b' => &["b"],
        'c' if next.is_some_and(|n| "eiy".contains(n)) => &["s"],
        'c' | 'k' | 'q' => &["k"],
        'd' => &["d"],
        'f' => &["f"],
        'g' if next == Some('n') => &["ŋ"],
        'g' => &["g"],
        'h' => match (prev, next) {
            (Some(p), Some(n)) if is_vowel_letter(p) && !is_voiceless(n) => &["ɦ"],
            (Some(p), Some(_)) if "aou".contains(p) => &["x"],
            (Some(p), Some(_)) if "iy".contains(p) => &["ç"],
            _ => &["h"],
        },
        'j' => &["j"],
        'l' => &["l"],
        'm' => &["m"],
        'n' if next == Some('k') => &["ŋ"],
        'n' if next.is_some_and(|n| "pbm".contains(n)) => &["m"],
        'n' => &["n"],
        'p' => &["p"],
        'r' => &["r"],
        's' => &["s"],
        'š' => &["ʃ"],
        't' => &["t"],
        'v' | 'w' => &["ʋ"],
        'x' => &["k", "s"],
        'z' => &["ts"],
        'ž' => &["ʒ"],
        _ => &[],
    }
}

/// How many times its single length a long consonant lasts: Lehtonen 1970, table 6 (ten speakers,
/// the medial consonant of /pa_a/ nonsense words, single against double), and for a consonant he
/// didn't measure long, the mean over all of them (162.5 / 72.5 ms).
fn geminate(ipa: &str) -> f64 {
    let (single, double) = match ipa {
        "p" => (102.0, 191.0),
        "t" => (94.0, 197.0),
        "k" => (98.0, 205.0),
        "s" => (94.0, 190.0),
        "m" => (67.0, 142.0),
        "n" => (56.0, 134.0),
        "l" => (48.0, 124.0),
        "r" => (45.0, 125.0),
        _ => (72.5, 162.5),
    };
    double / single
}

/// How many times what the duration rules give it a spoken sound lasts, to bring the rules'
/// English lengths to Finnish ones. Each factor is Lehtonen's (1970) measured duration over what
/// the rules gave the same sound in his frame sentence, "Tätäkö ___ tarkoittaa?" at normal tempo,
/// before this scaling (`tests/finnish.rs` plans the frame and checks it):
/// - a vowel: the stressed short vowel of /pVppVV/ (pappaa), 76 ms for every vowel, his mean
///   (table 2): Finnish vowels barely differ in length by quality ("less than 20 msec, and ... in
///   very rare cases statistically significant", p. 64), where English's run from [i] 155 to
///   [ɑ] 240 (Klatt).
/// - a diphthong: its whole length in the first syllable of /pVxVypVy/ (paipi, table 5), [iy̯]
///   (not measured) his mean of the others. The rules shorten a diphthong more than a long vowel,
///   so its held vowel's factor left [ɑi̯] at 143 ms against his 199.
/// - a consonant: the single medial consonant of /pa_a/ (table 6); the h allophones take /h/'s,
///   and one he didn't measure keeps the rules' length (his measured ones average a factor of 0.98).
pub fn tempo(ipa: &str) -> f64 {
    // (Lehtonen's ms, the rules' ms in the same place)
    let (finnish, rules) = match ipa {
        "ɑi̯" => (199.0, 324.0),
        "æi̯" => (197.0, 291.4),
        "ei̯" => (172.0, 249.1),
        "oi̯" => (192.0, 284.0),
        "øi̯" => (192.0, 249.1),
        "yi̯" => (182.0, 204.3),
        "ui̯" => (171.0, 264.0),
        "ɑu̯" => (185.0, 324.0),
        "æy̯" => (201.0, 291.4),
        "eu̯" => (179.0, 249.1),
        "øy̯" => (197.0, 249.1),
        "ou̯" => (178.0, 284.0),
        "iu̯" => (177.0, 204.3),
        "ey̯" => (196.0, 249.1),
        "iy̯" => (185.0, 204.3),
        "u̯o" => (181.0, 284.0),
        "i̯e" => (162.0, 249.1),
        "y̯ø" => (177.0, 249.1),
        _ => vowel_or_consonant(ipa),
    };
    finnish / rules
}

/// [`tempo`]'s (Lehtonen's ms, the rules' ms) for one vowel or consonant.
fn vowel_or_consonant(ipa: &str) -> (f64, f64) {
    match ipa {
        "ɑ" => (76.0, 172.0),
        "æ" => (76.0, 156.0),
        "o" => (76.0, 152.0),
        "ø" => (76.0, 135.0),
        "e" => (76.0, 135.0),
        "u" => (76.0, 142.0),
        "y" => (76.0, 112.0),
        "i" => (76.0, 112.0),
        "p" => (102.0, 80.0),
        "t" => (94.0, 71.0),
        "k" => (98.0, 77.0),
        "s" => (94.0, 98.0),
        "ɦ" | "h" | "x" | "ç" => (79.0, 75.0),
        "m" => (67.0, 69.0),
        "n" => (56.0, 59.0),
        "l" => (48.0, 74.0),
        "r" => (45.0, 103.0),
        "j" => (83.0, 74.0),
        "ʋ" => (57.0, 56.0),
        "d" => (51.0, 71.0),
        _ => (1.0, 1.0),
    }
}

fn is_letter(c: char) -> bool {
    c.is_ascii_alphabetic() || "äöåšžÄÖÅŠŽ".contains(c)
}

/// One sound of a word: its syllable if it is a nucleus, whether it is long, and the letter it is
/// written from (a long consonant's second letter, which opens the next syllable).
struct Phone {
    ipa: &'static str,
    syllable: Option<usize>,
    long: bool,
    letter: usize,
}

/// A word's letters → its sounds, and where each syllable's nucleus starts (a letter index). An
/// apostrophe (`breaks`: the letter after it) keeps two vowels apart ("vaa'an" vaa-an).
fn letters_to_phones(w: &[char], breaks: &[usize]) -> (Vec<Phone>, Vec<usize>) {
    let mut out = Vec::with_capacity(w.len());
    let mut nuclei = Vec::new();
    let joined = |i: usize| w.get(i + 1).is_some() && !breaks.contains(&(i + 1));
    let mut i = 0;
    while i < w.len() {
        let c = w[i];
        if is_vowel_letter(c) {
            let k = nuclei.len();
            nuclei.push(i);
            let next = w.get(i + 1).copied().filter(|_| joined(i));
            // å is a long [oː] by itself ("Åbo")
            if c == 'å' {
                out.push(Phone { ipa: vowel_ipa(c), syllable: Some(k), long: true, letter: i });
                i += 1;
                continue;
            }
            if next == Some(c) {
                out.push(Phone { ipa: vowel_ipa(c), syllable: Some(k), long: true, letter: i });
                i += 2;
                continue;
            }
            if let Some(n) = next.filter(|n| is_vowel_letter(*n)) {
                let final_s = i + 3 == w.len() && w[i + 2] == 's';
                if let Some(d) = diphthong(c, n, k == 0, final_s) {
                    out.push(Phone { ipa: d, syllable: Some(k), long: false, letter: i });
                    i += 2;
                    continue;
                }
            }
            out.push(Phone { ipa: vowel_ipa(c), syllable: Some(k), long: false, letter: i });
            i += 1;
            continue;
        }
        let prev = i.checked_sub(1).map(|p| w[p]);
        let next = w.get(i + 1).copied();
        // ng: one long [ŋ], written over both letters, which opens the next syllable ("kengät" keŋ-ŋæt)
        if c == 'n' && next == Some('g') && joined(i) {
            out.push(Phone { ipa: "ŋ", syllable: None, long: true, letter: i + 1 });
            i += 2;
            continue;
        }
        let sounds = consonant_ipa(c, prev, next);
        // a doubled letter, and n before m ("Ahvenanmaa"), is one long consonant
        if sounds.len() == 1 && (next == Some(c) || (c == 'n' && next == Some('m'))) && joined(i) {
            out.push(Phone { ipa: sounds[0], syllable: None, long: true, letter: i + 1 });
            i += 2;
            continue;
        }
        out.extend(sounds.iter().map(|&ipa| Phone { ipa, syllable: None, long: false, letter: i }));
        i += 1;
    }
    (out, nuclei)
}

/// Each syllable's stress, given whether each is heavy (a long vowel or a diphthong, or closed):
/// primary on the first; secondary every other syllable after it, but quantity-sensitive: one due
/// on a light syllable before a heavy one moves onto the heavy one ("omenanamme" ómenanàmme, but
/// "omenanani" ómenànani; Wikipedia, "Finnish phonology"), and none on the last.
fn stresses(heavy: &[bool]) -> Vec<u8> {
    let n = heavy.len();
    let mut out = vec![0; n];
    if n == 0 {
        return out;
    }
    out[0] = 1;
    let mut k = 2;
    while k + 1 < n {
        if !heavy[k] && heavy[k + 1] && k + 2 < n {
            k += 1;
        }
        out[k] = 2;
        k += 2;
    }
    out
}

/// A word read: its letters as typed (for each syllable's text), its sounds, where each syllable's
/// nucleus starts, and each syllable's stress.
struct Parsed {
    typed: Vec<char>,
    phones: Vec<Phone>,
    nuclei: Vec<usize>,
    stress: Vec<u8>,
}

impl Parsed {
    /// A spoken segment: its quantity and Finnish [`tempo`] as its `length`.
    fn segment(&self, p: &Phone) -> Segment {
        let quantity = if !p.long {
            1.0
        } else if p.syllable.is_some() {
            LONG_NUCLEUS
        } else {
            geminate(p.ipa)
        };
        Segment {
            ipa: p.ipa.to_string(),
            length: Some(quantity * tempo(p.ipa)),
            stress: Some(p.syllable.map_or(0, |k| self.stress[k])),
            aspirated: matches!(p.ipa, "p" | "t" | "k").then_some(false),
            ..Default::default()
        }
    }
}

fn parse(typed: &str) -> Parsed {
    let mut letters = Vec::with_capacity(typed.len());
    let mut kept = Vec::with_capacity(typed.len());
    let mut breaks = Vec::new();
    for c in typed.chars() {
        if c == '\'' {
            breaks.push(letters.len());
        } else if is_letter(c) {
            letters.push(c.to_lowercase().next().unwrap_or(c));
            kept.push(c);
        }
    }
    let (phones, nuclei) = letters_to_phones(&letters, &breaks);
    // a syllable is heavy when its nucleus is long or a diphthong, or when it is closed: two
    // consonant letters or more before the next vowel, or one at the word's end
    let heavy: Vec<bool> = phones
        .iter()
        .filter(|ph| ph.syllable.is_some())
        .map(|ph| {
            let two_letters = ph.ipa.contains('\u{32F}') || (ph.long && letters[ph.letter] != 'å');
            let end = ph.letter + if two_letters { 2 } else { 1 };
            let consonants = letters[end..].iter().take_while(|c| !is_vowel_letter(**c)).count();
            ph.long || ph.ipa.contains('\u{32F}') || consonants >= 2 || (consonants >= 1 && end + consonants == letters.len())
        })
        .collect();
    let stress = stresses(&heavy);
    Parsed { typed: kept, phones, nuclei, stress }
}

/// One word, as typed, to spoken segments with stress, unaspirated stops, and its quantity and
/// Finnish tempo as each sound's `length`.
pub fn word(typed: &str) -> Vec<Segment> {
    let p = parse(typed);
    p.phones.iter().map(|ph| p.segment(ph)).collect()
}

/// One word's sung syllables, split where Finnish spelling splits them: the one consonant before a
/// vowel opens its syllable ("kart-ta", "kaa-pu"), a long vowel or a diphthong is one note's vowel,
/// and a long consonant is sung on both sides ("tul-li", "ken-gät": the first note closes on it,
/// the next opens with it).
fn sung_syllables(typed: &str) -> Vec<Syllable> {
    let p = parse(typed);
    if p.nuclei.is_empty() {
        return Vec::new();
    }
    // a syllable starts at its nucleus, or at the consonant letter just before it
    let is_vowel_at = |i: usize| p.typed.get(i).is_some_and(|c| is_vowel_letter(c.to_lowercase().next().unwrap_or(*c)));
    let starts: Vec<usize> = p.nuclei.iter().enumerate().map(|(k, &a)| if k == 0 { 0 } else if a > 0 && !is_vowel_at(a - 1) { a - 1 } else { a }).collect();
    let mut out: Vec<Syllable> = starts
        .iter()
        .enumerate()
        .map(|(k, &a)| {
            let b = starts.get(k + 1).copied().unwrap_or(p.typed.len());
            Syllable { text: p.typed[a..b].iter().collect(), ..Default::default() }
        })
        .collect();
    for ph in &p.phones {
        let k = starts.iter().rposition(|&a| a <= ph.letter).unwrap_or(0);
        // a note sets its own lengths
        let seg = Segment { length: None, ..p.segment(ph) };
        if ph.syllable.is_some() {
            out[k].nucleus = seg;
        } else if ph.letter >= p.nuclei[k] {
            out[k].coda.push(seg);
        } else {
            // a long consonant closes the syllable before and opens this one, as it is written
            if ph.long && k > 0 {
                out[k - 1].coda.push(seg.clone());
            }
            out[k].onset.push(seg);
        }
    }
    out
}

/// The Finnish front end for the lyrics router ([`super::syllables::read_lyrics`]). Finnish is
/// written in Latin letters, so the router can't tell it from English by script: the player
/// chooses it ([`Lang`]). An apostrophe stays in the word (it parts two vowels: "vaa'an"), and
/// typed hyphens split a word your way, as in English.
pub struct Finnish;

impl FrontEnd for Finnish {
    fn starts(&self, c: char) -> bool {
        is_letter(c)
    }
    fn continues(&self, c: char) -> bool {
        is_letter(c) || c == '\'' || c == '-'
    }
    fn word(&self, tok: &str) -> Vec<Syllable> {
        tok.split('-').filter(|p| p.chars().any(is_letter)).flat_map(sung_syllables).collect()
    }
}

/// Lyrics → sung syllables with Latin script read as Finnish ([`Lang::Fi`]); other scripts are
/// routed as usual, and no dictionary is needed.
pub fn lyrics_to_syllables(text: &str) -> Vec<Syllable> {
    lyrics_in(text, &|_: &str, _: bool| Vec::<Segment>::new(), &MandarinLexicon::new(), Lang::Fi)
}

/// Finnish text → phrases of spoken segments. Phrase punctuation breaks phrases as in English,
/// and every phrase is a statement: a Finnish question doesn't rise (Kahara 2010). Numbers are
/// read out first.
pub fn to_phrases(text: &str) -> Vec<Phrase> {
    let text = expand_numbers(&text.replace('’', "'"));
    let mut phrases = Vec::new();
    let mut words: Vec<String> = Vec::new();
    let mut flush = |delim: &str, words: &mut Vec<String>| {
        let mut segs: Vec<Segment> = Vec::new();
        let mut said: Vec<String> = Vec::new();
        for w in words.drain(..) {
            let mut ws = word(&w);
            let Some(last) = ws.last_mut() else { continue };
            last.word_end = Some(true);
            segs.append(&mut ws);
            said.push(w.chars().filter(|c| *c == '\'' || is_letter(*c)).flat_map(char::to_lowercase).collect());
        }
        if segs.is_empty() {
            return;
        }
        let pause = if delim.contains(['.', '!', '?']) {
            0.35
        } else if !delim.is_empty() {
            0.18
        } else {
            0.3
        };
        phrases.push(Phrase { segments: segs, intonation: Intonation::Statement, pause, words: said });
    };
    for part in split_keeping(&text, is_phrase_punct) {
        if !part.is_empty() && part.chars().all(is_phrase_punct) {
            flush(&part, &mut words);
        } else {
            words.extend(part.split(|c: char| !(is_letter(c) || c == '\'')).map(|w| w.trim_matches('\'')).filter(|w| w.chars().any(is_letter)).map(str::to_string));
        }
    }
    flush("", &mut words);
    phrases
}

// ---------------------------------------------------------------- numbers
// Wikipedia, "Finnish numerals": teens add toista, tens and hundreds and thousands above one take
// the partitive (kaksikymmentä, kaksisataa, kaksituhatta), and miljoona is written apart. miljardi
// (10⁹) and the decimal comma's "pilkku" aren't on that page.
const ONES: [&str; 10] = ["nolla", "yksi", "kaksi", "kolme", "neljä", "viisi", "kuusi", "seitsemän", "kahdeksan", "yhdeksän"];
/// Each scale's word for one of it (no yksi before it, like sata) and for more (the partitive).
const SCALES: [(u64, &str, &str); 3] = [(1_000_000_000, "miljardi", "miljardia"), (1_000_000, "miljoona", "miljoonaa"), (1_000, "tuhat", "tuhatta")];

fn below_thousand(n: u64, out: &mut Vec<&'static str>) {
    let (h, r) = ((n / 100) as usize, (n % 100) as usize);
    match h {
        0 => {}
        1 => out.push("sata"),
        _ => out.extend([ONES[h], "sataa"]),
    }
    match r {
        0 => {}
        1..=9 => out.push(ONES[r]),
        10 => out.push("kymmenen"),
        11..=19 => out.extend([ONES[r - 10], "toista"]),
        _ => {
            out.extend([ONES[r / 10], "kymmentä"]);
            if r % 10 > 0 {
                out.push(ONES[r % 10]);
            }
        }
    }
}

/// Digits → Finnish number words, one per part (digit by digit from a trillion up).
fn number_words(digits: &str) -> String {
    let d = digits.trim_start_matches('0');
    if d.is_empty() {
        return ONES[0].into();
    }
    let Some(mut n) = d.parse::<u64>().ok().filter(|n| *n < 1_000_000_000_000) else {
        return digits.bytes().map(|b| ONES[(b - b'0') as usize]).collect::<Vec<_>>().join(" ");
    };
    let mut out = Vec::new();
    for (scale, one, more) in SCALES {
        let q = n / scale;
        if q == 1 {
            out.push(one);
        } else if q > 1 {
            below_thousand(q, &mut out);
            out.push(more);
        }
        n %= scale;
    }
    below_thousand(n, &mut out);
    out.join(" ")
}

/// A space that groups digits in threes: Finnish writes 32 534 756, often with a no-break or thin space.
fn is_group_space(c: char) -> bool {
    matches!(c, ' ' | '\u{a0}' | '\u{202f}' | '\u{2009}')
}

/// Numbers in text → words. A space before exactly three digits groups thousands ("25 000"), but
/// only after a first group of one to three digits, so "vuonna 1990 100" stays two numbers; a comma
/// between digits is the decimal comma ("3,05" → "kolme pilkku nolla viisi").
fn expand_numbers(t: &str) -> String {
    let c: Vec<char> = t.chars().collect();
    let digit = |i: usize| c.get(i).is_some_and(char::is_ascii_digit);
    let mut out = String::with_capacity(t.len());
    let mut i = 0;
    while i < c.len() {
        if !digit(i) {
            out.push(c[i]);
            i += 1;
            continue;
        }
        let mut int = String::new();
        while digit(i) {
            int.push(c[i]);
            i += 1;
        }
        if int.len() <= 3 {
            while c.get(i).copied().is_some_and(is_group_space) && digit(i + 1) && digit(i + 2) && digit(i + 3) && !digit(i + 4) {
                int.extend(&c[i + 1..i + 4]);
                i += 4;
            }
        }
        out.push(' ');
        out.push_str(&number_words(&int));
        if c.get(i) == Some(&',') && digit(i + 1) {
            i += 1;
            let mut frac = String::new();
            while digit(i) {
                frac.push(c[i]);
                i += 1;
            }
            out.push_str(" pilkku");
            let zeros = frac.len() - frac.trim_start_matches('0').len();
            for _ in 0..zeros {
                out.push_str(" nolla");
            }
            if zeros < frac.len() {
                out.push(' ');
                out.push_str(&number_words(&frac[zeros..]));
            }
        }
        out.push(' ');
    }
    out
}
