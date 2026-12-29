/**
 * The setting `language` (ProAnima Brand `l10n-choice`, `set-keys`): `system`,
 * the default, or a code of the brand's set. The interface's language is the
 * person's choice, else the system's language matched to the set by the brand's
 * own picker (`pickLanguage` in `src/brand/pa-lang.js`: code, alias, base
 * language — `pt-PT` gives `pt-BR`, `zh-TW` gives `zh-Hans`), else English.
 * Pure, apart from reading storage.
 */
import { matchLanguage, pickLanguage } from "../brand/pa-lang.js";
import { takeSetup, type ConsentStorage } from "./consent.ts";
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

/**
 * The setting that remembers the setup's choice already applied: its `written_at`
 * (`standard.settings["setup.handoff"]`). Not shown anywhere, and Reset settings
 * leaves it, so a reset never brings the setup's language back.
 */
export const HANDOFF_KEY = "setup.handoff";

/**
 * What the person chose in the setup's window (`standard.handoff`: setup-choice.json beside the
 * program): the language when they changed it, how the tick about statistics was left when they saw it.
 */
export interface SetupChoice { language?: string; statistics?: boolean; written_at: number }

/**
 * Applies the setup's choice once (ProAnima Brand `inst-handoff`): a
 * `written_at` not applied yet sets `language` when the set has that language
 * (read the brand's way), hands the answer about statistics to the consent
 * (`inst-statistics`), and is remembered either way; afterwards both change
 * only in settings. True when it set the language.
 */
export function applySetupChoice(choice: SetupChoice | null | undefined, storage: ConsentStorage): boolean {
  if (!choice || !Number.isSafeInteger(choice.written_at) || choice.written_at <= 0) return false;
  const stamp = String(choice.written_at);
  if (storage.getItem(HANDOFF_KEY) === stamp) return false;
  const code = typeof choice.language === "string" ? known(matchLanguage(choice.language)) : null;
  if (code) storage.setItem(LANGUAGE_KEY, code);
  if (typeof choice.statistics === "boolean") takeSetup(storage, choice.statistics, new Date(choice.written_at * 1000));
  storage.setItem(HANDOFF_KEY, stamp);
  return code !== null;
}

/** What the desktop shell found beside the program (src-tauri `setup_choice_script`); nothing in a browser. */
const setupChoiceHere = (): SetupChoice | undefined =>
  (globalThis as { __SIGNALLAB_SETUP_CHOICE__?: SetupChoice }).__SIGNALLAB_SETUP_CHOICE__;

/**
 * The stored choice (moving 1.x's first, then the setup's), `system` when there is none or storage is unavailable.
 * The language is the first setting read (App.tsx), so the setup's answer is there before the consent is.
 */
export function readLanguageChoice(): LanguageChoice {
  try {
    migrateLanguage(localStorage);
    applySetupChoice(setupChoiceHere(), localStorage);
    return parseLanguageChoice(localStorage.getItem(LANGUAGE_KEY));
  } catch {
    // localStorage can be unavailable in a locked-down webview: follow the system.
    return "system";
  }
}
