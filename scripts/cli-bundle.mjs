#!/usr/bin/env node
// The command line `signallab`, built for the desktop installers: before Tauri
// bundles the Linux packages (tauri.conf.json → build.beforeBundleCommand), which
// take target/release/signallab into /usr/bin (bundle.linux.*.files), and by
// scripts/windows-setup.mjs, whose installer carries target/release/signallab.exe.
//
// Always a release build, whatever the app's profile: it is what people run.

import { existsSync } from "node:fs";
import { join } from "node:path";
import { fail, root, run, seconds } from "./lib.mjs";

const started = Date.now();
const built = run("cargo", ["build", "--release", "--locked", "-p", "signal-lab-cli"]);
if (!built.ok) fail("could not build signallab for the installers");
const binary = join(root, "target", "release", process.platform === "win32" ? "signallab.exe" : "signallab");
if (!existsSync(binary)) fail(`${binary} is missing after the build`);
console.log(`✔ signallab for the installers · ${seconds(started)}`);
