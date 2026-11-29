//! Finnish: the diphthongs the planner knows for it (falling, closing fully, long nuclei), and the
//! front end: letters to sounds, quantity, stress, sung syllables and the router's choice.
use chimera::anatomy::human::BodyMix;
use chimera::phonetics::durations::LONG_NUCLEUS;
use chimera::phonetics::finnish::{lyrics_to_syllables, tempo, to_phrases, word};
use chimera::phonetics::inventory::phoneme;
use chimera::phonetics::mandarin::MandarinLexicon;
use chimera::phonetics::planner::{PhraseInput, PlanOptions, diphthong_parts, expand, held_vowel, is_rising, is_vowel, offglide, onglide, plan_phrases, vowel_artic};
use chimera::phonetics::sing::{SongOptions, SungNote, plan_song};
use chimera::phonetics::syllables::{Lang, lyrics_in};
use chimera::phonetics::{Intonation, Segment, Syllable};

/// Finnish's 15 closing diphthongs, as its front end writes them, and the two vowels each moves
/// between: falling, the first vowel held.
const FALLING: [(&str, &str, &str); 15] = [
    ("ɑi̯", "ɑ", "i"),
    ("ei̯", "e", "i"),
    ("oi̯", "o", "i"),
    ("ui̯", "u", "i"),
    ("yi̯", "y", "i"),
    ("æi̯", "æ", "i"),
    ("øi̯", "ø", "i"),
    ("ɑu̯", "ɑ", "u"),
    ("eu̯", "e", "u"),
    ("iu̯", "i", "u"),
    ("ou̯", "o", "u"),
    ("ey̯", "e", "y"),
    ("iy̯", "i", "y"),
    ("æy̯", "æ", "y"),
    ("øy̯", "ø", "y"),
];

/// The three opening ones: rising, the second vowel held on a long note (Kahara 2010: tuo [tuoː]).
const RISING: [(&str, &str, &str); 3] = [("i̯e", "i", "e"), ("u̯o", "u", "o"), ("y̯ø", "y", "ø")];

#[test]
fn finnish_diphthongs_are_pairs_of_calibrated_vowels() {
    for (d, a, b) in FALLING.into_iter().chain(RISING) {
        // every key carries the non-syllabic mark, so none can be typed in IPA or meet another language's
        assert!(d.contains('\u{32F}'), "{d}");
        assert_eq!(expand(d), Some(&[a, b][..]), "{d}");
        for body in [BodyMix::MALE, BodyMix::FEMALE, BodyMix::CHILD] {
            assert!(is_vowel(d, body) && vowel_artic(a, body).is_some() && vowel_artic(b, body).is_some(), "{d}");
        }
    }
    for (d, a, b) in FALLING {
        assert!(!is_rising(d), "{d} is falling");
        assert_eq!(diphthong_parts(d), Some((a, b)), "{d}");
        assert_eq!(held_vowel(d), a, "{d} holds its first vowel");
        assert_eq!(offglide(d), Some(b), "{d} glides to its second");
    }
    for (d, a, b) in RISING {
        assert!(is_rising(d), "{d} is rising");
        assert_eq!(onglide(d), Some(a), "{d} glides in from its first vowel");
        assert_eq!(held_vowel(d), b, "{d} holds its second");
        assert_eq!(offglide(d), None, "{d}");
    }
    // Mandarin's uo (no mark) is untouched beside Finnish's
    assert_eq!(expand("uo"), Some(&["u", "o"][..]));
    assert!(is_rising("uo"));
}

/// How long the nucleus between [s] and [k] lasts in a one-word phrase (all its planned vowel parts).
fn nucleus_span(nucleus: &str) -> f64 {
    let seg = |ipa: &str| Segment { stress: Some(1), ..Segment::new(ipa) };
    let segments = vec![seg("s"), seg(nucleus), Segment { word_end: Some(true), ..seg("k") }];
    let plan = plan_phrases(&[PhraseInput { segments, intonation: None, pause: None }], &PlanOptions { body: BodyMix::MALE, ..Default::default() });
    plan.segments.iter().filter(|s| s.kind == "vowel").map(|s| s.t1 - s.t0).sum()
}

#[test]
fn a_finnish_diphthong_is_a_long_nucleus() {
    // twice its held vowel alone in the same place (Lehtonen 1970: V:VV 1:2.00 in the first
    // syllable; a diphthong lasts about a long vowel, his note to table 5)
    for (d, a, b) in FALLING.into_iter().chain(RISING) {
        let held = if is_rising(d) { b } else { a };
        let (long, short) = (nucleus_span(d), nucleus_span(held));
        assert!((long / short - LONG_NUCLEUS).abs() < 1e-6, "{d}: {long} vs {held}: {short}");
    }
    // English's diphthongs keep Klatt's own lengths
    assert!((nucleus_span("aɪ") / nucleus_span("a") - LONG_NUCLEUS).abs() > 0.1);
}

#[test]
fn a_sung_finnish_diphthong_holds_its_first_vowel_and_closes_at_the_end() {
    let syl = Syllable { text: "sai".into(), onset: vec![Segment::new("s")], nucleus: Segment::new("ɑi̯"), word_end: true, ..Default::default() };
    let p = plan_song(&[SungNote { midi: 57.0, beats: 2.0, syl }], &SongOptions { body: "male".into(), bpm: 60.0, t0: 0.5, ..Default::default() });
    let v: Vec<(String, f64)> = p.segments.iter().filter(|s| s.kind == "vowel").map(|s| (s.ipa.clone(), s.t1 - s.t0)).collect();
    assert_eq!(v.iter().map(|x| x.0.as_str()).collect::<Vec<_>>(), ["ɑ", "i"]);
    assert!(v[0].1 > 3.0 * v[1].1, "the first vowel holds the note: {v:?}");
}

#[test]
fn a_sung_opening_diphthong_holds_its_second_vowel() {
    // Kahara 2010: tuo [tuoː], let-to-suo [suoː]
    let syl = Syllable { text: "tuo".into(), onset: vec![Segment::new("t")], nucleus: Segment::new("u̯o"), word_end: true, ..Default::default() };
    let p = plan_song(&[SungNote { midi: 57.0, beats: 2.0, syl }], &SongOptions { body: "male".into(), bpm: 60.0, t0: 0.5, ..Default::default() });
    let v: Vec<(String, f64)> = p.segments.iter().filter(|s| s.kind == "vowel").map(|s| (s.ipa.clone(), s.t1 - s.t0)).collect();
    assert_eq!(v.iter().map(|x| x.0.as_str()).collect::<Vec<_>>(), ["u", "o"]);
    assert!(v[1].1 > 10.0 * v[0].1, "the second vowel holds the note: {v:?}");
}

// ---------------------------------------------------------------- the front end

/// Whether a spoken segment is long: its length beyond the Finnish tempo every sound has.
fn long(s: &Segment) -> bool {
    s.length.is_some_and(|l| l / tempo(&s.ipa) > 1.5)
}

/// A word's segments as IPA: ˈ before the primary stressed vowel, ˌ before a secondary one, ː
/// after a long sound.
fn w(typed: &str) -> String {
    word(typed)
        .iter()
        .map(|s| format!("{}{}{}", match s.stress { Some(1) => "ˈ", Some(2) => "ˌ", _ => "" }, s.ipa, if long(s) { "ː" } else { "" }))
        .collect()
}

#[test]
fn letters_map_to_sounds() {
    assert_eq!(w("äiti"), "ˈæi̯ti");
    assert_eq!(w("työ"), "tˈy̯ø");
    assert_eq!(w("vesi"), "ʋˈesi");
    assert_eq!(w("sauna"), "sˈɑu̯nɑ");
    assert_eq!(w("öljy"), "ˈøljy");
    // nk is [ŋk], ng one long [ŋ]
    assert_eq!(w("kenkä"), "kˈeŋkæ");
    assert_eq!(w("kengät"), "kˈeŋːæt");
    // loan letters
    assert_eq!(w("zeta"), "tsˈetɑ");
    assert_eq!(w("taksi"), "tˈɑksi");
    assert_eq!(w("šakki"), "ʃˈɑkːi");
    // capitals lower as written
    assert_eq!(w("ÄITI"), w("äiti"));
}

#[test]
fn h_is_voiced_in_voiced_context_and_fricative_before_a_voiceless_consonant() {
    // breathy-voiced between vowels and before a voiced consonant (kahvi and tehdä were [x] and [ç])
    assert_eq!(w("raha"), "rˈɑɦɑ");
    assert_eq!(w("vihma"), "ʋˈiɦmɑ");
    assert_eq!(w("kahvi"), "kˈɑɦʋi");
    assert_eq!(w("tehdä"), "tˈeɦdæ");
    // before a voiceless one: velar after a back vowel, palatal after i or y, else glottal
    assert_eq!(w("mahti"), "mˈɑxti");
    assert_eq!(w("tuhka"), "tˈuxkɑ");
    assert_eq!(w("lyhty"), "lˈyçty");
    assert_eq!(w("tehtävä"), "tˈehtæʋæ");
    assert_eq!(w("hius"), "hˈiu̯s");
}

#[test]
fn n_takes_the_place_of_what_follows() {
    assert_eq!(w("kenkä"), "kˈeŋkæ");
    assert_eq!(w("menenpä"), "mˈenempæ");
    assert_eq!(w("Ahvenanmaa"), "ˈɑɦʋenˌɑmːɑː");
    assert_eq!(w("magneetti"), "mˈɑŋneːtːi");
    // å is a long [oː]
    assert_eq!(w("Åbo"), "ˈoːbo");
}

#[test]
fn quantity_is_one_long_sound() {
    assert_eq!(w("tuli"), "tˈuli");
    assert_eq!(w("tuuli"), "tˈuːli");
    assert_eq!(w("tulli"), "tˈulːi");
    assert_eq!(w("katto"), "kˈɑtːo");
    assert_eq!(w("maa"), "mˈɑː");
}

/// The planned lengths (s) of every segment of one word said alone.
fn planned(typed: &str) -> Vec<(String, f64)> {
    let mut segs = word(typed);
    if let Some(l) = segs.last_mut() {
        l.word_end = Some(true);
    }
    let plan = plan_phrases(&[PhraseInput { segments: segs, intonation: None, pause: None }], &PlanOptions { body: BodyMix::MALE, ..Default::default() });
    plan.segments.iter().map(|s| (s.ipa.clone(), s.t1 - s.t0)).collect()
}

#[test]
fn a_long_sound_lasts_as_measured_in_the_plan() {
    // the same place in the word: tuli / tuuli / tulli, kato / katto. A long vowel twice a short
    // one; a long consonant by Lehtonen's table 6: l 124 / 48 ms, t 197 / 94
    let (tuli, tuuli, tulli) = (planned("tuli"), planned("tuuli"), planned("tulli"));
    assert!((tuuli[1].1 / tuli[1].1 - LONG_NUCLEUS).abs() < 1e-6, "{tuuli:?} {tuli:?}");
    assert!((tulli[2].1 / tuli[2].1 - 124.0 / 48.0).abs() < 1e-6, "{tulli:?} {tuli:?}");
    // and nothing else in the word moves
    assert!(tuuli[3].0 == tuli[3].0 && (tuuli[3].1 - tuli[3].1).abs() < 1e-9, "{tuuli:?} {tuli:?}");
    let (kato, katto) = (planned("kato"), planned("katto"));
    assert!((katto[2].1 / kato[2].1 - 197.0 / 94.0).abs() < 1e-6, "{katto:?} {kato:?}");
    // the trill most of all, and a consonant he didn't measure long takes his mean
    let (kari, karri) = (planned("kari"), planned("karri"));
    assert!((karri[2].1 / kari[2].1 - 125.0 / 45.0).abs() < 1e-6, "{karri:?} {kari:?}");
    let (kefi, keffi) = (planned("kefi"), planned("keffi"));
    assert!((keffi[2].1 / kefi[2].1 - 162.5 / 72.5).abs() < 1e-6, "{keffi:?} {kefi:?}");
}

/// The test word's planned segments (ms) in Lehtonen's frame sentence, "Tätäkö ___ tarkoittaa?"
fn in_frame(test_word: &str) -> Vec<(String, f64)> {
    let phrases = to_phrases(&format!("Tätäkö {test_word} tarkoittaa?"));
    assert_eq!(phrases.len(), 1);
    let first = word("tätäkö").len();
    let inputs = [PhraseInput { segments: phrases[0].segments.clone(), intonation: Some(phrases[0].intonation), pause: Some(phrases[0].pause) }];
    let plan = plan_phrases(&inputs, &PlanOptions { body: BodyMix::MALE, ..Default::default() });
    // a diphthong plans as two segments: count the test word's by what it plans to
    let mut segs: Vec<(String, f64)> = plan.segments[first..].iter().map(|s| (s.ipa.clone(), (s.t1 - s.t0) * 1000.0)).collect();
    segs.truncate(segs.len() - word("tarkoittaa").len() - 1);
    segs
}

/// Within `tol` (a fraction) of what was measured.
fn near(got: f64, measured: f64, tol: f64) -> bool {
    (got / measured - 1.0).abs() <= tol
}

#[test]
fn speech_takes_finnish_lengths_in_lehtonens_frame() {
    // the stressed short vowel of /pVppVV/: 76 ms for every vowel, his mean (table 2); English's
    // rules gave 112-172
    for w in ["pappaa", "päppää", "poppoo", "pöppöö", "peppee", "puppuu", "pyppyy", "pippii"] {
        let f = in_frame(w);
        assert!(near(f[1].1, 76.0, 0.01), "{w}: {f:?}");
    }
    // the single medial consonants of /pa_a/ (table 6), and the long ones by their ratio
    for (c, single, double) in [("p", 102.0, 191.0), ("t", 94.0, 197.0), ("k", 98.0, 205.0), ("s", 94.0, 190.0), ("m", 67.0, 142.0), ("n", 56.0, 134.0), ("l", 48.0, 124.0), ("r", 45.0, 125.0)] {
        let (one, two) = (in_frame(&format!("pa{c}a")), in_frame(&format!("pa{c}{c}a")));
        assert!(near(one[2].1, single, 0.01) && near(two[2].1, double, 0.01), "{c}: {one:?} {two:?}");
    }
    for (c, single) in [("h", 79.0), ("j", 83.0), ("v", 57.0), ("d", 51.0)] {
        let one = in_frame(&format!("pa{c}a"));
        assert!(near(one[2].1, single, 0.01), "{c}: {one:?}");
    }
    // what wasn't fitted lands near what he measured: a long first vowel (169 ms, table 2; this
    // is 2 × 76 = 152, his p. 90 ratio, where table 2's own is 169 / 76 = 2.22), and the short
    // vowel after a long syllable (44)
    let paapa = in_frame("paapa");
    assert!(near(paapa[1].1, 169.0, 0.11), "{paapa:?}");
    assert!(near(paapa[3].1, 44.0, 0.25), "{paapa:?}");
    // the diphthongs' whole length (table 5), fitted
    for (d, ms) in [("paipi", 199.0), ("peipi", 172.0), ("puipi", 171.0), ("paupu", 185.0), ("päypy", 201.0), ("piupu", 177.0), ("puopo", 181.0), ("piepe", 162.0), ("pyöpö", 177.0)] {
        let f = in_frame(d);
        assert!(near(f[1].1 + f[2].1, ms, 0.01), "{d}: {f:?}");
    }
}

#[test]
fn finnish_text_makes_statement_phrases_with_one_word_per_word_end() {
    let ph = to_phrases("Mitä kuuluu? Hyvää, kiitos.");
    assert_eq!(ph.len(), 3);
    // a question doesn't rise
    assert!(ph.iter().all(|p| p.intonation == Intonation::Statement));
    assert_eq!(ph[0].words, ["mitä", "kuuluu"]);
    assert_eq!(ph[0].segments.iter().filter(|s| s.word_end == Some(true)).count(), 2);
    assert_eq!((ph[0].pause, ph[1].pause), (0.35, 0.18));
}

#[test]
fn stops_are_unaspirated() {
    for s in word("pukki").iter().chain(&word("tapetti")) {
        if matches!(s.ipa.as_str(), "p" | "t" | "k") {
            assert_eq!(s.aspirated, Some(false), "{}", s.ipa);
        } else {
            assert_eq!(s.aspirated, None, "{}", s.ipa);
        }
    }
}

#[test]
fn diphthongs_by_position() {
    // ie uo yö only in the first syllable
    assert_eq!(w("tie"), "tˈi̯e");
    assert_eq!(w("suomi"), "sˈu̯omi");
    assert_eq!(w("lukio"), "lˈukio");
    // any vowel + i, anywhere
    assert_eq!(w("taloissa"), "tˈɑloi̯sːɑ");
    // a closing u or y in a later syllable, but not before a word-final s
    assert_eq!(w("palautus"), "pˈɑlɑu̯tus");
    assert_eq!(w("rakkaus"), "rˈɑkːɑus");
    // other pairs are two syllables
    assert_eq!(w("koe"), "kˈoe");
}

#[test]
fn stress_on_the_first_and_later_odd_syllables_but_not_the_last() {
    // ka-las-ta-jal-la: the light third gives it to the heavy fourth (below)
    assert_eq!(w("kalastajalla"), "kˈɑlɑstɑjˌɑlːɑ");
    // the third syllable is the last: no secondary stress
    assert_eq!(w("Helsinki"), "hˈelsiŋki");
    // ra-vin-to-las-sa: likewise onto las
    assert_eq!(w("ravintolassa"), "rˈɑʋintolˌɑsːɑ");
}

#[test]
fn secondary_stress_passes_from_a_light_syllable_to_a_heavy_one() {
    // o-me-na-na-ni: all light, on the third; o-me-na-nam-me: the light third before a heavy
    // fourth gives it to the fourth
    assert_eq!(w("omenanani"), "ˈomenˌɑnɑni");
    assert_eq!(w("omenanamme"), "ˈomenɑnˌɑmːe");
    // a heavy fourth that is the last takes none: the third keeps it
    assert_eq!(w("omenanaan"), "ˈomenˌɑnɑːn");
    // light before light keeps it, and the count goes on: o-pis-KE-li-JOI-ta-ni
    assert_eq!(w("opiskelijoitani"), "ˈopiskˌelijˌoi̯tɑni");
    // and from where it moved: ka-las-ta-JAL-la-KIN-ko
    assert_eq!(w("kalastajallakinko"), "kˈɑlɑstɑjˌɑlːɑkˌiŋko");
}

#[test]
fn every_sound_is_one_the_voice_can_make() {
    let text = "Hyvää huomenta. Mitä kuuluu? Tehdään kahvia ja syödään yhdessä, öljy, äiti, kenkä, kengät, zeta, šakki";
    for body in [BodyMix::MALE, BodyMix::FEMALE, BodyMix::CHILD] {
        for s in text.split(|c: char| !c.is_alphabetic()).filter(|w| !w.is_empty()).flat_map(word) {
            assert!(is_vowel(&s.ipa, body) || phoneme(&s.ipa, body).is_some(), "unknown sound {}", s.ipa);
        }
    }
}

// ---------------------------------------------------------------- singing

fn sung(text: &str) -> Vec<String> {
    lyrics_to_syllables(text).iter().map(|s| s.text.clone()).collect()
}
fn parts(s: &Syllable) -> String {
    let ipa = |v: &[Segment]| v.iter().map(|x| x.ipa.as_str()).collect::<String>();
    format!("{}.{}.{}", ipa(&s.onset), s.nucleus.ipa, ipa(&s.coda))
}

#[test]
fn lyrics_split_where_finnish_spelling_does() {
    assert_eq!(sung("Hyvää huomenta, rakkaus"), ["Hy", "vää", "huo", "men", "ta", "rak", "ka", "us"]);
    assert_eq!(sung("kartta koe lukio vaa'an"), ["kart", "ta", "ko", "e", "lu", "ki", "o", "vaa", "an"]);
    let p: Vec<String> = lyrics_to_syllables("tuuli tulli kengät kenkä laiva").iter().map(parts).collect();
    // a long vowel or a diphthong is one note's vowel
    assert_eq!(&p[0..2], ["t.u.", "l.i."]);
    assert_eq!(&p[8..10], ["l.ɑi̯.", "ʋ.ɑ."]);
    // a long consonant closes one note and opens the next, ng's [ŋ] too; nk's [ŋ] is a coda
    assert_eq!(&p[2..4], ["t.u.l", "l.i."]);
    assert_eq!(&p[4..6], ["k.e.ŋ", "ŋ.æ.t"]);
    assert_eq!(&p[6..8], ["k.e.ŋ", "k.æ."]);
    // sung lengths come from the notes
    let syl = lyrics_to_syllables("tuuli tulli");
    assert!(syl.iter().all(|s| std::iter::once(&s.nucleus).chain(&s.onset).chain(&s.coda).all(|x| x.length.is_none() && x.dur.is_none())));
    assert_eq!(syl.iter().filter(|s| s.word_end).count(), 2);
}

#[test]
fn held_notes_and_phrases_in_lyrics() {
    let syl = lyrics_to_syllables("tuu- - li, sa-taa");
    assert_eq!(syl.iter().map(|s| s.text.as_str()).collect::<Vec<_>>(), ["tuu", "~", "li", "sa", "taa"]);
    assert_eq!(syl[1].melisma, Some(true));
    assert_eq!(syl[1].nucleus.ipa, "u");
    assert!(syl[2].word_end && syl[2].phrase_end);
}

#[test]
fn latin_script_is_finnish_only_when_chosen() {
    let no_dict = |_: &str, _: bool| Vec::<Segment>::new();
    let text = |lang| lyrics_in("hyvää yötä", &no_dict, &MandarinLexicon::new(), lang).into_iter().map(|s| s.text).collect::<Vec<_>>();
    assert_eq!(text(Lang::Fi), ["hy", "vää", "yö", "tä"]);
    // English claims only ASCII letters, as before: ä and ö are skipped
    assert!(text(Lang::En).iter().all(|t| t.is_ascii()));
    // other scripts still go to their own front ends, and toned pinyin to Mandarin
    let mixed = lyrics_to_syllables("sauna 빵야 дом nǐhǎo");
    assert_eq!(mixed.iter().map(|s| s.text.as_str()).collect::<Vec<_>>(), ["sau", "na", "빵", "야", "дом", "nǐ", "hǎo"]);
}

#[test]
fn finnish_lyrics_plan_as_a_song() {
    let syl = lyrics_to_syllables("Tuuli tuulee, laiva lähtee.");
    let notes: Vec<SungNote> = syl.iter().enumerate().map(|(i, s)| SungNote { midi: 60.0 + i as f64, beats: 1.0, syl: s.clone() }).collect();
    let bpm = 90.0;
    let plan = plan_song(&notes, &SongOptions { body: BodyMix::FEMALE, bpm, t0: 0.35, vibrato: 35.0 });
    assert!(plan.end > 0.35 + notes.len() as f64 * 60.0 / bpm - 0.2, "{}", plan.end);
    assert!(plan.segments.iter().any(|s| s.ipa == "æ"));
}

#[test]
fn numbers_are_read_out_one_word_per_part() {
    let words = |t: &str| to_phrases(t).iter().flat_map(|p| p.words.clone()).collect::<Vec<_>>().join(" ");
    // Wikipedia's examples: 3721, and 32 534 756 grouped by spaces with miljoonaa apart
    assert_eq!(words("3721"), "kolme tuhatta seitsemän sataa kaksi kymmentä yksi");
    assert_eq!(words("32 534 756"), "kolme kymmentä kaksi miljoonaa viisi sataa kolme kymmentä neljä tuhatta seitsemän sataa viisi kymmentä kuusi");
    assert_eq!(words("1922"), "tuhat yhdeksän sataa kaksi kymmentä kaksi");
    // one of a scale stands alone; teens take toista; ten is kymmenen
    assert_eq!(words("100 1000 1000000"), "sata tuhat miljoona");
    assert_eq!(words("11 19 10 20"), "yksi toista yhdeksän toista kymmenen kaksi kymmentä");
    assert_eq!(words("2000000000"), "kaksi miljardia");
    // a no-break space groups too; a first group of four digits isn't grouped with the next
    assert_eq!(words("25\u{a0}000"), "kaksi kymmentä viisi tuhatta");
    assert_eq!(words("vuonna 1990 100"), "vuonna tuhat yhdeksän sataa yhdeksän kymmentä sata");
    assert_eq!(words("3,05"), "kolme pilkku nolla viisi");
    assert_eq!(words("0"), "nolla");
    assert_eq!(words("007"), "seitsemän");
    // past the miljardit, digit by digit
    assert_eq!(words("1000000000000"), "yksi nolla nolla nolla nolla nolla nolla nolla nolla nolla nolla nolla nolla");
}

#[test]
fn a_number_part_is_stressed_on_its_first_syllable() {
    let p = to_phrases("21");
    let firsts: Vec<u8> = p[0].segments.iter().filter(|s| s.stress.is_some_and(|x| x > 0)).map(|s| s.stress.unwrap()).collect();
    assert_eq!(p[0].words, ["kaksi", "kymmentä", "yksi"]);
    assert_eq!(firsts, [1, 1, 1], "each part's first syllable takes primary stress");
}

#[test]
fn the_demo_song_has_a_note_per_syllable_read_as_finnish() {
    use chimera::phonetics::songs::DEMO_SONGS;
    let song = DEMO_SONGS.iter().find(|s| s.name == "Narvan marssi").expect("Narvan marssi");
    assert_eq!(song.lang, Lang::Fi);
    let syl = lyrics_to_syllables(song.lyrics);
    let texts: Vec<&str> = syl.iter().map(|s| s.text.as_str()).collect();
    assert_eq!(syl.len(), song.notes.len(), "{texts:?}");
    // the lines' first syllables fall on the phrase starts (beats 0, 8, 16, 24), and the held
    // syllables on the two eighth-note pairs Geijer's Swedish holds too (fly-, ble-)
    let at = |i: usize| song.notes[..i].iter().map(|n| n[1]).sum::<f64>();
    let starts: Vec<f64> = [0, 10, 20, 29].iter().map(|&i| at(i)).collect();
    assert_eq!(starts, [0.0, 8.0, 16.0, 24.0]);
    assert_eq!([texts[0], texts[10], texts[20], texts[29]], ["Herk", "het", "synk", "kun"]);
    assert_eq!(syl.iter().enumerate().filter(|(_, s)| s.melisma == Some(true)).map(|(i, _)| i).collect::<Vec<_>>(), [5, 15]);
    assert_eq!([texts[4], texts[14]], ["tiel", "kal"]);
    // held inside the word, which stays whole: tieltä's and kalveten's later syllables unstressed
    assert_eq!([&syl[6], &syl[16], &syl[17]].map(|s| (s.text.as_str(), s.nucleus.stress)), [("tä", Some(0)), ("ve", Some(0)), ("ten", Some(0))]);
    assert!(!syl[4].word_end && !syl[5].word_end && syl[6].word_end);
    // a long vowel or diphthong is one note: "taan" ends the song on the long last note
    assert_eq!(*texts.last().unwrap(), "taan");
    assert_eq!(song.notes.last().unwrap()[1], 2.0);
    // Latin script read as English would have made other syllables
    let english = chimera::phonetics::syllables::lyrics_to_syllables(song.lyrics, &chimera::phonetics::english::EnglishG2P::new());
    assert_ne!(english.iter().map(|s| s.text.as_str()).collect::<Vec<_>>(), texts);
}

#[test]
fn maamme_has_a_note_per_syllable_its_lines_on_their_phrases() {
    use chimera::phonetics::songs::DEMO_SONGS;
    let song = DEMO_SONGS.iter().find(|s| s.name == "Maamme").expect("Maamme");
    assert_eq!(song.lang, Lang::Fi);
    let syl = lyrics_to_syllables(song.lyrics);
    let texts: Vec<&str> = syl.iter().map(|s| s.text.as_str()).collect();
    assert_eq!(syl.len(), song.notes.len(), "{texts:?}");
    // each line starts where the tenor line's phrase does (the pickup at 0), and ends a phrase
    let at = |i: usize| song.notes[..i].iter().map(|n| n[1]).sum::<f64>();
    let lines = [0, 8, 14, 24, 34, 42];
    assert_eq!(lines.map(at), [0.0, 6.5, 12.5, 18.5, 25.0, 30.5]);
    assert_eq!(lines.map(|i| texts[i]), ["Oi", "soi", "Ei", "ei", "kuin", "maa"]);
    let ends: Vec<usize> = syl.iter().enumerate().filter(|(_, s)| s.phrase_end).map(|(i, _)| i).collect();
    assert_eq!(ends, [7, 13, 23, 33, 41, 47]);
    // held: laaksoa's a, ei, and rantaa's two syllables, rantaa still one word stressed on ran
    let held: Vec<usize> = syl.iter().enumerate().filter(|(_, s)| s.melisma == Some(true)).map(|(i, _)| i).collect();
    assert_eq!(held, [18, 20, 28, 30]);
    assert_eq!([texts[17], texts[19], texts[27], texts[29]], ["a", "ei", "ran", "taa"]);
    assert_eq!(syl[29].nucleus.stress, Some(0));
    assert!(!syl[27].word_end && !syl[28].word_end && syl[30].word_end);
    // a diphthong is one note (Suo, kuin, joi), and isien's ie, past the first syllable, is two
    assert_eq!([texts[3], texts[34], texts[40]], ["Suo", "kuin", "joi"]);
    assert_eq!(&texts[45..], ["i", "si", "en"]);
    assert_eq!(song.notes.last().unwrap()[1], 2.0);
}
