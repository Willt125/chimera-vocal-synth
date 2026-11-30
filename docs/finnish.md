# Finnish

Speak and Sing read Finnish once you choose it: **FI**, next to EN and TR. It is one setting
for both tabs, kept on the device with Sing's words. Finnish is written in Latin letters, so the
lyrics router can't tell it from English by script
([language-front-ends.md](language-front-ends.md)); English stays the default. Toned pinyin,
Hangul, Cyrillic and Han characters in the same lyrics still go to their own front ends. The demo
songs **Narvan marssi** and **Maamme** are in Finnish and choose FI themselves.

`crates/chimera/src/phonetics/finnish.rs` reads the spelling by rule, with no dictionary, onto
the existing inventory (no new sounds). Finnish spelling is close to one letter per sound; what
needs care is length, which tells *tuli* (fire), *tuuli* (wind) and *tulli* (customs) apart.

## Writing it

- Type it as you'd write it: ä ö, and å in Swedish names. A doubled letter is one long sound.
- In Sing, a note is a syllable: words split where Finnish spelling splits them (kart-ta,
  kaa-pu, lu-ki-o). A long vowel or a diphthong is one note's vowel, and a long consonant is sung
  on both sides of the split: the first note closes on it, the next opens with it (tul-li,
  ken-gät).
- `~` inside a word holds the syllable it falls in onto the next note, and the word is still read
  whole: `tiel~tä` holds *tiel* over two notes (its l closes the second) and sings *tä* on the
  third, still one word with one stress. `-` or `~` alone holds the word before it, before a comma
  too (`kukkulaa ~,`). Hyphens split a word your way.
- An apostrophe makes a syllable break, as in Finnish spelling (*vaa'an*).
- Numbers are read out in Speak ("25 000" → "kaksi kymmentä viisi tuhatta", below).

## What it does

| | |
|---|---|
| Vowels | a ä e i o ö u y are [ɑ æ e i o ø u y]; å is a long [oː]. Unstressed vowels don't reduce |
| Long sounds | one sound, not two. A long vowel lasts `LONG_NUCLEUS` = 2.0 times a short one in speech (Lehtonen 1970, p. 90: V:VV 1:2.00 in the first syllable). A long consonant takes its own measured ratio (Lehtonen's table 6): r 2.78, l 2.58, n 2.39, m 2.12, t 2.10, k 2.09, s 2.02, p 1.87, others 2.24 |
| Diphthongs | any vowel + i; au eu iu ou ey iy äy öy, but in a later syllable not before a final s (rakkaus rak-ka-us). These fall: the first vowel holds the note. ie uo yö, only in the first syllable (tie, suo, yö; lukio is lu-ki-o), rise: a 50 ms glide on the beat, then the second vowel holds the note (Kahara 2010). Two other vowels side by side are two syllables (ko-e) |
| p t k | unaspirated |
| r, v | r is a trill; v (and w) is [ʋ] |
| n | [ŋ] before k (kenkä), [m] before p b m (menenpä; *Ahvenanmaa* has one long [mː]). ng is a long [ŋː], gn is [ŋn] (magneetti) |
| h | breathy [ɦ] between vowels and before a voiced consonant (raha, vihma, tehdä); before a voiceless one, [x] after a back vowel and [ç] after i or y (mahti, lyhty); [h] elsewhere |
| Loan letters | b d f g as written; c is [k], or [s] before e i y; q [k], x [ks], z [ts], š [ʃ], ž [ʒ] |
| Stress | primary on the first syllable. Secondary on each later odd-numbered one (the 3rd, the 5th…) unless it is the word's last, and a light one passes it on to a heavy next one: ómenanàmme but ómenànani. A syllable is heavy with a long vowel, a diphthong or a consonant closing it |
| Intonation | statement for every phrase: a Finnish question doesn't rise (Kahara 2010) |
| Speech timing | the duration rules are English's (Klatt). Each Finnish sound is scaled to what Lehtonen measured in his frame sentence "Tätäkö ___ tarkoittaa?": a stressed short vowel 76 ms where the rules gave 112–172, a single r 45 ms where they gave 103, and each diphthong its own length from his table 5 |

Speech splits a falling diphthong's time 55/45 between its vowels and a rising one's 30/70.

### How close the timing is

`speech_takes_finnish_lengths_in_lehtonens_frame` in `crates/chimera/tests/finnish.rs` plans each
test word in his frame and compares it with his tables:

| | Measured (Lehtonen 1970) | Planned |
|---|---|---|
| stressed short vowel, /pVppVV/ (8 vowels) | 76 ms | 76, within 1% |
| single and long consonant, /pa_a/ (p t k s m n l r) | table 6 | within 1% |
| single h j v d | table 6 | within 1% |
| diphthong, whole (9) | table 5 | within 1% |
| long first vowel, *paapa* | 169 | 152 (not fitted: 2.0 × 76; his table 2's own ratio is 2.22) |
| short vowel after a long syllable, *paapa* | 44 | within 25% (not fitted) |

## Numbers

Speak reads digits out before anything else (Wikipedia, "Finnish numerals"):

- 11–19 add *toista*.
- Tens, hundreds and thousands above one take the partitive: kaksi kymmentä, kaksi sataa, kaksi
  tuhatta.
- One hundred and one thousand stand alone: *sata*, *tuhat*.
- *miljoona* and *miljardi* take the same pattern.
- A trillion and up is read digit by digit.
- Spaces group digits in threes ("32 534 756"), but only after a first group of one to three
  digits, so "vuonna 1990 100" stays two numbers.
- A comma between digits is the decimal comma, *pilkku*.

Each part is said as a word of its own: "3721" is *kolme tuhatta seitsemän sataa kaksi kymmentä
yksi*. Finnish writes that as one word, but a number's parts each take stress on their first
syllable, as a compound's do, and one twelve-syllable word would put it on alternate syllables
instead.

## The demo songs

**Narvan marssi** is the first half of the first stanza (four lines, 37 notes, 53 bpm):

- **Tune:** anonymous, in print by 1797.
- **Words:** Erik Gustaf Geijer's (1818), in Alpo Noponen's Finnish (Noponen died in 1927), as
  printed by vahvike.fi.
- **Notes:** the melody line of a TTBB version of Heikki Varis's SATB setting, without the
  harmony.
- **Held notes:** *tiel~tä* and *kal~veten* each hold their first syllable across an eighth-note
  pair, placed by ear
  (tie-el-tä): the score doesn't show where.

**Maamme** is the first stanza, six lines, 48 notes at 65 bpm. The repeat of its second half is
left out.

- **Tune:** Fredrik Pacius (1848).
- **Words:** Paavo Cajander's Finnish (1889) of Johan Ludvig Runeberg's "Vårt land".
- **Notes:** the tenor line of a TBB setting (tenor, baritone, bass), which carries the tune.
- **Commas:** they come only at the line ends. Each comma starts a phrase with a breath of its own,
  and *Oi maamme, Suomi,* would breathe after an eighth note.
- **Held notes:** *laaksoa ~*, *ei ~* and *ran~taa ~* hold where the tune has more notes than the
  words have syllables.

## Sources

The papers are copyrighted and kept out of git (`refs/` is ignored). The rules cite them where
they're used.

- Lehtonen, J. (1970). *Aspects of Quantity in Standard Finnish*. Durations: tables 2, 5 and 6, and
  the V:VV ratio on p. 90.
- Kahara, T. (2010). Finnish lyric diction. *Journal of Singing*, September 2010. Sung diphthong
  division, statement intonation.
- Suomi, K., Toivanen, J. & Ylitalo, R. (2008). *Finnish Sound Structure*. Letters to sounds.
- Wikipedia: "Finnish phonology" (h, n assimilation, quantity-sensitive secondary stress),
  "Finnish orthography" (å, gn), "Finnish numerals".

## Not yet

Nothing has been checked by a Finnish ear yet. Known gaps:

- **Border gemination:** after certain words and endings, Finnish lengthens the next word's first
  consonant (*sade jatkuu* is said *sadejjatkuu*). Wikipedia lists the trigger classes.
- **Word joins:** no soft glottal catch where a word ending in a consonant meets one starting with
  a vowel (*sorron alle*), and n doesn't take the place of the next word's first consonant (*sen
  kanssa* [seŋ kɑnssɑ]).
- **Compound stress:** a compound's later parts take no stress of their own (*Ahvenanmaa* should
  stress *maa*); that needs a word list. Function words (ja, on) take a word's stress.
- **Lengths:** a long vowel isn't shortened before a long consonant (about 14% in Doty et al.
  2007), the half-long vowel of a second syllable isn't modelled, and a long first vowel is 152 ms
  where Lehtonen measured 169.
- **Diphthongs on short notes:** a diphthong on a quarter note or shorter still holds one vowel;
  singers divide it more evenly.
- **Sounds:** Finnish s is retracted, between English s and sh, which needs a calibration change.
  qu and sh are read letter by letter: as [kʋ] and [ʃ] they'd break sung spelling splits and
  misread compounds (*mieshenkilö*).
- **Numbers:** no ordinals ("5." *viides*), no inflected forms (*kahdessatoista*), and dots don't
  group digits (they'd clash with dates).
- No scramble-test or Whisper material in Finnish yet.
