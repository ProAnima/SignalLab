#!/usr/bin/env node
// The Windows installer: ProAnima Setup, the studio's shared installer (ProAnima Brand rule
// `inst-source`, proanima-brand/setup), with Signal Lab built in. One file,
// target/release/bundle/setup/Signal-Lab-Setup-<version>.exe, just for the person by default or for
// everyone on the computer.
// What it does for Signal Lab is src-tauri/installer/setup.toml.
//
//   node scripts/windows-setup.mjs [--brand <proanima-brand checkout>] [--no-build]
//
// 1. the app (`tauri build --no-bundle`) and the command line, release builds — skipped with
//    --no-build, when target/release already holds both (the release workflow builds first);
// 2. ProAnima Setup from the brand at the commit in src-tauri/installer/proanima-setup.json,
//    whatever the checkout has: `git archive` of that commit's setup/ into target/setup;
// 3. signal-lab.exe, signallab.exe and LICENSE packed into it.
//
// The brand checkout is --brand, else PROANIMA_BRAND, else ./proanima-brand (where CI checks
// it out: .github/actions/proanima-setup), else ../proanima-brand. It is a private repository.
// The updater signature (`tauri signer sign`) is the release workflow's step, never this one.

import { copyFileSync, existsSync, mkdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fail, isMain, must, root, run, seconds } from "./lib.mjs";

/** The brand commit the installer is built from. */
export const PIN = JSON.parse(readFileSync(join(root, "src-tauri", "installer", "proanima-setup.json"), "utf8"));
export const MANIFEST = join(root, "src-tauri", "installer", "setup.toml");
const WORK = join(root, "target", "setup");

/** The installer's file name for a version (brand rule `inst-file`). */
export const setupName = (version) => `Signal-Lab-Setup-${version}.exe`;

export function version() {
  return JSON.parse(readFileSync(join(root, "package.json"), "utf8")).version;
}

/** The year of the copyright line, as the app's bundle states it. */
export function year() {
  const copyright = JSON.parse(readFileSync(join(root, "src-tauri", "tauri.conf.json"), "utf8")).bundle.copyright;
  const found = /© (\d{4}) ProAnima Studio/.exec(copyright ?? "");
  if (!found) throw new Error(`no copyright year in tauri.conf.json's bundle.copyright (${copyright})`);
  return found[1];
}

/** The brand checkout to take ProAnima Setup from, or null when there is none. */
export function findBrand(given) {
  const candidates = given ? [given] : [process.env.PROANIMA_BRAND, join(root, "proanima-brand"), join(root, "..", "proanima-brand")];
  for (const candidate of candidates.filter(Boolean).map((path) => resolve(path))) {
    if (existsSync(join(candidate, ".git"))) return candidate;
  }
  return null;
}

/**
 * setup/ of a commit as a tar. The folder's own tree is archived, not the commit with a path:
 * CI's checkout holds only setup/ (sparse, without other blobs, no credentials kept), and
 * `git archive <commit> setup` would ask the server for files outside it.
 */
export function archiveSetup(brand, commit, archive) {
  must("git", ["-C", brand, "archive", "--format=tar", "--prefix=setup/", "-o", archive, `${commit}:setup`]);
}

/**
 * setup/ of the pinned commit, extracted once into target/setup/brand-<commit>: the folder that
 * holds setup/. A checkout that lacks the commit fetches it first.
 */
export function setupSource(brand) {
  const out = join(WORK, `brand-${PIN.commit.slice(0, 12)}`);
  if (existsSync(join(out, "setup", "Cargo.toml")) && existsSync(join(out, ".complete"))) return out;
  const has = () => run("git", ["-C", brand, "cat-file", "-e", `${PIN.commit}^{commit}`], { capture: true }).ok;
  if (!has()) {
    run("git", ["-C", brand, "fetch", "--quiet", "origin", PIN.commit], { capture: true });
    if (!has()) throw new Error(`${brand} has no commit ${PIN.commit} (brand ${PIN.brand}): fetch the brand, or pass --brand`);
  }
  rmSync(out, { recursive: true, force: true });
  mkdirSync(out, { recursive: true });
  const archive = join(WORK, `brand-${PIN.commit.slice(0, 12)}.tar`);
  archiveSetup(brand, PIN.commit, archive);
  // Windows' own tar: Git's GNU tar would read "C:" in a path as a remote host.
  must(join(process.env.SystemRoot ?? "C:\\Windows", "System32", "tar.exe"), ["-xf", archive, "-C", out]);
  rmSync(archive, { force: true });
  writeFileSync(join(out, ".complete"), `${PIN.commit}\n`);
  return out;
}

/** ProAnima Setup with Signal Lab's manifest, version and year built in: the bare program. */
export function buildSetup(source, { manifest = MANIFEST, version: v = version() } = {}) {
  const target = join(WORK, "build");
  const built = run("cargo", ["build", "--release", "--locked", "--manifest-path", join(source, "setup", "Cargo.toml"), "--target-dir", target], {
    env: { PROANIMA_SETUP_MANIFEST: manifest, PROANIMA_SETUP_VERSION: v, PROANIMA_SETUP_YEAR: year() },
  });
  if (!built.ok) throw new Error("ProAnima Setup did not build");
  return join(target, "release", "proanima-setup.exe");
}

/** Every file under `stage` appended to a copy of the bare program, as `out`. */
export function pack(program, stage, out) {
  mkdirSync(dirname(out), { recursive: true });
  rmSync(out, { force: true });
  // Packing needs no rights; the variable keeps Windows from asking for them anyway.
  const packed = run(program, ["--pack", out, stage], { capture: true, env: { __COMPAT_LAYER: "RunAsInvoker" } });
  if (!packed.ok || !existsSync(out)) throw new Error(`packing failed (exit ${packed.status}): ${packed.stderr || packed.stdout}`);
  return out;
}

/** The files the installer carries, under the names they are installed as. */
export function payload(release = join(root, "target", "release")) {
  return [
    [join(release, "signal-lab.exe"), "signal-lab.exe"],
    [join(release, "signallab.exe"), "signallab.exe"],
    [join(root, "LICENSE"), "LICENSE.txt"],
  ];
}

function main() {
  if (process.platform !== "win32") fail("the Windows installer is built on Windows");
  const args = process.argv.slice(2);
  const flag = args.indexOf("--brand");
  const brand = findBrand(flag >= 0 ? args[flag + 1] : undefined);
  if (!brand) fail("ProAnima Setup needs the brand: check out ProAnima/proanima-brand next to this repository, or pass --brand <path>");
  const started = Date.now();

  if (!args.includes("--no-build")) {
    if (!run("npx", ["tauri", "build", "--no-bundle"]).ok) fail("the app did not build");
    if (!run("node", ["scripts/cli-bundle.mjs"]).ok) fail("signallab did not build");
  }

  let program;
  try {
    program = buildSetup(setupSource(brand));
  } catch (error) {
    fail(error.message);
  }

  const stage = join(WORK, "stage");
  rmSync(stage, { recursive: true, force: true });
  mkdirSync(stage, { recursive: true });
  for (const [from, to] of payload()) {
    if (!existsSync(from)) fail(`${from} is missing: build the app first (without --no-build)`);
    copyFileSync(from, join(stage, to));
  }

  const out = join(root, "target", "release", "bundle", "setup", setupName(version()));
  try {
    pack(program, stage, out);
  } catch (error) {
    fail(error.message);
  }
  console.log(`✔ ${out} (${(statSync(out).size / 1048576).toFixed(1)} MB, ProAnima Setup of brand ${PIN.brand}) · ${seconds(started)}`);
}

if (isMain(import.meta.url)) main();
