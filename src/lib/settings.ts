/**
 * The settings window's shape (ProAnima Brand `set-order`, `set-keys`,
 * `set-defaults`): its sections in the studio's order, the ones Signal Lab has
 * something to show in, and the shared keys its settings are kept under. Pure,
 * apart from the storage it is handed.
 */
import { LANGUAGE_KEY } from "./language.ts";

/** `sound.signals` (the shared key): a run's outcome heard, on by default (lib/system.tsx reads it). */
export const SOUND_SIGNALS_KEY = "sound.signals";

/**
 * The studio's sections, in its order (`standard.sections`). Signal Lab leaves
 * out what it has nothing to show in: Appearance (one palette, dark only),
 * its own sections (its settings live on its screens), Account and licence
 * (no account, no licence).
 */
export const SECTION_ORDER = ["general", "appearance", "product", "hotkeys", "account", "updates", "privacy", "advanced", "about"] as const;
export type SectionId = (typeof SECTION_ORDER)[number];

/** The sections shown here: `desktop` is the desktop app, where updates and statistics live. */
export function sectionsFor(desktop: boolean): SectionId[] {
  const shown: Record<SectionId, boolean> = {
    general: true,
    appearance: false,
    product: false,
    hotkeys: true,
    account: false,
    // A server says how it is updated; the desktop app updates itself.
    updates: true,
    // A server's page sends nothing anywhere: nothing to show.
    privacy: desktop,
    advanced: true,
    about: true,
  };
  return SECTION_ORDER.filter((id) => shown[id]);
}

/** `updates.auto` (the shared key): look for updates on its own, once a day. */
export const UPDATES_AUTO_KEY = "updates.auto";
/** `updates.channel` (the shared key): the release channel looked on, `stable` by default. */
export const UPDATES_CHANNEL_KEY = "updates.channel";
export type Channel = "stable" | "beta";

/** Where Signal Lab 1.x kept it. */
export const LEGACY_UPDATES_AUTO_KEY = "signal-lab.updates.auto";

type Storage = Pick<globalThis.Storage, "getItem" | "setItem" | "removeItem">;

/** Moves 1.x's `signal-lab.updates.auto` to `updates.auto` once; a value already there wins. */
export function migrateSettings(storage: Storage): void {
  const old = storage.getItem(LEGACY_UPDATES_AUTO_KEY);
  if (old === null) return;
  if (storage.getItem(UPDATES_AUTO_KEY) === null && (old === "true" || old === "false")) storage.setItem(UPDATES_AUTO_KEY, old);
  storage.removeItem(LEGACY_UPDATES_AUTO_KEY);
}

/**
 * The settings *Reset settings* (Advanced) puts back to the studio's defaults:
 * the language follows the system, updates are looked for on their own, on the
 * stable channel, and the sound signals are on. It
 * leaves the person's data alone (signals, experiments, emulators) and their
 * answer about statistics, which is a privacy decision, not a preference.
 */
export const RESET_KEYS = [LANGUAGE_KEY, UPDATES_AUTO_KEY, UPDATES_CHANNEL_KEY, SOUND_SIGNALS_KEY] as const;

export function resetSettings(storage: Storage): void {
  for (const key of RESET_KEYS) storage.removeItem(key);
}
