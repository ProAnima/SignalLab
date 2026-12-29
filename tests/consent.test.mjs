// The usage statistics' consent (src/lib/consent.ts): the studio's shared keys,
// the move from Signal Lab 1.2's switch, the answer, the switch, a new install
// id after turning it off — and the wiring that keeps a hub call behind the
// answer (the engine's own gate is engine/tests/stats.rs).
import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import {
  ASKED_KEY, ENABLED_KEY, INSTALL_KEY, LEGACY_ENABLED_KEY, LEGACY_INSTALL_KEY, UNASKED,
  asksQuestion, choose, closePreviousNumber, installNumber, migrate, previousNumber, readConsent, takeSetup,
} from "../src/lib/consent.ts";
import { applySetupChoice } from "../src/lib/language.ts";

const NOW = new Date("2026-12-10T12:00:00.000Z");
const LATER = new Date("2026-12-11T08:30:00.000Z");
const ID = "0f8b3c2e-7d41-4a8e-9c3b-5e2d1a6f7b90";
const NEXT_ID = "6f1c2f0e-3a67-4d53-9a3c-0d8a4f5e7b21";
const read = (file) => readFileSync(new URL(`../${file}`, import.meta.url), "utf8");

/** localStorage, as far as the consent uses it. */
function memory(entries = {}) {
  const kept = new Map(Object.entries(entries));
  return {
    kept,
    getItem: (key) => kept.has(key) ? kept.get(key) : null,
    setItem: (key, value) => { kept.set(key, String(value)); },
    removeItem: (key) => { kept.delete(key); },
  };
}

test("the keys are ProAnima's shared ones (standard.settings), the same in every product", () => {
  assert.equal(ENABLED_KEY, "statistics.enabled");
  assert.equal(ASKED_KEY, "statistics.asked");
  assert.equal(INSTALL_KEY, "install_id");
});

test("a fresh install: the question is open and nothing may be sent", () => {
  const storage = memory();
  migrate(storage, NOW);
  assert.deepEqual(readConsent(storage), UNASKED);
  assert.equal(asksQuestion(true, readConsent(storage)), true, "the desktop app asks");
  assert.equal(asksQuestion(false, readConsent(storage)), false, "a server's page sends nothing, so it never asks");
  assert.deepEqual(readConsent(null), UNASKED, "without storage, nothing is assumed");
});

test("1.2's switch, left on by default, is no answer: the question is asked", () => {
  const storage = memory({ [LEGACY_ENABLED_KEY]: "true" });
  migrate(storage, NOW);
  assert.deepEqual(readConsent(storage), UNASKED);
  assert.equal(storage.getItem(ENABLED_KEY), null, "an old default does not become a yes");
  assert.equal(storage.getItem(LEGACY_ENABLED_KEY), null, "the old key is gone");
});

test("1.2's switch turned off stays a no, and is not asked again", () => {
  const storage = memory({ [LEGACY_ENABLED_KEY]: "false" });
  migrate(storage, NOW);
  assert.deepEqual(readConsent(storage), { enabled: false, asked: NOW.toISOString() });
  assert.equal(asksQuestion(true, readConsent(storage)), false);
  assert.equal(storage.getItem(LEGACY_ENABLED_KEY), null);
});

test("an answer already under the new keys wins over a leftover old key", () => {
  const storage = memory({ [LEGACY_ENABLED_KEY]: "false", [ENABLED_KEY]: "true", [ASKED_KEY]: NOW.toISOString() });
  migrate(storage, LATER);
  assert.deepEqual(readConsent(storage), { enabled: true, asked: NOW.toISOString() });
});

test("the install id keeps its value under its new name", () => {
  const storage = memory({ [LEGACY_INSTALL_KEY]: ID });
  migrate(storage, NOW);
  assert.equal(storage.getItem(INSTALL_KEY), ID);
  assert.equal(storage.getItem(LEGACY_INSTALL_KEY), null);
  const both = memory({ [LEGACY_INSTALL_KEY]: "old", [INSTALL_KEY]: ID });
  migrate(both, NOW);
  assert.equal(both.getItem(INSTALL_KEY), ID, "one already there stays");
});

test("a yes is a yes only with the date of the answer", () => {
  assert.deepEqual(readConsent(memory({ [ENABLED_KEY]: "true" })), UNASKED, "enabled without asked is no answer");
  assert.deepEqual(readConsent(memory({ [ENABLED_KEY]: "true", [ASKED_KEY]: "" })), UNASKED);
});

test("the answer is kept at once, with its date", () => {
  const yes = memory();
  assert.deepEqual(choose(yes, true, NOW), { enabled: true, asked: NOW.toISOString() });
  assert.equal(yes.getItem(ENABLED_KEY), "true");
  assert.equal(yes.getItem(ASKED_KEY), NOW.toISOString());
  assert.equal(asksQuestion(true, readConsent(yes)), false, "asked once");

  const no = memory();
  assert.deepEqual(choose(no, false, NOW), { enabled: false, asked: NOW.toISOString() });
  assert.equal(no.getItem(ENABLED_KEY), "false");
  assert.equal(asksQuestion(true, readConsent(no)), false, "a no is an answer too");
});

test("the switch: off drops the install id, so on again is a new install; the first answer's date stays", () => {
  const storage = memory({ [INSTALL_KEY]: ID });
  choose(storage, true, NOW);
  assert.equal(storage.getItem(INSTALL_KEY), ID, "a yes keeps the id the update check already uses");
  assert.deepEqual(choose(storage, false, LATER), { enabled: false, asked: NOW.toISOString() });
  assert.equal(storage.getItem(INSTALL_KEY), null, "turned off, the id is gone; the next one made is new");
  storage.setItem(INSTALL_KEY, "a-new-one-made-by-platform");
  choose(storage, true, LATER);
  assert.equal(storage.getItem(INSTALL_KEY), "a-new-one-made-by-platform");

  const refused = memory({ [INSTALL_KEY]: ID });
  choose(refused, false, NOW);
  assert.equal(refused.getItem(INSTALL_KEY), ID, "a no to the question leaves the update check's id alone: none was sent as statistics");
});

test("the tick in the setup's window: the studio's examples (inst-statistics, src-tauri/client/vectors/setup.json)", () => {
  const { answer } = JSON.parse(read("src-tauri/client/vectors/setup.json"));
  assert.ok(answer.length >= 7);
  for (const { statistics, before, after, ask, erase } of answer) {
    const name = JSON.stringify({ statistics, before });
    const storage = memory({ [INSTALL_KEY]: ID, [ENABLED_KEY]: String(before.enabled), ...(before.asked && { [ASKED_KEY]: NOW.toISOString() }) });
    applySetupChoice({ ...(statistics !== null && { statistics }), written_at: LATER.getTime() / 1000 }, storage);
    const consent = readConsent(storage);
    assert.deepEqual({ enabled: consent.enabled, asked: consent.asked !== null }, after, name);
    assert.equal(asksQuestion(true, consent), ask, name);
    assert.equal(storage.getItem(INSTALL_KEY), erase ? null : ID, `${name}: turned off, the next id is new`);
  }
});

test("the setup's answer is taken once and dated by the setup; later the switch decides", () => {
  const storage = memory();
  const choice = { statistics: true, written_at: LATER.getTime() / 1000 };
  applySetupChoice(choice, storage);
  assert.deepEqual(readConsent(storage), { enabled: true, asked: LATER.toISOString() });
  choose(storage, false, LATER);
  applySetupChoice(choice, storage);
  assert.equal(readConsent(storage).enabled, false, "the same file at the next start changes nothing");
});

test("a no kept from 1.2 is not overruled by the tick, whichever is read first", () => {
  const storage = memory({ [LEGACY_ENABLED_KEY]: "false" });
  takeSetup(storage, true, LATER);
  assert.equal(readConsent(storage).enabled, false);
  assert.equal(asksQuestion(true, readConsent(storage)), false);
  const impossible = memory();
  takeSetup(impossible, true, new Date(Number.MAX_SAFE_INTEGER));
  assert.deepEqual(readConsent(impossible), UNASKED, "a time no calendar has is no answer");
});

/** Every message with a dropped number closed, as at the start of a run. */
function closeAll() {
  while (previousNumber()) closePreviousNumber();
}

test("the install number is what is kept, and only when it is one", () => {
  assert.equal(installNumber(memory({ [INSTALL_KEY]: ID })), ID);
  assert.equal(installNumber(memory()), null, "none yet: no row");
  assert.equal(installNumber(memory({ [INSTALL_KEY]: "not a number of ours" })), null);
  assert.equal(installNumber(null), null, "nothing can be kept");
  assert.equal(installNumber({ getItem: () => { throw new Error("locked"); } }), null);
});

test("turned off, the dropped number is shown until its message is closed, and is kept nowhere (stat-number-old)", () => {
  closeAll();
  const storage = memory({ [INSTALL_KEY]: ID });
  choose(storage, true, NOW);
  assert.equal(previousNumber(), null, "a yes drops nothing");
  choose(storage, false, LATER);
  assert.equal(previousNumber(), ID);
  assert.equal(installNumber(storage), null);
  assert.ok(![...storage.kept].flat().some((text) => text.includes(ID)), "not in the settings");
  storage.setItem(INSTALL_KEY, NEXT_ID);
  assert.equal(previousNumber(), ID, "the next number does not close the message");
  choose(storage, false, LATER);
  assert.equal(previousNumber(), ID, "a second no drops nothing more");
  closePreviousNumber();
  assert.equal(previousNumber(), null);
  assert.equal(installNumber(storage), NEXT_ID);
});

test("off, on and off again before the message is closed: both numbers are shown, the later one first", () => {
  closeAll();
  const storage = memory({ [INSTALL_KEY]: ID });
  choose(storage, true, NOW);
  choose(storage, false, NOW);
  storage.setItem(INSTALL_KEY, NEXT_ID);
  choose(storage, true, LATER);
  choose(storage, false, LATER);
  assert.equal(previousNumber(), NEXT_ID);
  closePreviousNumber();
  assert.equal(previousNumber(), ID);
  closePreviousNumber();
  assert.equal(previousNumber(), null);
});

test("no message where no number was dropped", () => {
  closeAll();
  const none = memory();
  choose(none, true, NOW);
  choose(none, false, LATER);
  assert.equal(previousNumber(), null, "there was no number");
  const refused = memory({ [INSTALL_KEY]: ID });
  choose(refused, false, NOW);
  assert.equal(previousNumber(), null, "a no to the question leaves the number as it is");
});

test("the setup's unticked box: the number it dropped is shown in this run (inst-statistics)", () => {
  closeAll();
  const choice = { statistics: false, written_at: LATER.getTime() / 1000 };
  const agreed = memory({ [INSTALL_KEY]: ID, [ENABLED_KEY]: "true", [ASKED_KEY]: NOW.toISOString() });
  applySetupChoice(choice, agreed);
  assert.equal(previousNumber(), ID);
  assert.ok(![...agreed.kept].flat().some((text) => text.includes(ID)), "not in the settings");
  closePreviousNumber();
  applySetupChoice(choice, agreed);
  assert.equal(previousNumber(), null, "the same file at the next start shows nothing");
  const unasked = memory({ [INSTALL_KEY]: ID });
  applySetupChoice(choice, unasked);
  assert.equal(previousNumber(), null, "nothing was on: the number stays");
  assert.equal(installNumber(unasked), ID);
});

test("without storage the answer holds for the session", () => {
  assert.deepEqual(choose(null, true, NOW), { enabled: true, asked: NOW.toISOString() });
  const broken = { getItem: () => null, setItem: () => { throw new Error("full"); }, removeItem: () => {} };
  assert.deepEqual(choose(broken, false, NOW), { enabled: false, asked: NOW.toISOString() });
});

test("the wiring: the shell hears both the answer and the switch, and 1.2's default is gone", () => {
  const updates = read("src/lib/updates.tsx");
  assert.match(updates, /configureStats\(stats\.enabled, stats\.asked !== null, channel\)/, "the shell is told whether the person was asked, and the channel");
  assert.doesNotMatch(updates, /signal-lab\.stats\.enabled/, "no switch on by default");
  const platform = read("src/lib/platform.ts");
  assert.match(platform, /tauriInvoke\("stats_configure", \{ installId: installId\(\), enabled, asked, channel \}\)/);
  assert.match(read("src-tauri/src/lib.rs"), /stats\.configure\(install_id\.as_deref\(\), enabled, asked\)/);
  assert.match(read("engine/src/stats.rs"), /if settings\.asked && settings\.enabled \{/, "the engine sends only after a yes");
  // The question is the first launch's last card; the switch is in About's Privacy.
  const onboarding = read("src/components/Onboarding.tsx");
  assert.match(onboarding, /t\("consent\.no"\)/);
  assert.match(onboarding, /t\("consent\.yes"\)/);
  // The switch sits in the settings window's Privacy, after Updates (set-order; tests/settings.test.mjs).
  const settings = read("src/components/SettingsDialog.tsx");
  assert.match(settings, /const privacy = <div className="settings-group">[^]*settings\.statistics\.enabled\.label[^]*role="switch"[^]*const advanced =/);
  // Right under it the install number, or the one just dropped in its place: never both. The studio's address is on screen, not in a tip.
  assert.match(settings, /role="switch"[^>]*updates\.stats\.enabled[^]*<\/label>\s*<InstallNumber \{\.\.\.updates\.numbers\}/);
  const number = read("src/components/InstallNumber.tsx");
  assert.match(number, /\{previous \? <div className="install-previous">[^]*settings\.install_id\.old"[^]*<p>\{t\("settings\.install_id\.old_hint", \{ email: CONTACT \}\)\}<\/p>[^]*: current && <div className="settings-row">/);
});
