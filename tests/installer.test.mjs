import test from "node:test";
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";

const conf = JSON.parse(readFileSync("src-tauri/tauri.conf.json", "utf8"));
const windows = conf.bundle.windows;

/** Width, height and bits per pixel of a BMP file, from its header. */
function bmp(path) {
  const bytes = readFileSync(path);
  assert.equal(bytes.toString("latin1", 0, 2), "BM", `${path} is a BMP`);
  return { width: bytes.readInt32LE(18), height: Math.abs(bytes.readInt32LE(22)), bits: bytes.readUInt16LE(28) };
}

test("the installers' artwork exists at the sizes NSIS and WiX draw it", () => {
  const expected = [
    [windows.nsis.sidebarImage, 164, 314],
    [windows.nsis.headerImage, 150, 57],
    [windows.nsis.uninstallerHeaderImage, 150, 57],
    [windows.wix.dialogImagePath, 493, 312],
    [windows.wix.bannerPath, 493, 58],
  ];
  for (const [file, width, height] of expected) {
    assert.ok(file, "every image is configured");
    const path = join("src-tauri", file);
    assert.ok(existsSync(path), `${path} exists (python scripts/gen-installer-art.py)`);
    assert.deepEqual(bmp(path), { width, height, bits: 24 }, path);
  }
  assert.ok(existsSync(join("src-tauri", windows.nsis.installerIcon)), "the installer has the app's icon");
});

test("installing takes few steps, in the interface's languages", () => {
  assert.equal(conf.bundle.licenseFile, undefined, "MIT asks for no acceptance, so there is no license page to click through");
  // NSIS's own names for the languages of src/lib/locales/index.ts, in its order.
  assert.deepEqual(windows.nsis.languages, ["English", "Russian", "Spanish", "French", "German", "PortugueseBR", "SimpChinese", "Japanese", "Korean", "Hindi", "Arabic"]);
  assert.equal(windows.nsis.displayLanguageSelector, true);
  assert.equal(windows.nsis.installMode, "both", "per user without admin rights, or for every user of a show PC");
});

test("the language picked in the setup's window reaches the app once: setup-choice.json (inst-handoff)", () => {
  // As checked out: CRLF on a Windows runner, LF elsewhere.
  const handoff = readFileSync("src-tauri/installer/handoff.nsh", "utf8").replace(/\r\n/g, "\n");
  const hooks = readFileSync("src-tauri/installer/hooks.nsh", "utf8").replace(/\r\n/g, "\n");
  const standard = JSON.parse(readFileSync("src/brand/standard.json", "utf8"));
  const locales = readFileSync("src/lib/locales/index.ts", "utf8");
  const codes = [...locales.matchAll(/\{ code: "([^"]+)"/g)].map((found) => found[1]);
  assert.match(handoff, new RegExp(`!define SIGNALLAB_HANDOFF_FILE "${standard.handoff.file}"`), "the brand's file name");
  // Every language of the setup, under the interface's code for it: each of the set once.
  const cases = [...handoff.matchAll(/\$\{Case\} \$\{LANG_([A-Z]+)\}\s+StrCpy \$\{OUT\} "([^"]+)"/g)].map((found) => [found[1], found[2]]);
  assert.deepEqual(cases.map(([name]) => name), windows.nsis.languages.map((name) => name.toUpperCase()));
  assert.deepEqual(cases.map(([, code]) => code).sort(), [...codes].sort());
  assert.deepEqual(cases.find(([name]) => name === "PORTUGUESEBR")?.[1], "pt-BR");
  assert.deepEqual(cases.find(([name]) => name === "SIMPCHINESE")?.[1], "zh-Hans");
  const matched = [...handoff.matchAll(/!insertmacro SIGNALLAB_HANDOFF_MATCH \$\{LANG_([A-Z]+)\}/g)].map((found) => found[1]);
  assert.deepEqual(matched, windows.nsis.languages.map((name) => name.toUpperCase()), "the window opens in one of them");
  assert.equal(windows.nsis.languages[0], "English", "and in the first, English, when the system's is none of them");
  // Written after the files by an interactive first setup only; removed by every setup and the uninstaller.
  assert.match(hooks, /!include "\$\{SIGNALLAB_INSTALLER_DIR\}\\handoff\.nsh"/);
  assert.match(hooks, /!macro NSIS_HOOK_POSTINSTALL[^]*!insertmacro SIGNALLAB_HANDOFF\n!macroend/);
  assert.match(hooks, /!macro NSIS_HOOK_PREUNINSTALL[^]*Delete "\$INSTDIR\\\$\{SIGNALLAB_HANDOFF_FILE\}"/);
  assert.match(handoff, /!macro SIGNALLAB_HANDOFF\n\s+Delete[^]*\$\{IfNot\} \$\{Silent\}[^]*\$PassiveMode <> 1[^]*\$UpdateMode <> 1[^]*"Installer Language"/);
  // The app reads it beside the program.
  assert.match(readFileSync("src-tauri/src/lib.rs", "utf8"), new RegExp(`const HANDOFF_FILE: &str = "${standard.handoff.file}";`));
});

test("the installer's messages Tauri or NSIS lack: Tauri's in Hindi, the who-to-install-for page in Korean", () => {
  // Tauri's English.nsh: every name it uses, with the values NSIS fills in.
  const TAURI = {
    addOrReinstall: [], alreadyInstalled: [], alreadyInstalledLong: ["${PRODUCTNAME}", "${VERSION}"],
    appRunning: ["{{product_name}}"], appRunningOkKill: ["{{product_name}}", "$\\n"], chooseMaintenanceOption: [],
    choowHowToInstall: ["${PRODUCTNAME}"], createDesktop: [], dontUninstall: [], dontUninstallDowngrade: [],
    failedToKillApp: ["{{product_name}}"], installingWebview2: [], newerVersionInstalled: ["${PRODUCTNAME}"], older: [],
    olderOrUnknownVersionInstalled: ["$R4", "${PRODUCTNAME}"], silentDowngrades: ["$\\n"], unableToUninstall: [],
    uninstallApp: ["${PRODUCTNAME}"], uninstallBeforeInstalling: [], unknown: [], webview2AbortError: [],
    webview2DownloadError: ["$0"], webview2DownloadSuccess: [], webview2Downloading: [], webview2InstallError: ["$1"],
    webview2InstallSuccess: [], deleteAppData: [],
  };
  // NSIS's Korean.nsh has no MultiUser page and falls back to English for it.
  const MULTIUSER = {
    MULTIUSER_TEXT_INSTALLMODE_TITLE: [], MULTIUSER_TEXT_INSTALLMODE_SUBTITLE: ["$(^NameDA)"],
    MULTIUSER_INNERTEXT_INSTALLMODE_TOP: ["$(^NameDA)", "$(^ClickNext)"],
    MULTIUSER_INNERTEXT_INSTALLMODE_ALLUSERS: [], MULTIUSER_INNERTEXT_INSTALLMODE_CURRENTUSER: [],
  };
  const OURS = { Hindi: [/\p{Script=Devanagari}/u, TAURI], Korean: [/\p{Script=Hangul}/u, { ...TAURI, ...MULTIUSER }] };
  assert.deepEqual(Object.keys(windows.nsis.customLanguageFiles ?? {}).sort(), Object.keys(OURS).sort());
  for (const [language, [script, names]] of Object.entries(OURS)) {
    const bytes = readFileSync(join("src-tauri", windows.nsis.customLanguageFiles[language]));
    assert.notEqual(bytes.subarray(0, 3).toString("hex"), "efbbbf", `${language}: plain UTF-8 — Tauri adds the BOM as it copies the file, and makensis stops at a second one`);
    const id = new RegExp(String.raw`^LangString (\w+) \$\{LANG_${language.toUpperCase()}\} "(.*)"$`, "gm");
    const texts = new Map([...bytes.toString("utf8").matchAll(id)].map((found) => [found[1], found[2]]));
    assert.deepEqual([...texts.keys()].sort(), Object.keys(names).sort(), `${language}: every message, once`);
    for (const [name, values] of Object.entries(names)) {
      for (const value of values) assert.ok(texts.get(name).includes(value), `${language} ${name} keeps ${value}`);
      assert.match(texts.get(name), script, `${language} ${name} is in the language`);
    }
  }
});

test("the command line comes with the app: in the setup, the MSI and the Linux packages", () => {
  assert.equal(conf.build.beforeBundleCommand, "node scripts/cli-bundle.mjs", "signallab is built before the installers are");
  const hooks = readFileSync(join("src-tauri", windows.nsis.installerHooks), "utf8");
  for (const piece of ["NSIS_HOOK_POSTINSTALL", "NSIS_HOOK_PREUNINSTALL", "signallab.exe", "path.ps1", "/NOPATH", "/NOFIREWALL", "profile=private,domain"]) {
    assert.ok(hooks.includes(piece), `hooks.nsh: ${piece}`);
  }
  assert.ok(existsSync("src-tauri/installer/path.ps1"));
  assert.deepEqual(windows.wix.fragmentPaths, ["installer/cli.wxs"]);
  const fragment = readFileSync("src-tauri/installer/cli.wxs", "utf8");
  for (const id of windows.wix.componentRefs) assert.ok(fragment.includes(`Component Id="${id}"`), id);
  assert.ok(fragment.includes('Name="PATH"') && fragment.includes('Permanent="no"'), "the MSI puts the folder on PATH and takes it off again");
  for (const format of ["deb", "rpm"]) assert.equal(conf.bundle.linux[format].files["/usr/bin/signallab"], "../target/release/signallab", format);
});

test("PATH: the folder goes on once, comes off cleanly, and nothing else on it changes", { skip: process.platform !== "win32" && "Windows only" }, () => {
  const key = `Software\\SignalLabPathTest-${process.pid}`;
  const ps = (script) => spawnSync("powershell.exe", ["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", script], { encoding: "utf8" });
  const value = () => ps(`$k = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey('${key}'); $k.GetValue('Path', '', 'DoNotExpandEnvironmentNames') + '|' + $k.GetValueKind('Path')`).stdout.trim();
  const path = (flag, folder) => ps(`& 'src-tauri\\installer\\path.ps1' ${flag} '${folder}' -Key '${key}'`);
  try {
    ps(`[Microsoft.Win32.Registry]::CurrentUser.CreateSubKey('${key}').SetValue('Path', '%USERPROFILE%\\bin;C:\\Tools', 'ExpandString')`);
    assert.equal(path("-Add", "C:\\Program Files\\Signal Lab").status, 0);
    assert.equal(path("-Add", "C:\\Program Files\\Signal Lab\\").status, 0);
    assert.equal(value(), "%USERPROFILE%\\bin;C:\\Tools;C:\\Program Files\\Signal Lab|ExpandString", "once, with %USERPROFILE% kept as it was");
    assert.equal(path("-Remove", "c:\\program files\\signal lab").status, 0);
    assert.equal(value(), "%USERPROFILE%\\bin;C:\\Tools|ExpandString");
  } finally {
    ps(`[Microsoft.Win32.Registry]::CurrentUser.DeleteSubKeyTree('${key}', $false)`);
  }
});
