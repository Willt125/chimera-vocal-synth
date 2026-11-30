import type { Lang } from "../../wasm/engine.ts";
import type { SingLang } from "../../song/tunes.ts";
import { Chip } from "./Screen.tsx";

export interface LangChoice<T extends string> {
  value: T;
  label: string;
  name: string;
}

/** Speak's: the languages Latin-script text is read in */
export const SPEAK_LANGS: readonly LangChoice<Lang>[] = [
  { value: "en", label: "EN", name: "English" },
  { value: "tr", label: "TR", name: "Turkish" },
];

/** Sing's: every language the lyrics can be in (the song menu lists the chosen one's songs) */
export const SING_LANGS: readonly LangChoice<SingLang>[] = [
  ...SPEAK_LANGS,
  { value: "zh", label: "ZH", name: "Mandarin" },
  { value: "ja", label: "JA", name: "Japanese" },
  { value: "ko", label: "KO", name: "Korean" },
  { value: "ru", label: "RU", name: "Russian" },
];

/** The language typed words are in: chips for a screen's tools. `off` lights none (IPA input). */
export function LangPick<T extends string>(props: { langs: readonly LangChoice<T>[]; value: T; onChange: (l: T) => void; off?: boolean }) {
  return (
    <div className="lang-pick" role="group" aria-label="Language">
      {props.langs.map((l) => (
        <Chip key={l.value} on={!props.off && props.value === l.value} onClick={() => props.onChange(l.value)} title={l.name} aria-label={l.name}>
          {l.label}
        </Chip>
      ))}
    </div>
  );
}
