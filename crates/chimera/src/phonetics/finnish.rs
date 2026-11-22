//! Finnish text → phoneme segments and sung syllables. Finnish spelling is close to one letter per
//! sound, so letters map to sounds by rule and no dictionary is needed (Suomi, Toivanen & Ylitalo
//! 2008, Finnish Sound Structure):
//! - a ä e i o u y ö are [ɑ æ e i o u y ø]; å (Swedish names) is [o].
//! - A doubled letter is one long sound: "tuuli" [tuːli], "tulli" [tulːi]. Quantity is what tells
//!   tuli / tuuli / tulli apart. A long vowel lasts [`LONG_NUCLEUS`] times the duration rules'
//!   length (Lehtonen 1970 measured V:VV 1:2.00 in the first syllable), a long consonant its own
//!   ratio from his measurements ([`geminate`]: a long [r] is 2.8 times a short one, a long [p] 1.9).
//! - The diphthongs, written with the non-syllabic mark the planner keys them by: any vowel + i;
//!   au eu iu ou ey iy äy öy, but in a later syllable not before a final s ("rakkaus" rak-ka-us),
//!   falling ("ɑi̯": the first vowel holds the note); ie uo yö only in the first syllable ("tie",
//!   "suo", "yö", but "lukio" lu-ki-o), rising ("u̯o": the second vowel holds it, Kahara 2010).
//!   Two other vowels side by side are two syllables ("koe" ko-e).
//! - p t k are unaspirated; nk is [ŋk] and ng [ŋː]; v is [ʋ] and r a trill.
//! - h is voiced [ɦ] between vowels ("raha"), [ç] after a front vowel and [x] after a back one before
//!   a consonant ("tehdä", "kahvi"), and [h] elsewhere.
//! - Loan letters: b d f g as written, c [k] ([s] before e i y), q [k], w [ʋ], x [ks], z [ts],
//!   š [ʃ], ž [ʒ].
//!
//! Stress is on the first syllable, with a secondary stress on each later odd-numbered one (the
//! third, the fifth...) unless it is the word's last. Unstressed vowels don't reduce.

use super::durations::LONG_NUCLEUS;
use super::mandarin::MandarinLexicon;
use super::syllables::{FrontEnd, Lang, lyrics_in};
use super::{Segment, Syllable};

fn is_vowel_letter(c: char) -> bool {
    "aäeioöuyå".contains(c)
}

fn is_front(c: char) -> bool {
    "äeiöy".contains(c)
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
        'g' => &["g"],
        'h' => match (prev, next) {
            (Some(p), Some(n)) if is_vowel_letter(p) && is_vowel_letter(n) => &["ɦ"],
            (Some(p), Some(_)) if is_vowel_letter(p) && is_front(p) => &["ç"],
            (Some(p), Some(_)) if is_vowel_letter(p) => &["x"],
            _ => &["h"],
        },
        'j' => &["j"],
        'l' => &["l"],
        'm' => &["m"],
        'n' if next == Some('k') => &["ŋ"],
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
        if sounds.len() == 1 && next == Some(c) && joined(i) {
            out.push(Phone { ipa: sounds[0], syllable: None, long: true, letter: i + 1 });
            i += 2;
            continue;
        }
        out.extend(sounds.iter().map(|&ipa| Phone { ipa, syllable: None, long: false, letter: i }));
        i += 1;
    }
    (out, nuclei)
}

/// The stress of syllable `k` of `n`: primary on the first, secondary on later odd-numbered ones
/// (the third, the fifth...) but not the last, else none.
fn stress(k: usize, n: usize) -> u8 {
    match k {
        0 => 1,
        k if k % 2 == 0 && k + 1 < n => 2,
        _ => 0,
    }
}

/// A word read: its letters as typed (for each syllable's text), its sounds, and where each
/// syllable's nucleus starts.
struct Parsed {
    typed: Vec<char>,
    phones: Vec<Phone>,
    nuclei: Vec<usize>,
}

impl Parsed {
    fn segment(&self, p: &Phone) -> Segment {
        Segment {
            ipa: p.ipa.to_string(),
            length: p.long.then(|| if p.syllable.is_some() { LONG_NUCLEUS } else { geminate(p.ipa) }),
            stress: Some(p.syllable.map_or(0, |k| stress(k, self.nuclei.len()))),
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
    Parsed { typed: kept, phones, nuclei }
}

/// One word, as typed, to segments with stress, quantity and unaspirated stops.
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
