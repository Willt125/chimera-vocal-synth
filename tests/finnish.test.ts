/**
 * Finnish through the page's path: the wasm calls Speak and Sing make, and the words Speak shows
 * at the mouth.
 */
import { describe, expect, test } from "bun:test";
import { initEngine } from "./harness.ts";

await initEngine();
const { finnishPhrases, lyricsToSyllables, planPhrases } = await import("../src/wasm/engine.ts");
const { wordSpans } = await import("../src/ui/words.ts");
const male = { female: 0, child: 0 };

describe("Finnish", () => {
  test("text becomes statement phrases with Finnish sounds and first-syllable stress", () => {
    const phrases = finnishPhrases("Hyvää huomenta, mitä kuuluu?");
    expect(phrases.length).toBe(2);
    expect(phrases[0].segments.map((s) => s.ipa).join("")).toBe("hyʋæhu̯omentɑ");
    expect(phrases[0].segments.find((s) => s.stress === 1)?.ipa).toBe("y");
    // a Finnish question doesn't rise
    expect(phrases.map((p) => p.intonation)).toEqual(["statement", "statement"]);
  });

  test("a long sound is one sound, longer than a short one, and every sound has Finnish tempo", () => {
    const [tuli, tuuli] = ["tuli", "tuuli"].map((w) => finnishPhrases(w)[0].segments);
    expect(tuuli.map((s) => s.ipa)).toEqual(["t", "u", "l", "i"]);
    expect(tuuli[1].length! / tuli[1].length!).toBeCloseTo(2, 9);
    expect(tuli.every((s) => typeof s.length === "number")).toBe(true);
  });

  test("numbers are read out, a word per part, and Speak shows those words", () => {
    const phrases = finnishPhrases("Meitä on 25 000.");
    expect(phrases[0].words).toEqual(["meitä", "on", "kaksi", "kymmentä", "viisi", "tuhatta"]);
  });

  test("each word gets its span in the plan", () => {
    const phrases = finnishPhrases("Tänään on kaunis päivä.");
    const plan = planPhrases(phrases, { body: male, t0: 0 });
    const words = wordSpans(phrases, plan);
    expect(words.map((w) => w.text)).toEqual(["tänään", "on", "kaunis", "päivä"]);
    for (let i = 1; i < words.length; i++) expect(words[i].t0).toBeGreaterThanOrEqual(words[i - 1].t1 - 1e-9);
  });

  test("lyrics in FI become Finnish syllables; other scripts still go to their own front ends", () => {
    const syl = lyricsToSyllables("Hyvää yötä 빵 дом", "fi");
    expect(syl.map((s) => s.text)).toEqual(["Hy", "vää", "yö", "tä", "빵", "дом"]);
    expect(syl[1].wordEnd).toBe(true);
    // sung, a note sets the lengths
    expect(syl.every((s) => s.nucleus.length === undefined)).toBe(true);
  });
});
