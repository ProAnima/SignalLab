/**
 * The setting `language` (ProAnima Brand `l10n-choice`, `set-keys`): `system`,
 * the default, or a code of the brand's set. The interface's language is the
 * person's choice, else the system's language matched to the set by the brand's
 * own picker (`pickLanguage` in `src/brand/pa-lang.js`: code, alias, base
 * language — `pt-PT` gives `pt-BR`, `zh-TW` gives `zh-Hans`), else English.
 * Pure, apart from reading storage.
 */
import { matchLanguage, pickLanguage } from "../brand/pa-lang.js";
import { CODES, SOURCE, type Lang } from "./locales/index.ts";

export type LanguageChoice = Lang | "system";

/** The shared key, the same in every product (`standard.settings.language`). */
export const LANGUAGE_KEY = "language";
/** Where Signal Lab 1.x kept the choice, with the codes `pt` and `zh`. */
export const LEGACY_LANGUAGE_KEY = "signal-lab.lang";

const known = (code: string | null | undefined): Lang | null => CODES.find((lang) => lang === code) ?? null;

/** What a stored value means: a code of the set, `system`, or (anything else) `system`. */
export function parseLanguageChoice(value: string | null | undefined): LanguageChoice {
  return known(value) ?? "system";
}

/** The interface's language for a choice and the system's languages (most preferred first). */
export function chooseLanguage(choice: LanguageChoice, system: readonly string[]): Lang {
  const picked = pickLanguage({ saved: choice, system });
  return known(picked) ?? SOURCE;
}

/**
 * Moves 1.x's choice to `language` once: its code read the brand's way (`pt` is
 * `pt-BR`, `zh` is `zh-Hans`), the old key removed. A choice already under
 * `language` wins.
 */
export function migrateLanguage(storage: Pick<Storage, "getItem" | "setItem" | "removeItem">): void {
  const old = storage.getItem(LEGACY_LANGUAGE_KEY);
  if (old === null) return;
  if (storage.getItem(LANGUAGE_KEY) === null) {
    const code = known(matchLanguage(old));
    if (code) storage.setItem(LANGUAGE_KEY, code);
  }
  storage.removeItem(LEGACY_LANGUAGE_KEY);
}

/** The stored choice (moving 1.x's first), `system` when there is none or storage is unavailable. */
export function readLanguageChoice(): LanguageChoice {
  try {
    migrateLanguage(localStorage);
    return parseLanguageChoice(localStorage.getItem(LANGUAGE_KEY));
  } catch {
    // localStorage can be unavailable in a locked-down webview: follow the system.
    return "system";
  }
}
