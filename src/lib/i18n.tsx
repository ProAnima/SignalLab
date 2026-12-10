import {
  createContext, useCallback, useContext, useEffect, useMemo, useState,
  type ReactNode,
} from "react";
import { en, type TKey } from "./locales/en";
import { dictOf, dirOf, intlOf, LOCALES, type Lang } from "./locales/index";
import { format, type Params } from "./translate";
import { chooseLanguage, LANGUAGE_KEY, readLanguageChoice, type LanguageChoice } from "./language";
import { setFormatLanguage } from "./format";

export type { TKey, Lang, LanguageChoice };

/** The languages, for the switch, in the brand's order: code, own name, two letters, which way it reads. */
export const LANGS = LOCALES.map((locale) => ({ code: locale.code, label: locale.name, short: locale.short, dir: dirOf(locale.code) }));

/**
 * Any dictionary key, or free text. Console lines carry raw error strings from
 * the engine, which are not translatable — `t` passes unknown keys through
 * unchanged, so both work. The `& {}` keeps autocomplete alive for real keys.
 */
export type TextKey = TKey | (string & {});

export type Translate = (key: TextKey, params?: Params) => string;

/** The system's languages, most preferred first. */
const systemLanguages = (): readonly string[] => (navigator.languages?.length ? navigator.languages : [navigator.language ?? ""]);

/** `t` for one language, outside React too (tests, one-off texts). */
export function translator(lang: Lang): Translate {
  const dict = dictOf(lang) as Record<string, string | undefined>;
  const source = en as Record<string, string | undefined>;
  // Unknown key → the source language, then the key itself (which is how raw
  // engine strings pass through untouched).
  const intl = intlOf(lang);
  return (key, params) => format(dict[key] ?? source[key] ?? key, params, intl);
}

interface I18n {
  /** The language the interface is in. */
  lang: Lang;
  /** The setting `language`: a code, or `system` to follow the system's language. */
  choice: LanguageChoice;
  setLang: (choice: LanguageChoice) => void;
  t: Translate;
}

const Ctx = createContext<I18n | null>(null);

export function I18nProvider({ children }: { children: ReactNode }) {
  const [choice, setChoice] = useState<LanguageChoice>(readLanguageChoice);
  const [system, setSystem] = useState(systemLanguages);
  const lang = chooseLanguage(choice, system);

  // Following the system: a language changed there applies here at once.
  useEffect(() => {
    const changed = () => setSystem(systemLanguages());
    window.addEventListener("languagechange", changed);
    return () => window.removeEventListener("languagechange", changed);
  }, []);

  useEffect(() => {
    document.documentElement.lang = lang;
    // A right-to-left language mirrors the page; styles/rtl.css keeps the data in it left to right.
    document.documentElement.dir = dirOf(lang);
  }, [lang]);

  const setLang = useCallback((next: LanguageChoice) => {
    try {
      localStorage.setItem(LANGUAGE_KEY, next);
    } catch {
      // Preference just won't persist; switching still works this session.
    }
    setChoice(next);
  }, []);

  const t = useMemo(() => translator(lang), [lang]);
  // Before the children render, so their numbers and sizes are in this language.
  setFormatLanguage(intlOf(lang), { b: t("unit.b"), kb: t("unit.kb"), mb: t("unit.mb"), gb: t("unit.gb") });

  const value = useMemo(() => ({ lang, choice, setLang, t }), [lang, choice, setLang, t]);
  return <Ctx.Provider value={value}>{children}</Ctx.Provider>;
}

export function useI18n(): I18n {
  const ctx = useContext(Ctx);
  if (!ctx) throw new Error("useI18n must be used within I18nProvider");
  return ctx;
}

/** Shorthand for the common case of only needing the translate function. */
export function useT(): Translate {
  return useI18n().t;
}
