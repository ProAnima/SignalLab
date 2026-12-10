import { en, type Dict } from "./en.ts";
import { ru } from "./ru.ts";
import { de } from "./de.ts";
import { fr } from "./fr.ts";
import { es } from "./es.ts";
import { ptBR } from "./pt-BR.ts";
import { zhHans } from "./zh-Hans.ts";
import { ja } from "./ja.ts";
import { ko } from "./ko.ts";
import { hi } from "./hi.ts";
import { ar } from "./ar.ts";

/**
 * The languages of the interface: the studio's set (ProAnima Brand
 * `standard.languages`, `src/brand/pa-lang.js`), in its order and under its
 * codes. A language joins the set in the brand first; here it is a dictionary
 * typed `Dict` (so a missing key is a compile error) and one line — see
 * docs/develop/localization.md. Plural rules and number formats come from `Intl`
 * for the code, so nothing else needs to know the language.
 */
export interface Locale {
  /** BCP 47 code of the brand's set: picks the dictionary, `<html lang>`, plural rules and number formats. */
  code: string;
  /** The language's own name for itself, as the brand writes it (`NAMES`). */
  name: string;
  /** Two letters on the switch. */
  short: string;
  /** `rtl`: the page reads right to left (Arabic); what is data — addresses, hex, the canvas — stays left to right. */
  dir?: "rtl";
  /** The tag numbers and plural rules use, where it is not `code` (Arabic: Latin digits, as ports and addresses have). */
  intl?: string;
  dict: Dict;
}

export const LOCALES = [
  { code: "ru", name: "Русский", short: "RU", dict: ru },
  { code: "en", name: "English", short: "EN", dict: en },
  { code: "de", name: "Deutsch", short: "DE", dict: de },
  { code: "fr", name: "Français", short: "FR", dict: fr },
  { code: "es", name: "Español", short: "ES", dict: es },
  { code: "pt-BR", name: "Português (Brasil)", short: "PT", dict: ptBR },
  { code: "zh-Hans", name: "简体中文", short: "ZH", dict: zhHans },
  { code: "ja", name: "日本語", short: "JA", dict: ja },
  { code: "ko", name: "한국어", short: "KO", dict: ko },
  { code: "hi", name: "हिन्दी", short: "HI", dict: hi },
  { code: "ar", name: "العربية", short: "AR", dir: "rtl", intl: "ar-u-nu-latn", dict: ar },
] as const satisfies readonly Locale[];

export type Lang = (typeof LOCALES)[number]["code"];

/** The language every other one is written from; a text missing elsewhere falls back to it. */
export const SOURCE: Lang = "en";

export const CODES: readonly Lang[] = LOCALES.map((locale) => locale.code);

function localeOf(lang: Lang): Locale {
  return LOCALES.find((locale) => locale.code === lang) ?? LOCALES.find((locale) => locale.code === SOURCE)!;
}

export function dictOf(lang: Lang): Dict {
  return localeOf(lang).dict;
}

/** The tag `Intl` formats this language's numbers and picks its plural forms with. */
export function intlOf(lang: Lang): string {
  return localeOf(lang).intl ?? lang;
}

/** Which way the language reads. */
export function dirOf(lang: Lang): "ltr" | "rtl" {
  return localeOf(lang).dir ?? "ltr";
}
