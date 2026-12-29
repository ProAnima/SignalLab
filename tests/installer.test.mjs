// The Windows installer is ProAnima Setup (brand rule `inst-source`) with src-tauri/installer/setup.toml
// built in (scripts/windows-setup.mjs). The manifest is held to the interface here; on Windows, with the
// brand checked out, the real installer is built and installs, updates and uninstalls in Setup's sandbox
// (PROANIMA_SETUP_SANDBOX: folders under one test folder, registry under HKCU\Software\ProAnimaSetupTest,
// commands written down instead of run).
import test from "node:test";
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, join } from "node:path";
import { pathToFileURL } from "node:url";
import { differences } from "../src-tauri/client/check.mjs";
import { MANIFEST, PIN, archiveSetup, buildSetup, findBrand, pack, payload, setupName, setupSource, version } from "../scripts/windows-setup.mjs";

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
const TEXTS = new Set(["tagline", "point.text", "finish", "finish_update", "stopping", "step.label", "step.error", "toggle.label", "toggle.hint", "shortcut.description", "path.hint", "uninstall.data.label", "uninstall.data.hint"]);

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

test("the manifest: both scopes, the interface's languages and texts, the app's own names", () => {
  const all = sections(manifest);
  const head = all[0][1];
  assert.equal(value(head, "schema"), 2, "schema 2: the brand gives the name and the palette (inst-brand)");
  assert.equal(value(head, "id"), "signal-lab", "the product id in the brand");
  assert.equal(value(head, "name"), undefined, "the name is the brand's");
  const standard = JSON.parse(readFileSync("src/brand/standard.json", "utf8"));
  assert.equal(standard.products["signal-lab"].name, conf.productName, "and the brand's name is the app's");
  assert.doesNotMatch(manifest, /^palette = /m, "so is the palette");
  assert.deepEqual(JSON.parse(/^scope = (\[.*\])$/m.exec(manifest)[1]), ["user", "machine"], "just for me first, for everyone on request (inst-scope)");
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
  assert.deepEqual(payload().map(([, name]) => name), ["signal-lab.exe", "signallab.exe", "LICENSE.txt"]);
  // PATH is the setup's capability (inst-path): the install folder, where signallab.exe is.
  const path = sections(manifest).find(([name]) => name === "path");
  assert.ok(path, "[path]");
  assert.equal(value(path[1], "dir"), undefined, "the install folder itself");
  assert.ok(!existsSync("src-tauri/installer/path.ps1"), "no script of our own for it");
  for (const program of ["signal-lab.exe", "signallab.exe"]) {
    assert.ok(manifest.includes(`"delete", "rule", "name=all", 'program={dir}\\${program}']`), `the notice's firewall rules for ${program} go with it`);
  }
});

test("the setup's firewall rules are the ones the app's notice makes (inst-firewall)", () => {
  const firewall = readFileSync("engine/src/firewall.rs", "utf8");
  const rules = sections(manifest).filter(([name]) => name === "firewall").map(([, lines]) => [value(lines, "program"), value(lines, "name")]);
  assert.deepEqual(rules, [["signal-lab.exe", "Signal Lab"], ["signallab.exe", "Signal Lab (command line)"]]);
  assert.match(firewall, /Some\("signallab"\) => "Signal Lab \(command line\)"/, "the command line's name, as the notice gives it");
  assert.match(firewall, /_ => "Signal Lab",/, "the app's");
});

test("1.x's setups are taken over and WebView2 is checked (inst-migrate, inst-prereq)", () => {
  const migrate = sections(manifest).find(([name]) => name === "migrate")[1];
  assert.deepEqual(value(migrate, "nsis"), [conf.productName], "Tauri's NSIS entry is the product name, under HKCU or HKLM");
  // Tauri derived the MSI's upgrade code from the product name: UUID v5 (DNS) of "<name>.exe.app.x64".
  assert.deepEqual(value(migrate, "msi"), [`{${uuid5(`${conf.productName}.exe.app.x64`).toUpperCase()}}`]);
  assert.equal(value(sections(manifest).find(([name]) => name === "prereq")[1], "id"), "webview2");
});

/** UUID version 5 in the DNS namespace (RFC 9562), as Tauri's bundler made the MSI's upgrade code. */
function uuid5(name) {
  const namespace = Buffer.from("6ba7b8109dad11d180b400c04fd430c8", "hex");
  const hash = createHash("sha1").update(Buffer.concat([namespace, Buffer.from(name, "utf8")])).digest();
  hash[6] = (hash[6] & 0x0f) | 0x50;
  hash[8] = (hash[8] & 0x3f) | 0x80;
  const hex = hash.subarray(0, 16).toString("hex");
  return `${hex.slice(0, 8)}-${hex.slice(8, 12)}-${hex.slice(12, 16)}-${hex.slice(16, 20)}-${hex.slice(20)}`;
}
test("the setup's window leaves the language and the answer about statistics for the app: setup-choice.json (inst-handoff, inst-statistics)", () => {
  const standard = JSON.parse(readFileSync("src/brand/standard.json", "utf8"));
  // ProAnima Setup writes it into the install folder; the app reads it beside the program.
  assert.match(readFileSync("src-tauri/client/src/setup.rs", "utf8"), new RegExp(`const FILE: &str = "${standard.handoff.file}";`));
  assert.match(manifest, /^statistics = true$/m, "the window asks, and the app takes the answer");
  assert.deepEqual(differences("src-tauri/client"), [], "the shared core is the brand's copy, unedited");
  assert.equal(standard.handoff.file, "setup-choice.json");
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
const SYSTEM_ENV = "SYSTEM\\CurrentControlSet\\Control\\Session Manager\\Environment";
const WEBVIEW2 = "SOFTWARE\\WOW6432Node\\Microsoft\\EdgeUpdate\\Clients\\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}";
const UPGRADE = "{67882EAF-6AA0-5B89-8FEB-4CD96CA9FB95}";

/** git in a folder, its output; the person's own configuration stays out of it. */
function git(cwd, ...args) {
  const env = { ...process.env, GIT_CONFIG_GLOBAL: "/dev/null", GIT_CONFIG_NOSYSTEM: "1", GIT_TERMINAL_PROMPT: "0" };
  const result = spawnSync("git", args, { cwd, encoding: "utf8", env });
  assert.equal(result.status, 0, `git ${args.join(" ")}: ${result.stderr}`);
  return result.stdout.trim();
}

test("setup/ comes out of a checkout like CI's: only setup/, no other file, no way back to the server", (t) => {
  const work = mkdtempSync(join(tmpdir(), "signal-lab-partial-"));
  t.after(() => rmSync(work, { recursive: true, force: true }));
  const [server, checkout] = [join(work, "server"), join(work, "checkout")];
  for (const dir of [join(server, ".tools"), join(server, "setup", "src"), checkout]) mkdirSync(dir, { recursive: true });
  writeFileSync(join(server, ".tools", "launch.json"), "{}\n");
  writeFileSync(join(server, "setup", "Cargo.toml"), "[package]\n");
  writeFileSync(join(server, "setup", "src", "main.rs"), "fn main() {}\n");
  git(server, "init", "-q");
  git(server, "add", ".");
  git(server, "-c", "user.name=test", "-c", "user.email=test@example.invalid", "commit", "-q", "-m", "brand");
  for (const key of ["uploadpack.allowFilter", "uploadpack.allowAnySHA1InWant"]) git(server, "config", key, "true");
  const commit = git(server, "rev-parse", "HEAD");

  // As actions/checkout does it with sparse-checkout: a fetch without file contents, then setup/ alone.
  git(checkout, "init", "-q");
  git(checkout, "remote", "add", "origin", pathToFileURL(server).href);
  git(checkout, "fetch", "-q", "--no-tags", "--filter=blob:none", "--depth=1", "origin", commit);
  git(checkout, "sparse-checkout", "set", "setup");
  git(checkout, "checkout", "-q", "--detach", commit);
  git(checkout, "remote", "set-url", "origin", pathToFileURL(join(work, "gone")).href);
  assert.match(git(checkout, "rev-list", "--objects", "--missing=print", commit), /^\?/m, "a file outside setup/ was never fetched");

  const archive = join(work, "setup.tar");
  archiveSetup(checkout, commit, archive);
  const names = readFileSync(archive, "latin1").match(/setup\/[\w./]*/g);
  assert.deepEqual([...new Set(names)].sort(), ["setup/", "setup/Cargo.toml", "setup/src/", "setup/src/main.rs"]);
});

test("ProAnima Setup installs, takes over 1.x, updates and uninstalls, in both scopes (sandbox)", { skip, timeout: 900_000 }, (t) => {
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
  const start = (exe, sandbox, args, status = 0) => {
    const result = spawnSync(exe, args, { encoding: "utf8", env: { ...process.env, PROANIMA_SETUP_SANDBOX: sandbox }, timeout: 120_000 });
    assert.equal(result.status, status, `${basename(exe)} ${args.join(" ")}: ${result.stderr}${result.stdout}`);
    const log = join(sandbox, "commands.log");
    const text = existsSync(log) ? readFileSync(log, "utf8") : "";
    rmSync(log, { force: true });
    return text;
  };
  /** A computer of its own: a sandbox, with WebView2 there unless asked. */
  const computer = (name, { webview = true } = {}) => {
    const sandbox = join(work, name);
    sandboxes.push(sandbox);
    const reg = registry(sandbox);
    if (webview) reg.write("HKLM", WEBVIEW2, "pv", "131.0.2903.70");
    return [sandbox, reg];
  };
  /** An argument as the sandbox writes it down: in quotes when it has a space. */
  const q = (arg) => (arg.includes(" ") ? `"${arg}"` : arg);
  const userPath = (reg) => reg.read("HKCU", "Environment", "Path");

  // Without WebView2 a silent run installs nothing and says so with its own code (inst-prereq).
  const [bare, regBare] = computer("bare", { webview: false });
  let log = start(setup, bare, ["/S"], 4);
  assert.ok(!existsSync(join(bare, "LocalAppData", "Programs", "Signal Lab")), "nothing installed");
  assert.doesNotMatch(log, /^component /m, "and nothing downloaded");
  assert.ok(!regBare.has("HKCU", `${UNINSTALL}\\SignalLab`));

  // ---- just for me, silent: the files, the shortcuts, Installed apps, the user's PATH, no firewall
  const [fresh, reg] = computer("fresh");
  reg.write("HKCU", "Environment", "Path", "C:\\Tools");
  log = start(setup, fresh, ["/S"]);
  const dir = join(fresh, "LocalAppData", "Programs", "Signal Lab");
  // setup-files.txt: what this install wrote, so an uninstall from a folder not its own takes only that.
  assert.deepEqual(readdirSync(dir).sort(), ["LICENSE.txt", "setup-files.txt", "signal-lab.exe", "signallab.exe", "uninstall.exe"]);
  assert.equal(readFileSync(join(dir, "signallab.exe"), "utf8"), "new signallab.exe");
  for (const place of ["StartMenu", "Desktop"]) assert.ok(existsSync(join(fresh, place, "Signal Lab.lnk")), `${place} shortcut`);
  assert.equal(reg.read("HKCU", `${UNINSTALL}\\SignalLab`, "DisplayName"), "Signal Lab");
  assert.equal(reg.read("HKCU", `${UNINSTALL}\\SignalLab`, "DisplayVersion"), version());
  assert.equal(reg.read("HKCU", `${UNINSTALL}\\SignalLab`, "Publisher"), "ProAnima Studio");
  assert.equal(reg.read("HKCU", `${UNINSTALL}\\SignalLab`, "InstallLocation"), dir);
  assert.equal(userPath(reg), `C:\\Tools;${dir}`, "signallab in every new terminal");
  assert.match(log, /^notify environment$/m, "and Windows is told");
  assert.doesNotMatch(log, /^firewall /m, "no firewall rule just for me");
  assert.doesNotMatch(log, /^launch /m, "a silent install without /R starts nothing");

  log = start(join(dir, "uninstall.exe"), fresh, ["--uninstall", "/S"]);
  assert.equal(userPath(reg), "C:\\Tools", "PATH as it was");
  for (const exe of ["signal-lab.exe", "signallab.exe"]) assert.ok(log.includes(`netsh.exe advfirewall firewall delete rule name=all "program=${dir}\\${exe}"`), log);
  assert.ok(!reg.has("HKCU", `${UNINSTALL}\\SignalLab`), "the entry is gone");
  for (const place of ["StartMenu", "Desktop"]) assert.ok(!existsSync(join(fresh, place, "Signal Lab.lnk")), `${place} shortcut gone`);
  assert.match(log, /^remove-after-exit .*Signal Lab\\\.proanima-removed-\S+ .*Signal Lab$/m, "the folder goes once the uninstaller has quit");
  assert.ok(readdirSync(dir).every((name) => name.startsWith(".proanima-removed-")), "the uninstaller stepped aside: a new install here is safe");

  // ---- for everyone, as an organisation deploys it: Program Files, HKLM, the system's PATH, the firewall
  const [shared, regShared] = computer("shared");
  log = start(setup, shared, ["--silent", "--scope", "machine", "--set", "desktop=off"]);
  const all = join(shared, "ProgramFiles", "Signal Lab");
  assert.ok(existsSync(join(all, "signal-lab.exe")));
  assert.equal(regShared.read("HKLM", `${UNINSTALL}\\SignalLab`, "InstallLocation"), all);
  assert.ok(!regShared.has("HKCU", `${UNINSTALL}\\SignalLab`));
  assert.ok(existsSync(join(shared, "CommonStartMenu", "Signal Lab.lnk")) && !existsSync(join(shared, "CommonDesktop", "Signal Lab.lnk")));
  assert.equal(regShared.read("HKLM", SYSTEM_ENV, "Path"), all);
  assert.ok(log.includes(`firewall add "Signal Lab" ${join(all, "signal-lab.exe")}`), log);
  assert.ok(log.includes(`firewall add "Signal Lab (command line)" ${join(all, "signallab.exe")}`), log);
  // An update keeps the scope; --no-firewall takes the rules away.
  log = start(setup, shared, ["/S", "--no-firewall"]);
  assert.ok(!existsSync(join(shared, "LocalAppData", "Programs", "Signal Lab")), "no second copy just for me");
  assert.ok(log.includes(`firewall remove "Signal Lab" ${join(all, "signal-lab.exe")}`), log);
  log = start(join(all, "uninstall.exe"), shared, ["--uninstall", "/S"]);
  assert.equal(regShared.read("HKLM", SYSTEM_ENV, "Path"), "", "the system's PATH as it was");
  assert.ok(!regShared.has("HKLM", `${UNINSTALL}\\SignalLab`));

  // ---- Signal Lab 1.x for this user, Tauri's NSIS setup, updated as its updater starts the new one
  const [old, reg1] = computer("old");
  const mine = join(old, "LocalAppData", "Signal Lab");
  mkdirSync(mine, { recursive: true });
  writeFileSync(join(mine, "signal-lab.exe"), "1.3.0");
  writeFileSync(join(mine, "uninstall.exe"), "nsis");
  reg1.write("HKCU", "Software\\ProAnimaStudio\\Signal Lab", "", mine);
  reg1.write("HKCU", "Software\\ProAnimaStudio\\Signal Lab", "Installer Language", "1049");
  reg1.write("HKCU", `${UNINSTALL}\\Signal Lab`, "UninstallString", `"${join(mine, "uninstall.exe")}"`);
  reg1.write("HKCU", `${UNINSTALL}\\Signal Lab`, "InstallLocation", `"${mine}"`);
  reg1.write("HKCU", `${UNINSTALL}\\Signal Lab`, "DisplayVersion", "1.3.0");
  reg1.write("HKCU", "Environment", "Path", mine); // 1.x's hooks put its folder on the user's PATH
  // What tauri-plugin-updater starts (installMode passive): /P /UPDATE /R /ARGS.
  log = start(setup, old, ["/P", "/UPDATE", "/R", "/ARGS"]);
  assert.ok(log.includes(`run ${q(join(mine, "uninstall.exe"))} /S _?=${mine}`), `1.x's own uninstaller, in place: ${log}`);
  assert.equal(readFileSync(join(mine, "signal-lab.exe"), "utf8"), "new signal-lab.exe", "updated in its folder");
  assert.ok(existsSync(join(mine, "signallab.exe")));
  assert.ok(!existsSync(join(old, "LocalAppData", "Programs", "Signal Lab")), "not a second copy");
  assert.equal(reg1.read("HKCU", `${UNINSTALL}\\SignalLab`, "InstallLocation"), mine);
  assert.ok(!reg1.has("HKCU", `${UNINSTALL}\\Signal Lab`), "1.x's entry for this user is gone");
  assert.ok(!reg1.has("HKCU", "Software\\ProAnimaStudio"), "and the key that remembered its folder");
  assert.equal(userPath(reg1), mine);
  assert.match(log, /^close-window Tauri Window \[Signal Lab — ProAnima Studio\|Signal Lab\]$/m, "the running app was asked to close");
  assert.ok(log.trimEnd().endsWith(`launch ${join(mine, "signal-lab.exe")}`), `and started again (/R): ${log}`);

  // ---- 1.x for everyone (NSIS under HKLM): taken over in Program Files, for everyone
  const [nsis, regN] = computer("nsis-everyone");
  const everyone = join(nsis, "ProgramFiles", "Signal Lab");
  mkdirSync(everyone, { recursive: true });
  writeFileSync(join(everyone, "signal-lab.exe"), "1.3.0");
  writeFileSync(join(everyone, "uninstall.exe"), "nsis");
  regN.write("HKLM", `${UNINSTALL}\\Signal Lab`, "UninstallString", `"${join(everyone, "uninstall.exe")}"`);
  regN.write("HKLM", `${UNINSTALL}\\Signal Lab`, "DisplayVersion", "1.3.0");
  // 1.x for everyone had the firewall rules and a desktop shortcut: an update keeps both.
  regN.write("HKLM", "Sandbox\\Firewall", "Signal Lab", join(everyone, "signal-lab.exe"));
  regN.write("HKLM", "Sandbox\\Firewall", "Signal Lab (command line)", join(everyone, "signallab.exe"));
  mkdirSync(join(nsis, "CommonDesktop"), { recursive: true });
  writeFileSync(join(nsis, "CommonDesktop", "Signal Lab.lnk"), "1.x");
  log = start(setup, nsis, ["/S"]);
  assert.ok(log.includes(`run ${q(join(everyone, "uninstall.exe"))} /S _?=${everyone}`), log);
  assert.equal(readFileSync(join(everyone, "signal-lab.exe"), "utf8"), "new signal-lab.exe");
  assert.equal(regN.read("HKLM", `${UNINSTALL}\\SignalLab`, "InstallLocation"), everyone, "for everyone still");
  assert.ok(!regN.has("HKLM", `${UNINSTALL}\\Signal Lab`));
  assert.ok(log.includes(`firewall add "Signal Lab" ${join(everyone, "signal-lab.exe")}`), log);
  assert.ok(existsSync(join(nsis, "CommonDesktop", "Signal Lab.lnk")), "the desktop shortcut it had");

  // ---- 1.x's MSI (for everyone): msiexec removes it by its product code, found by the upgrade code
  const [msi, regM] = computer("msi");
  const product = "{1038495D-FA1B-4CAD-BD19-95BF94E3E9B0}";
  const msiDir = join(msi, "ProgramFiles", "Signal Lab");
  mkdirSync(msiDir, { recursive: true });
  writeFileSync(join(msiDir, "signal-lab.exe"), "1.3.0");
  regM.write("HKLM", `Sandbox\\Msi\\${UPGRADE}`, "ProductCode", product);
  regM.write("HKLM", `${UNINSTALL}\\${product}`, "InstallLocation", `${msiDir}\\`);
  regM.write("HKLM", `${UNINSTALL}\\${product}`, "DisplayVersion", "1.3.0");
  regM.write("HKLM", SYSTEM_ENV, "Path", `C:\\Windows;${msiDir}\\`); // the MSI's [INSTALLDIR], as WiX writes it
  log = start(setup, msi, ["/S"]);
  assert.match(log, new RegExp(`msiexec\\.exe"? /x \\${product.slice(0, -1)}\\} /qn /norestart$`, "m"), log);
  assert.equal(readFileSync(join(msiDir, "signal-lab.exe"), "utf8"), "new signal-lab.exe");
  assert.equal(regM.read("HKLM", `${UNINSTALL}\\SignalLab`, "InstallLocation"), msiDir);
  assert.match(regM.read("HKLM", SYSTEM_ENV, "Path"), /^C:\\Windows;/, "the system's PATH keeps its other entries");
  assert.ok(regM.read("HKLM", SYSTEM_ENV, "Path").toLowerCase().includes(msiDir.toLowerCase()), "and signallab, as the MSI had it");
  // The MSI had neither firewall rules nor a desktop shortcut: a fleet's update adds neither.
  assert.doesNotMatch(log, /^firewall add /m, `no firewall rules the copy never had: ${log}`);
  assert.ok(!existsSync(join(msi, "CommonDesktop", "Signal Lab.lnk")), "no desktop shortcut it never had");
  assert.ok(existsSync(join(msi, "CommonStartMenu", "Signal Lab.lnk")), "the Start menu's, as always");
});
