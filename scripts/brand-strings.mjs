#!/usr/bin/env node
// The studio's shared strings (ProAnima Brand `l10n-common`) in the interface's
// dictionaries. The brand writes them in every language of the set
// (src/brand/l10n/proanima-common.<code>.json, copied by scripts/brand-assets.py);
// a key of theirs that Signal Lab uses is in every dictionary with exactly the
// brand's text, never reworded here. A new shared string or a better translation
// goes into the brand, and comes back with its next copy.
//
//   node scripts/brand-strings.mjs           check: every shared key en.ts has reads as the brand writes it
//   node scripts/brand-strings.mjs --write   set those texts in every dictionary (adding the key where it is missing)
//
// To use a shared string, add its key to en.ts (any text) and run --write.
//
// A text the engine names by its own code (`err.<code>`: the scan of the engine
// wants every code to have one) and the brand has a shared string for is in
// ALIASES: the dictionaries keep the engine's key and read the brand's text.

import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { isMain, root } from "./lib.mjs";

const LOCALES = join(root, "src", "lib", "locales");
const BRAND = join(root, "src", "brand", "l10n");

/** The brand's shared strings in one language. */
export const common = (code) => JSON.parse(readFileSync(join(BRAND, `proanima-common.${code}.json`), "utf8"));

/** The codes of the dictionaries, as src/lib/locales/index.ts lists them. */
function codes() {
  const index = readFileSync(join(LOCALES, "index.ts"), "utf8");
  return [...index.matchAll(/\{ code: "([^"]+)"/g)].map((found) => found[1]);
}

/** One entry line of a dictionary: `  "key": "text",` (scripts' and cli/src/extract.rs's format). */
const line = (key, text) => `  ${JSON.stringify(key)}: ${JSON.stringify(text)},`;

/** A key of the dictionaries that reads a shared string of another name: the hub's refusals of the feedback form. */
export const ALIASES = {
  "err.feedback.rate_limited": "feedback.rate_limited",
  "err.feedback.too_large": "feedback.too_large",
  "err.feedback.email_invalid": "feedback.email_invalid",
};

/** The keys en.ts has that the brand shares, each with the brand's key for its text. */
export function sharedKeys() {
  const english = readFileSync(join(LOCALES, "en.ts"), "utf8");
  const brand = common("en");
  const has = (key) => english.includes(`\n  ${JSON.stringify(key)}:`);
  return [
    ...Object.keys(brand).filter(has).map((key) => [key, key]),
    ...Object.entries(ALIASES).filter(([key]) => has(key)),
  ];
}

/** What differs from the brand: `<code> <key>: "here" ≠ "brand"`; with `write`, fixed in place. */
export function sync(write = false) {
  const keys = sharedKeys();
  const problems = [];
  for (const code of codes()) {
    const file = join(LOCALES, `${code}.ts`);
    let text = readFileSync(file, "utf8");
    const brand = common(code);
    for (const [key, shared] of keys) {
      const want = brand[shared];
      if (want === undefined) {
        problems.push(`${code} ${key}: the brand has no text in this language`);
        continue;
      }
      // The entry, on one line or with its text on the next (as extract.rs reads them).
      const entry = new RegExp(`^  ${JSON.stringify(key).replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}:\\s*(\\r?\\n\\s*)?("(?:[^"\\\\]|\\\\.)*"),\\r?$`, "m");
      const found = entry.exec(text);
      if (found && JSON.parse(found[2]) === want) continue;
      problems.push(found ? `${code} ${key}: ${found[2]} ≠ ${JSON.stringify(want)}` : `${code} ${key}: missing`);
      if (!write) continue;
      text = found
        ? text.replace(entry, line(key, want))
        : text.replace(/\r?\n\};\s*$/, (end) => `\n${line(key, want)}${end}`);
    }
    if (write) writeFileSync(file, text);
  }
  return problems;
}

if (isMain(import.meta.url)) {
  const write = process.argv.includes("--write");
  const problems = sync(write);
  for (const problem of problems) console.log(problem);
  if (write) console.log(`${problems.length} shared ${problems.length === 1 ? "string" : "strings"} set from the brand`);
  else if (problems.length) process.exit(1);
  else console.log(`${sharedKeys().length} shared strings, as the brand writes them`);
}
