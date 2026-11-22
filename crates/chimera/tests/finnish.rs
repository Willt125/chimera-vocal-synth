//! Finnish: the diphthongs the planner knows for it (falling, closing fully, long nuclei).
use chimera::anatomy::human::BodyMix;
use chimera::phonetics::durations::LONG_NUCLEUS;
use chimera::phonetics::planner::{PhraseInput, PlanOptions, diphthong_parts, expand, held_vowel, is_rising, is_vowel, offglide, plan_phrases, vowel_artic};
use chimera::phonetics::sing::{SongOptions, SungNote, plan_song};
use chimera::phonetics::{Segment, Syllable};

/// Finnish's 18 diphthongs, as its front end writes them, and the two vowels each moves between.
const DIPHTHONGS: [(&str, &str, &str); 18] = [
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
    ("ie̯", "i", "e"),
    ("uo̯", "u", "o"),
    ("yø̯", "y", "ø"),
];

#[test]
fn finnish_diphthongs_are_falling_pairs_of_calibrated_vowels() {
    for (d, a, b) in DIPHTHONGS {
        // every key ends in the non-syllabic mark, so none can be typed in IPA or meet another language's
        assert!(d.ends_with('\u{32F}'), "{d}");
        assert_eq!(expand(d), Some(&[a, b][..]), "{d}");
        assert!(!is_rising(d), "{d} is falling");
        assert_eq!(diphthong_parts(d), Some((a, b)), "{d}");
        assert_eq!(held_vowel(d), a, "{d} holds its first vowel");
        assert_eq!(offglide(d), Some(b), "{d} glides to its second");
        for body in [BodyMix::MALE, BodyMix::FEMALE, BodyMix::CHILD] {
            assert!(is_vowel(d, body) && vowel_artic(a, body).is_some() && vowel_artic(b, body).is_some(), "{d}");
        }
    }
    // Mandarin's rising uo is untouched beside Finnish's falling one
    assert!(is_rising("uo") && !is_rising("uo̯"));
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
    // twice its first vowel alone in the same place (Lehtonen 1970: V:VV 1:2.00 in the first syllable)
    for (d, a, _) in DIPHTHONGS {
        let (long, short) = (nucleus_span(d), nucleus_span(a));
        assert!((long / short - LONG_NUCLEUS).abs() < 1e-6, "{d}: {long} vs {a}: {short}");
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
