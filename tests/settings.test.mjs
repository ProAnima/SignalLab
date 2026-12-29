// The settings window against ProAnima Brand's standard (src/brand/standard.json):
// the studio's sections in its order, its shared keys and defaults, and what
// Reset settings touches.
import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { LEGACY_UPDATES_AUTO_KEY, RESET_KEYS, SECTION_ORDER, UPDATES_AUTO_KEY, migrateSettings, resetSettings, sectionsFor } from "../src/lib/settings.ts";
import { HANDOFF_KEY, LANGUAGE_KEY, applySetupChoice } from "../src/lib/language.ts";
import { ASKED_KEY, ENABLED_KEY } from "../src/lib/consent.ts";
import { aboutDetails, legalPage, productSite, releaseNotes, COPYRIGHT, SUPPORT } from "../src/lib/about.ts";

const standard = JSON.parse(readFileSync(new URL("../src/brand/standard.json", import.meta.url), "utf8"));
const brand = JSON.parse(readFileSync(new URL("../src/brand/brand.json", import.meta.url), "utf8"));

const store = (entries = {}) => {
  const map = new Map(Object.entries(entries));
  return { map, getItem: (key) => map.get(key) ?? null, setItem: (key, value) => map.set(key, String(value)), removeItem: (key) => map.delete(key) };
};

test("the sections are the studio's, in its order; the empty ones are left out", () => {
  assert.deepEqual([...SECTION_ORDER], standard.sections.map((section) => section.id));
  assert.deepEqual(sectionsFor(true), ["general", "hotkeys", "updates", "privacy", "advanced", "about"]);
  assert.deepEqual(sectionsFor(false), ["general", "hotkeys", "updates", "advanced", "about"], "a server's page sends nothing: no Privacy");
});

test("settings are kept under the studio's shared keys, with its defaults", () => {
  for (const key of [LANGUAGE_KEY, UPDATES_AUTO_KEY, ENABLED_KEY, ASKED_KEY]) assert.ok(standard.settings[key], `${key} is a shared key`);
  assert.equal(standard.settings[LANGUAGE_KEY].default, "system");
  assert.equal(standard.settings[UPDATES_AUTO_KEY].default, true);
  assert.equal(standard.settings[ENABLED_KEY].default, false);
  // The section each shared setting lives in is one Signal Lab shows.
  for (const key of [LANGUAGE_KEY, UPDATES_AUTO_KEY, ENABLED_KEY]) assert.ok(sectionsFor(true).includes(standard.settings[key].section), key);
  const dialog = readFileSync(new URL("../src/components/SettingsDialog.tsx", import.meta.url), "utf8");
  assert.match(dialog, /const general = <>[^]*settings\.language\.label/, "the language in General");
  assert.match(dialog, /const updatesSection =[^]*settings\.updates\.auto\.label/, "the automatic check in Updates");
  assert.match(dialog, /const privacy = <div className="settings-group">[^]*settings\.statistics\.enabled\.label[^]*role="switch"[^]*const advanced =/, "the statistics in Privacy");
});

test("1.x's automatic check moves to updates.auto once", () => {
  const off = store({ [LEGACY_UPDATES_AUTO_KEY]: "false" });
  migrateSettings(off);
  assert.equal(off.map.get(UPDATES_AUTO_KEY), "false");
  assert.ok(!off.map.has(LEGACY_UPDATES_AUTO_KEY));
  const kept = store({ [LEGACY_UPDATES_AUTO_KEY]: "false", [UPDATES_AUTO_KEY]: "true" });
  migrateSettings(kept);
  assert.equal(kept.map.get(UPDATES_AUTO_KEY), "true", "a value under the shared key wins");
});

test("the language picked in the setup's window is applied once, by its written_at (inst-handoff)", () => {
  assert.equal(standard.handoff.setting, HANDOFF_KEY, "the brand's key");
  assert.ok(standard.settings[HANDOFF_KEY], `${HANDOFF_KEY} is a shared key`);
  assert.ok(!RESET_KEYS.includes(HANDOFF_KEY), "a reset never brings the setup's language back");
  const storage = store({ [LANGUAGE_KEY]: "system" });
  assert.equal(applySetupChoice({ language: "ru", written_at: 1766000000 }, storage), true);
  assert.equal(storage.map.get(LANGUAGE_KEY), "ru");
  assert.equal(storage.map.get(HANDOFF_KEY), "1766000000");
  // The person changes it in settings; the same file at the next start changes nothing.
  storage.setItem(LANGUAGE_KEY, "de");
  assert.equal(applySetupChoice({ language: "ru", written_at: 1766000000 }, storage), false);
  assert.equal(storage.map.get(LANGUAGE_KEY), "de");
  // A later setup's new choice is applied, read the brand's way (pt is pt-BR).
  assert.equal(applySetupChoice({ language: "pt", written_at: 1766100000 }, storage), true);
  assert.equal(storage.map.get(LANGUAGE_KEY), "pt-BR");
  // A language outside the set is remembered as seen and leaves the choice alone.
  assert.equal(applySetupChoice({ language: "xx", written_at: 1766200000 }, storage), false);
  assert.equal(storage.map.get(LANGUAGE_KEY), "pt-BR");
  assert.equal(storage.map.get(HANDOFF_KEY), "1766200000");
  for (const bad of [null, undefined, { language: "ru" }, { language: "ru", written_at: "1766300000" }, { language: "ru", written_at: 0 }]) {
    assert.equal(applySetupChoice(bad, storage), false, JSON.stringify(bad));
  }
  assert.equal(storage.map.get(HANDOFF_KEY), "1766200000");
  // A file without a language (most people change none) is taken all the same.
  assert.equal(applySetupChoice({ language: 7, written_at: 1766300000 }, storage), false);
  assert.equal(storage.map.get(LANGUAGE_KEY), "pt-BR");
  assert.equal(storage.map.get(HANDOFF_KEY), "1766300000");
});

test("Reset settings puts the preferences back and leaves the statistics answer and the data alone", () => {
  const storage = store({ [LANGUAGE_KEY]: "de", [UPDATES_AUTO_KEY]: "false", [ENABLED_KEY]: "false", [ASKED_KEY]: "2026-12-10", "signal-lab.view": "\"osc\"" });
  resetSettings(storage);
  for (const key of RESET_KEYS) assert.ok(!storage.map.has(key), key);
  assert.equal(storage.map.get(ENABLED_KEY), "false");
  assert.equal(storage.map.get(ASKED_KEY), "2026-12-10");
  assert.equal(storage.map.get("signal-lab.view"), "\"osc\"");
});

test("About: the studio's copyright, its site and terms in the interface's language, this version's notes", () => {
  assert.equal(COPYRIGHT, "© 2026 ProAnima Studio", "name.copyright, no person's name");
  assert.equal(brand.product, "signal-lab");
  assert.equal(productSite("ru"), "https://proanima.net/ru/products/signal-lab/");
  assert.equal(productSite("zh-Hans"), "https://proanima.net/zh/products/signal-lab/");
  assert.equal(productSite("ko"), "https://proanima.net/ko/products/signal-lab/");
  assert.equal(productSite("pt-BR"), "https://proanima.net/pt-br/products/signal-lab/", "the folder the site published it under");
  assert.equal(productSite("xx"), "https://proanima.net/en/products/signal-lab/", "a language the site lacks: its English page");
  assert.equal(legalPage("ar"), "https://proanima.net/ar/terms/", "name.legal lives on the site's terms");
  assert.equal(releaseNotes("1.3.0"), "https://github.com/ProAnima/SignalLab/releases/tag/v1.3.0");
  const details = aboutDetails({ version: "1.3.0", build: "abc1234", info: { version: "1.3.0", mode: "desktop", secrets_writable: true, data_dir: "C:/Users/x", os: "windows", arch: "x86_64" }, lang: "ru" });
  assert.equal(details, "Signal Lab 1.3.0 (abc1234)\nSystem: windows x86_64\nLanguage: ru\n");
  assert.ok(!details.includes("C:/Users"), "no folder, no name");
});

test("About: \"Support the project\" is the brand's sponsor page, shown once the brand publishes it (about-support)", () => {
  assert.equal(SUPPORT.url, standard.support.url, "the address comes from the brand");
  assert.equal(SUPPORT.published, standard.support.published, "shown exactly when the brand says the page is live");
  assert.ok(standard.support.models.includes(standard.products["signal-lab"].model), "an open product may carry it");
  assert.match(SUPPORT.url, /^https:\/\//);
  const capability = JSON.parse(readFileSync(new URL("../src-tauri/capabilities/default.json", import.meta.url), "utf8"));
  const opener = capability.permissions.find((permission) => permission.identifier === "opener:allow-open-url");
  assert.ok(opener.allow.some((entry) => entry.url === SUPPORT.url), "the desktop app may open it");
  const dialog = readFileSync(new URL("../src/components/SettingsDialog.tsx", import.meta.url), "utf8");
  assert.match(dialog, /SUPPORT\.published && /, "nothing of it shows before then");
});
