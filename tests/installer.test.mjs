// The Windows installer is ProAnima Setup (brand rule `inst-source`) with src-tauri/installer/setup.toml
// built in (scripts/windows-setup.mjs). The manifest is held to the interface here; on Windows, with the
// brand checked out, the real installer is built and installs, updates and uninstalls in Setup's sandbox
// (PROANIMA_SETUP_SANDBOX: folders under one test folder, registry under HKCU\Software\ProAnimaSetupTest,
// commands written down instead of run).
import test from "node:test";
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, join } from "node:path";
import { MANIFEST, PIN, buildSetup, findBrand, pack, payload, setupName, setupSource, version } from "../scripts/windows-setup.mjs";

const conf = JSON.parse(readFileSync("src-tauri/tauri.conf.json", "utf8"));
// As checked out: CRLF on a Windows runner, LF elsewhere.
const manifest = readFileSync(MANIFEST, "utf8").replace(/\r\n/g, "\n");
const locales = readFileSync("src/lib/locales/index.ts", "utf8");
const CODES = [...locales.matchAll(/\{ code: "([^"]+)"/g)].map((found) => found[1]);
const FILES = { "pt-BR": "pt-BR", "zh-Hans": "zh-Hans" };

/** The manifest as [header, lines] sections: enough TOML for the checks below. */
function sections(text) {
  const out = [["", []]];
  for (const line of text.split("\n")) {
    const header = /^\[\[?([^\]]+)\]\]?\s*$/.exec(line);
    if (header) out.push([header[1], []]);
    else if (line.trim() && !line.trimStart().startsWith("#")) out.at(-1)[1].push(line);
  }
  return out;
}
const value = (lines, key) => {
  const found = lines.find((line) => line.startsWith(`${key} = `));
  return found ? JSON.parse(found.slice(key.length + 3).replace(/^'(.*)'$/, (_, raw) => JSON.stringify(raw))) : undefined;
};
const TEXTS = new Set(["tagline", "point.text", "finish", "finish_update", "stopping", "step.label", "step.error", "toggle.label", "toggle.hint", "shortcut.description", "uninstall.data.label", "uninstall.data.hint"]);

test("the Windows installer is ProAnima Setup from a pinned brand commit; NSIS and the MSI are gone", () => {
  assert.match(PIN.commit, /^[0-9a-f]{40}$/, "a whole commit, never a branch");
  assert.match(PIN.brand, /^\d+\.\d+\.\d+$/);
  const action = readFileSync(".github/actions/proanima-setup/action.yml", "utf8");
  assert.match(action, /src-tauri\/installer\/proanima-setup\.json/, "CI checks out the commit this file names");
  assert.match(action, /repository: ProAnima\/proanima-brand/);
  assert.match(action, /sparse-checkout: setup/);
  assert.equal(conf.bundle.windows, undefined, "no NSIS or WiX settings");
  assert.deepEqual(conf.bundle.targets, ["deb", "rpm", "appimage"], "Tauri bundles only for Linux");
  assert.equal(conf.bundle.licenseFile, undefined, "MIT asks for no acceptance, so there is no license page to click through");
  for (const gone of ["hooks.nsh", "handoff.nsh", "cli.wxs", "Hindi.nsh", "Korean.nsh", "nsis-sidebar.bmp", "nsis-header.bmp", "wix-banner.bmp", "wix-dialog.bmp"]) {
    assert.ok(!existsSync(join("src-tauri", "installer", gone)), `${gone} is gone`);
  }
  assert.ok(!existsSync("scripts/gen-installer-art.py"), "the window draws itself from the icon: no artwork to generate");
  assert.equal(setupName("1.4.0"), "Signal-Lab-Setup-1.4.0.exe", "one file, <Name>-Setup-<version>.exe (inst-file)");
  // The updater starts it with NSIS's switches (tauri-plugin-updater): passive is what tauri.conf.json asks.
  assert.equal(conf.plugins.updater.windows.installMode, "passive");
});

test("the manifest: per user, the interface's languages and texts, the app's own names", () => {
  const all = sections(manifest);
  const head = all[0][1];
  assert.equal(value(head, "id"), "signal-lab", "the product id in the brand");
  assert.equal(value(head, "name"), conf.productName);
  assert.equal(value(head, "scope"), "user", "no service, no driver: no administrator rights (inst-scope)");
  assert.equal(value(head, "main_exe"), `${/^name = "([^"]+)"/m.exec(readFileSync("src-tauri/Cargo.toml", "utf8"))[1]}.exe`);
  assert.deepEqual(JSON.parse(/^languages = (\[.*\])$/m.exec(manifest)[1]), CODES, "the interface's languages, in its order");
  for (const [name, lines] of all.filter(([name]) => TEXTS.has(name))) {
    assert.deepEqual(lines.map((line) => /^([\w-]+) = /.exec(line)?.[1]), CODES, `[${name}] in every language, in order`);
    for (const line of lines) assert.doesNotMatch(line, /!/, `[${name}] no exclamation marks (brand copy rules)`);
  }
  // The tagline is the interface's, word for word.
  const tagline = all.find(([name]) => name === "tagline")[1];
  for (const code of CODES) {
    const dict = readFileSync(`src/lib/locales/${FILES[code] ?? code}.ts`, "utf8");
    assert.equal(value(tagline, code), JSON.parse(/"about\.tagline": ("[^"]*")/.exec(dict)[1]), `${code} tagline`);
  }
  assert.ok(all.filter(([name]) => name === "point").length <= 4, "the window has room for four points");
  // A running copy closes by its windows' titles, as Tauri names their class.
  const close = all.find(([name, lines]) => name === "stop" && value(lines, "type") === "close_window")[1];
  assert.equal(value(close, "class"), "Tauri Window");
  const titles = JSON.parse(/^titles = (\[.*\])$/m.exec(close.join("\n"))[1]);
  assert.ok(titles.includes(conf.app.windows[0].title), "the main window");
  assert.match(readFileSync("src-tauri/src/lib.rs", "utf8"), new RegExp(`\\.title\\("${titles[1]}"\\)`), "the documentation's window");
  // Uninstalling with "settings and data" removes the app's own folders, never Documents\SignalLab.
  assert.ok(manifest.includes(`'{appdata}\\${conf.identifier}', '{localappdata}\\${conf.identifier}'`));
  assert.doesNotMatch(manifest, /Documents\\/);
  const uninstall = all.find(([name]) => name === "uninstall")[1];
  assert.notEqual(value(uninstall, "key"), "Signal Lab", "1.x's key under HKLM is a copy for everyone, not this setup's");
});

test("the command line comes with the app: in the Windows setup, on PATH, and in the Linux packages", () => {
  assert.equal(conf.build.beforeBundleCommand, "node scripts/cli-bundle.mjs", "signallab is built before Tauri bundles");
  for (const format of ["deb", "rpm"]) assert.equal(conf.bundle.linux[format].files["/usr/bin/signallab"], "../target/release/signallab", format);
  assert.deepEqual(payload().map(([, name]) => name), ["signal-lab.exe", "signallab.exe", "path.ps1", "LICENSE.txt"]);
  assert.match(manifest, /-File", '\{dir\}\\path\.ps1', "-Add", "\{dir\}"\]/, "PATH after the install");
  assert.match(manifest, /\[\[uninstall\.before\]\]\nrun = \[[^\n]*'\{dir\}\\path\.ps1', "-Remove", "\{dir\}"\]/, "and off again first thing on uninstall");
  for (const program of ["signal-lab.exe", "signallab.exe"]) {
    assert.ok(manifest.includes(`"delete", "rule", "name=all", 'program={dir}\\${program}']`), `the firewall rules for ${program} go with it`);
  }
});

test("the language picked in the setup's window reaches the app once: setup-choice.json (inst-handoff)", () => {
  const standard = JSON.parse(readFileSync("src/brand/standard.json", "utf8"));
  // ProAnima Setup writes it into the install folder; the app reads it beside the program.
  assert.match(readFileSync("src-tauri/src/lib.rs", "utf8"), new RegExp(`const HANDOFF_FILE: &str = "${standard.handoff.file}";`));
  assert.equal(standard.handoff.file, "setup-choice.json");
});

test("PATH: the folder goes on once, comes off cleanly, and nothing else on it changes", { skip: process.platform !== "win32" && "Windows only" }, () => {
  const key = `Software\\SignalLabPathTest-${process.pid}`;
  const ps = (script) => spawnSync("powershell.exe", ["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", script], { encoding: "utf8" });
  const read = () => ps(`$k = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey('${key}'); $k.GetValue('Path', '', 'DoNotExpandEnvironmentNames') + '|' + $k.GetValueKind('Path')`).stdout.trim();
  const path = (flag, folder) => ps(`& 'src-tauri\\installer\\path.ps1' ${flag} '${folder}' -Key '${key}'`);
  const folder = "C:\\Users\\me\\AppData\\Local\\Programs\\Signal Lab";
  try {
    ps(`[Microsoft.Win32.Registry]::CurrentUser.CreateSubKey('${key}').SetValue('Path', '%USERPROFILE%\\bin;C:\\Tools', 'ExpandString')`);
    assert.equal(path("-Add", folder).status, 0);
    assert.equal(path("-Add", `${folder}\\`).status, 0);
    assert.equal(read(), `%USERPROFILE%\\bin;C:\\Tools;${folder}|ExpandString`, "once, with %USERPROFILE% kept as it was");
    assert.equal(path("-Remove", folder.toLowerCase()).status, 0);
    assert.equal(read(), "%USERPROFILE%\\bin;C:\\Tools|ExpandString");
  } finally {
    ps(`[Microsoft.Win32.Registry]::CurrentUser.DeleteSubKeyTree('${key}', $false)`);
  }
});

// ---------------------------------------------------------------------------------------------------
// The real installer, in Setup's sandbox.

const brand = process.platform === "win32" ? findBrand() : null;
const skip = process.platform !== "win32" ? "Windows only" : !brand && "needs ProAnima Setup: check out ProAnima/proanima-brand next to this repository (CI: .github/actions/proanima-setup)";

/** The sandbox's registry key: its folder's name and FNV-1a of the whole path (setup/src/sys.rs). */
function sandboxKey(dir) {
  let hash = 0xcbf29ce484222325n;
  for (const byte of Buffer.from(dir.toLowerCase(), "utf8")) hash = BigInt.asUintN(64, (hash ^ BigInt(byte)) * 0x100000001b3n);
  return `Software\\ProAnimaSetupTest\\${basename(dir)}-${(hash & 0xffffffffn).toString(16).padStart(8, "0")}`;
}

/** Registry under a sandbox, through PowerShell: HKCU or HKLM as the setup sees them. */
function registry(sandbox) {
  const base = sandboxKey(sandbox);
  const ps = (script) => {
    const result = spawnSync("powershell.exe", ["-NoProfile", "-NonInteractive", "-Command", script], { encoding: "utf8" });
    assert.equal(result.status, 0, result.stderr);
    return result.stdout.trim();
  };
  // .NET's registry API: an empty name is the key's default value, as NSIS writes the folder.
  const key = (hive, name) => `${base}\\${hive}\\${name}`.replace(/'/g, "''");
  const q = (text) => text.replace(/'/g, "''");
  const open = (hive, name) => `[Microsoft.Win32.Registry]::CurrentUser.OpenSubKey('${key(hive, name)}')`;
  return {
    base,
    write: (hive, name, value, data) => ps(`[Microsoft.Win32.Registry]::CurrentUser.CreateSubKey('${key(hive, name)}').SetValue('${q(value)}', '${q(data)}')`),
    read: (hive, name, value) => ps(`[Console]::OutputEncoding = [Text.Encoding]::UTF8; $k = ${open(hive, name)}; if ($k) { $k.GetValue('${q(value)}') }`),
    has: (hive, name) => ps(`$null -ne ${open(hive, name)}`) === "True",
    drop: () => spawnSync("powershell.exe", ["-NoProfile", "-NonInteractive", "-Command", `Remove-Item -LiteralPath 'HKCU:\\${base}' -Recurse -ErrorAction SilentlyContinue`]),
  };
}

const UNINSTALL = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall";

test("ProAnima Setup installs, updates a 1.x copy as the updater starts it, and uninstalls (sandbox)", { skip, timeout: 900_000 }, (t) => {
  const program = buildSetup(setupSource(brand));
  const work = mkdtempSync(join(tmpdir(), "signal-lab-setup-"));
  const sandboxes = [];
  t.after(() => {
    for (const sandbox of sandboxes) registry(sandbox).drop();
    rmSync(work, { recursive: true, force: true });
  });

  // The programs are stand-ins: the setup copies files, it does not run them.
  const stage = join(work, "stage");
  mkdirSync(stage);
  for (const [from, name] of payload()) writeFileSync(join(stage, name), name.endsWith(".exe") ? `new ${name}` : readFileSync(from));
  const setup = pack(program, stage, join(work, setupName(version())));
  const start = (exe, sandbox, args) => {
    const result = spawnSync(exe, args, { encoding: "utf8", env: { ...process.env, PROANIMA_SETUP_SANDBOX: sandbox }, timeout: 120_000 });
    assert.equal(result.status, 0, `${basename(exe)} ${args.join(" ")}: ${result.stderr}${result.stdout}`);
    const log = join(sandbox, "commands.log");
    return existsSync(log) ? readFileSync(log, "utf8") : "";
  };

  // A first install, silent: the files, the shortcuts, the entry in Installed apps, PATH.
  const fresh = join(work, "fresh");
  sandboxes.push(fresh);
  const reg = registry(fresh);
  let log = start(setup, fresh, ["/S"]);
  const dir = join(fresh, "LocalAppData", "Programs", "Signal Lab");
  assert.deepEqual(readdirSync(dir).sort(), ["LICENSE.txt", "path.ps1", "signal-lab.exe", "signallab.exe", "uninstall.exe"]);
  assert.equal(readFileSync(join(dir, "signallab.exe"), "utf8"), "new signallab.exe");
  for (const place of ["StartMenu", "Desktop"]) assert.ok(existsSync(join(fresh, place, "Signal Lab.lnk")), `${place} shortcut`);
  assert.equal(reg.read("HKCU", `${UNINSTALL}\\SignalLab`, "DisplayName"), "Signal Lab");
  assert.equal(reg.read("HKCU", `${UNINSTALL}\\SignalLab`, "DisplayVersion"), version());
  assert.equal(reg.read("HKCU", `${UNINSTALL}\\SignalLab`, "InstallLocation"), dir);
  assert.ok(log.includes(`path.ps1" -Add "${dir}"`), log);
  assert.doesNotMatch(log, /^launch /m, "a silent install without /R starts nothing");

  // Uninstall, silent: PATH and the firewall rules first, then everything of its own.
  log = start(join(dir, "uninstall.exe"), fresh, ["--uninstall", "/S"]);
  assert.ok(log.includes(`path.ps1" -Remove "${dir}"`), log);
  for (const exe of ["signal-lab.exe", "signallab.exe"]) assert.ok(log.includes(`netsh.exe advfirewall firewall delete rule name=all "program=${dir}\\${exe}"`), log);
  assert.ok(!reg.has("HKCU", `${UNINSTALL}\\SignalLab`), "the entry is gone");
  for (const place of ["StartMenu", "Desktop"]) assert.ok(!existsSync(join(fresh, place, "Signal Lab.lnk")), `${place} shortcut gone`);
  assert.match(log, /^remove-after-exit .*uninstall\.exe .*Signal Lab whole$/m, "the folder goes once the uninstaller has quit");

  // Signal Lab 1.x, Tauri's NSIS setup: one for this user (found by the folder it remembered) and
  // one for everyone (HKLM), which must stay as it is.
  const old = join(work, "old");
  sandboxes.push(old);
  const reg1 = registry(old);
  const mine = join(old, "LocalAppData", "Signal Lab");
  const everyone = join(old, "ProgramFiles", "Signal Lab");
  for (const folder of [mine, everyone]) {
    mkdirSync(folder, { recursive: true });
    writeFileSync(join(folder, "signal-lab.exe"), "1.3.0");
    writeFileSync(join(folder, "uninstall.exe"), "nsis");
  }
  reg1.write("HKCU", "Software\\ProAnimaStudio\\Signal Lab", "", mine);
  reg1.write("HKCU", "Software\\ProAnimaStudio\\Signal Lab", "Installer Language", "1049");
  reg1.write("HKCU", `${UNINSTALL}\\Signal Lab`, "InstallLocation", `"${mine}"`);
  reg1.write("HKLM", `${UNINSTALL}\\Signal Lab`, "InstallLocation", `"${everyone}"`);
  reg1.write("HKLM", `${UNINSTALL}\\Signal Lab`, "DisplayVersion", "1.3.0");
  assert.equal(reg1.read("HKCU", "Software\\ProAnimaStudio\\Signal Lab", ""), mine, "the folder is the key's default value, as NSIS wrote it");

  // What tauri-plugin-updater starts (installMode passive): /P /UPDATE /R /ARGS.
  log = start(setup, old, ["/P", "/UPDATE", "/R", "/ARGS"]);
  assert.equal(readFileSync(join(mine, "signal-lab.exe"), "utf8"), "new signal-lab.exe", "updated in its folder");
  assert.ok(existsSync(join(mine, "signallab.exe")));
  assert.ok(!existsSync(join(old, "LocalAppData", "Programs", "Signal Lab")), "not a second copy");
  assert.equal(reg1.read("HKCU", `${UNINSTALL}\\SignalLab`, "InstallLocation"), mine);
  assert.ok(!reg1.has("HKCU", `${UNINSTALL}\\Signal Lab`), "1.x's entry for this user is gone");
  assert.ok(!reg1.has("HKCU", "Software\\ProAnimaStudio"), "and the key that remembered its folder");
  assert.equal(readFileSync(join(everyone, "signal-lab.exe"), "utf8"), "1.3.0", "the copy for everyone is not touched");
  assert.ok(reg1.has("HKLM", `${UNINSTALL}\\Signal Lab`));
  assert.match(log, /^close-window Tauri Window \[Signal Lab — ProAnima Studio\|Signal Lab\]$/m, "the running app was asked to close");
  assert.ok(log.includes(`path.ps1" -Add "${mine}"`), log);
  assert.ok(log.trimEnd().endsWith(`launch ${join(mine, "signal-lab.exe")}`), `and started again (/R): ${log}`);
});
