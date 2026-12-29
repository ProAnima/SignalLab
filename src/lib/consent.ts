/**
 * The usage statistics' consent (ProAnima Brand, `stat-consent` and
 * `stat-switch`): what the person answered, kept under the studio's shared
 * setting keys (`set-keys`), the same in every product. Pure, so it is tested
 * without a browser (tests/consent.test.mjs); `lib/updates.tsx` holds it while
 * the app runs, `components/Onboarding.tsx` asks the question and About's
 * Privacy has the switch.
 *
 * Nothing is sent until the person has answered: `statistics.asked` holds when
 * (ISO 8601), `statistics.enabled` what. The 1.2 switch
 * (`signal-lab.stats.enabled`, on by default) is read once and removed: its
 * default was never an answer, so only an unticked box is kept, as a no.
 * On Windows the setup's window asks first (`takeSetup`).
 */

/** Whether the app may send (`standard.settings`; default off). */
export const ENABLED_KEY = "statistics.enabled";
/** When the person answered, ISO 8601; missing until then. */
export const ASKED_KEY = "statistics.asked";
/** This install's random UUID: the update check's `X-Install-Id`, and the statistics' install. */
export const INSTALL_KEY = "install_id";
/** Signal Lab 1.2's switch in About, on by default. */
export const LEGACY_ENABLED_KEY = "signal-lab.stats.enabled";
/** Signal Lab 1.2's install id. */
export const LEGACY_INSTALL_KEY = "signal-lab.installId";

/** What an install id looks like: anything else kept under its key is none. */
const UUID = /^[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}$/;

/** The part of storage the consent uses (localStorage, or a stand-in in tests). */
export interface ConsentStorage {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
  removeItem(key: string): void;
}

export interface Consent {
  /** The person said yes (and has not turned it off since). */
  enabled: boolean;
  /** When the person answered; null while the question is open. */
  asked: string | null;
}

/** The question is open: nothing is sent, and the app asks once. */
export const UNASKED: Consent = { enabled: false, asked: null };

/**
 * The settings of an older Signal Lab under today's keys, once: an unticked
 * *Send anonymous usage statistics* is a no already given; a ticked one (the
 * default every install had) is no answer, so the question is asked. The
 * install id keeps its value under its new name.
 */
export function migrate(storage: ConsentStorage, now: Date): void {
  const legacy = storage.getItem(LEGACY_ENABLED_KEY);
  if (legacy !== null) {
    if (storage.getItem(ASKED_KEY) === null && legacy === "false") {
      storage.setItem(ENABLED_KEY, "false");
      storage.setItem(ASKED_KEY, now.toISOString());
    }
    storage.removeItem(LEGACY_ENABLED_KEY);
  }
  const id = storage.getItem(LEGACY_INSTALL_KEY);
  if (id !== null) {
    if (storage.getItem(INSTALL_KEY) === null) storage.setItem(INSTALL_KEY, id);
    storage.removeItem(LEGACY_INSTALL_KEY);
  }
}

/** What is kept: a yes counts only with the date of the answer beside it. */
export function readConsent(storage: ConsentStorage | null): Consent {
  if (!storage) return UNASKED;
  try {
    const asked = storage.getItem(ASKED_KEY) || null;
    return { enabled: asked !== null && storage.getItem(ENABLED_KEY) === "true", asked };
  } catch {
    return UNASKED;
  }
}

/** This install's number as it is kept, which Privacy shows (`stat-number`); null when there is none. */
export function installNumber(storage: ConsentStorage | null): string | null {
  try {
    const kept = storage?.getItem(INSTALL_KEY);
    return kept && UUID.test(kept) ? kept : null;
  } catch {
    return null;
  }
}

/**
 * The install numbers that turning the statistics off has dropped in this run, the
 * latest last: what was sent is under them, and Privacy shows them until the person
 * closes the message (`stat-number-old`). In memory only: never in storage, a log
 * or anything sent.
 */
const dropped: string[] = [];

/** The dropped number to show now, the latest one not closed yet; null when there is none. */
export const previousNumber = (): string | null => dropped[dropped.length - 1] ?? null;

/** The person closed the message with it. One dropped before it, not closed either, is next. */
export function closePreviousNumber(): void {
  dropped.pop();
}

/**
 * The person's choice, from the question or from the switch in Privacy: kept
 * at once. The first answer's date stays. Turned off, the install id is
 * dropped, so the next one made (by the update check or the statistics turned
 * on again) is a new install the studio cannot tie to the old one; the person
 * still sees the old one (`previousNumber`).
 */
export function choose(storage: ConsentStorage | null, enabled: boolean, now: Date): Consent {
  const before = readConsent(storage);
  const asked = before.asked ?? now.toISOString();
  if (!storage) return { enabled, asked };
  try {
    if (before.enabled && !enabled) {
      const number = installNumber(storage);
      storage.removeItem(INSTALL_KEY);
      if (number) dropped.push(number);
    }
    storage.setItem(ENABLED_KEY, String(enabled));
    storage.setItem(ASKED_KEY, asked);
  } catch {
    // Not kept: it holds for this session, and the question comes again next time.
  }
  return { enabled, asked };
}

/**
 * How the tick about statistics was left in the setup's window (`inst-statistics`), taken once
 * with the rest of the setup's choice (`language.ts`, applySetupChoice). Left on, it is a yes
 * dated `at`, and the app asks nothing; it never overrules an answer given here, 1.2's unticked
 * box included. Taken off, it turns statistics off; with no answer here yet the question stays
 * open. The studio's examples: src-tauri/client/vectors/setup.json.
 */
export function takeSetup(storage: ConsentStorage, statistics: boolean, at: Date): void {
  migrate(storage, new Date());
  const { enabled, asked } = readConsent(storage);
  // A time no calendar has is not the setup's: the question stays open.
  if (statistics ? asked === null && !Number.isNaN(at.getTime()) : enabled) choose(storage, statistics, at);
}

/** The question is asked where statistics could be sent (the desktop app) and only while it is open. */
export const asksQuestion = (desktop: boolean, consent: Consent) => desktop && consent.asked === null;
