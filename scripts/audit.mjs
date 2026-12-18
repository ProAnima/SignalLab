#!/usr/bin/env node
// Known vulnerabilities in what Signal Lab is made of (ProAnima Brand sec-dep-audit):
// the Rust workspace against the RustSec advisory database (`cargo audit`, Cargo.lock)
// and the interface's and documentation's npm packages against npm's advisories
// (`npm audit`, package-lock.json), shipped or only used to build. Any vulnerability
// fails, whatever its severity; RustSec's warnings (unmaintained, unsound, yanked) are
// listed and do not. An advisory that cannot be fixed yet goes in ACCEPTED with the
// reason and a date: past the date it fails again, so nothing is accepted for good.
//
// `npm run check` runs this (scripts/check.mjs), and so CI and every release; the
// Audit workflow runs it every day, so an advisory published after the last change is
// noticed too. It needs the network and cargo-audit (`cargo install cargo-audit --locked`).
//
//   node scripts/audit.mjs

import { fail, isMain, run } from "./lib.mjs";

/** Advisory id → why it is accepted for now, and until when (YYYY-MM-DD). None today. */
export const ACCEPTED = {};

const today = () => new Date().toISOString().slice(0, 10);

/** The accepted ids still in force; one past its date is listed and no longer accepted. */
export function accepted(list = ACCEPTED, on = today()) {
  const live = new Set();
  for (const [id, { why, until }] of Object.entries(list)) {
    if (!/^\d{4}-\d{2}-\d{2}$/.test(until ?? "") || !why) fail(`ACCEPTED ${id}: give a reason and a date`);
    if (until >= on) live.add(id);
    else console.log(`· ${id} was accepted until ${until}: it counts again`);
  }
  return live;
}

/** `cargo audit --json`: the vulnerabilities not accepted, as lines; the warnings are printed. */
export function rust(live) {
  const result = run("cargo", ["audit", "--json"], { capture: true });
  if (result.error || (!result.stdout.trim() && !result.ok)) {
    fail(`cargo audit did not run${result.stderr ? `: ${result.stderr.trim().split("\n").pop()}` : ""}\n  install it once: cargo install cargo-audit --locked`);
  }
  const report = JSON.parse(result.stdout);
  for (const [kind, warnings] of Object.entries(report.warnings ?? {})) {
    for (const warning of warnings) {
      const advisory = warning.advisory;
      console.log(`· ${warning.package.name} ${warning.package.version}: ${kind}${advisory ? ` (${advisory.id}) ${advisory.title}` : ""}`);
    }
  }
  return report.vulnerabilities.list
    .filter((found) => !live.has(found.advisory.id) && !(found.advisory.aliases ?? []).some((alias) => live.has(alias)))
    .map((found) => `${found.package.name} ${found.package.version}: ${found.advisory.id} ${found.advisory.title} — fixed in ${found.versions.patched.join(", ") || "no release yet"}`);
}

/** `npm audit --json`: every vulnerable package with the advisories not accepted, as lines. */
export function npm(live) {
  const result = run("npm", ["audit", "--json"], { capture: true });
  let report;
  try {
    report = JSON.parse(result.stdout);
  } catch {
    fail(`npm audit did not answer${result.stderr ? `: ${result.stderr.trim().split("\n").pop()}` : ""}`);
  }
  if (report.error) fail(`npm audit: ${report.error.summary ?? JSON.stringify(report.error)}`);
  const lines = [];
  for (const [name, found] of Object.entries(report.vulnerabilities ?? {})) {
    const advisories = found.via.filter((via) => typeof via === "object");
    const ghsa = (via) => /GHSA-[\w-]+/.exec(via.url ?? "")?.[0] ?? String(via.source);
    const open = advisories.filter((via) => !live.has(ghsa(via)));
    // A package vulnerable only through another (its `via` names packages) is reported with that one.
    if (!open.length) continue;
    const titles = new Map(open.map((via) => [ghsa(via), via.title]));
    lines.push(`${name} ${found.range} (${found.severity}${found.isDirect ? ", direct" : ""}): ${[...titles].map(([id, title]) => `${id} ${title}`).join("; ")}`);
  }
  return lines;
}

function main() {
  const live = accepted();
  const problems = [...rust(live).map((line) => `Rust  ${line}`), ...npm(live).map((line) => `npm   ${line}`)];
  if (problems.length) fail(`known vulnerabilities:\n${problems.map((line) => `  ${line}`).join("\n")}\n  update them (cargo update -p …, npm update …), or accept one in scripts/audit.mjs with a reason and a date`);
  console.log("✔ no known vulnerabilities in the Rust crates or the npm packages");
}

if (isMain(import.meta.url)) main();
