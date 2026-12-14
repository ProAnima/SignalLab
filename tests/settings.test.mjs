// The settings window against ProAnima Brand's standard (src/brand/standard.json):
// the studio's sections in its order, its shared keys and defaults, and what
// Reset settings touches.
import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { LEGACY_UPDATES_AUTO_KEY, RESET_KEYS, SECTION_ORDER, UPDATES_AUTO_KEY, migrateSettings, resetSettings, sectionsFor } from "../src/lib/settings.ts";
import { LANGUAGE_KEY } from "../src/lib/language.ts";
import { ASKED_KEY, ENABLED_KEY } from "../src/lib/consent.ts";
import { aboutDetails, productSite, releaseNotes, COPYRIGHT } from "../src/lib/about.ts";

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

test("Reset settings puts the preferences back and leaves the statistics answer and the data alone", () => {
  const storage = store({ [LANGUAGE_KEY]: "de", [UPDATES_AUTO_KEY]: "false", [ENABLED_KEY]: "false", [ASKED_KEY]: "2026-12-10", "signal-lab.view": "\"osc\"" });
  resetSettings(storage);
  for (const key of RESET_KEYS) assert.ok(!storage.map.has(key), key);
  assert.equal(storage.map.get(ENABLED_KEY), "false");
  assert.equal(storage.map.get(ASKED_KEY), "2026-12-10");
  assert.equal(storage.map.get("signal-lab.view"), "\"osc\"");
});

test("About: the studio's copyright, its site in the interface's language where it has one, this version's notes", () => {
  assert.equal(COPYRIGHT, "© 2026 ProAnima Studio", "name.copyright, no person's name");
  assert.equal(brand.product, "signal-lab");
  assert.equal(productSite("ru"), "https://proanima.net/ru/products/signal-lab/");
  assert.equal(productSite("zh-Hans"), "https://proanima.net/zh/products/signal-lab/");
  assert.equal(productSite("ko"), "https://proanima.net/en/products/signal-lab/", "a language the site lacks: its English page");
  assert.equal(releaseNotes("1.3.0"), "https://github.com/ProAnima/SignalLab/releases/tag/v1.3.0");
  const details = aboutDetails({ version: "1.3.0", build: "abc1234", info: { version: "1.3.0", mode: "desktop", secrets_writable: true, data_dir: "C:/Users/x", os: "windows", arch: "x86_64" }, lang: "ru" });
  assert.equal(details, "Signal Lab 1.3.0 (abc1234)\nSystem: windows x86_64\nLanguage: ru\n");
  assert.ok(!details.includes("C:/Users"), "no folder, no name");
});
