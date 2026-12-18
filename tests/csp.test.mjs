// The interface's Content Security Policy, the same on both front doors (ProAnima
// Brand sec-shell-csp, sec-inj-html): the desktop app's window (tauri.conf.json,
// sent by Tauri with every page of the app, the documentation's window included)
// and the server's pages (server/src/routes.rs). Scripts only from the app itself,
// never inline or evaluated, nothing loaded from the network; the desktop app adds
// only the bridge to its engine (Tauri's IPC: ipc://localhost, http://ipc.localhost
// on Windows). The end-to-end tour fails on any violation (tests/e2e/page.ts).
import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const conf = JSON.parse(readFileSync(new URL("../src-tauri/tauri.conf.json", import.meta.url), "utf8"));
const routes = readFileSync(new URL("../server/src/routes.rs", import.meta.url), "utf8");

/** `a b; c d` → { a: ["b"], c: ["d"] } */
const parse = (text) => Object.fromEntries(text.split(";").map((part) => part.trim()).filter(Boolean)
  .map((part) => { const [name, ...sources] = part.split(/\s+/); return [name, sources]; }));

const desktop = Object.fromEntries(Object.entries(conf.app.security.csp).map(([name, sources]) => [name, sources.split(/\s+/)]));
const server = parse(/const CSP: &str = "([^]*?)";/.exec(routes)[1].replace(/\\\s*\n\s*/g, " "));

test("the desktop app has a policy: scripts only its own, nothing from the network", () => {
  assert.ok(conf.app.security.csp, "sec-shell-csp: never null");
  assert.equal(conf.app.security.dangerousDisableAssetCspModification, undefined, "Tauri adds its own nonces and hashes");
  for (const policy of [desktop, server]) {
    assert.deepEqual(policy["default-src"], ["'self'"]);
    assert.deepEqual(policy["script-src"], ["'self'"], "no 'unsafe-inline', no 'unsafe-eval', no host");
    assert.deepEqual(policy["object-src"], ["'none'"]);
    assert.deepEqual(policy["base-uri"], ["'none'"]);
    assert.deepEqual(policy["frame-ancestors"], ["'none'"]);
    for (const [name, sources] of Object.entries(policy)) {
      for (const source of sources) assert.doesNotMatch(source, /^(https?:\/\/(?!ipc\.localhost$)|\*|'unsafe-eval'|'wasm-unsafe-eval'|blob:)/, `${name} ${source}`);
    }
  }
});

test("both front doors send the same policy; the desktop app adds only its engine's bridge", () => {
  const { "connect-src": connect, ...rest } = desktop;
  const { "connect-src": serverConnect, ...serverRest } = server;
  assert.deepEqual(rest, serverRest);
  assert.deepEqual(connect, [...serverConnect, "ipc:", "http://ipc.localhost"]);
});

test("the built pages need nothing the policy forbids: no inline script or style element", () => {
  for (const file of ["../index.html"]) {
    const html = readFileSync(new URL(file, import.meta.url), "utf8");
    assert.doesNotMatch(html, /<script(?![^>]*\bsrc=)[^>]*>/, `${file}: an inline script`);
    assert.doesNotMatch(html, /<style[\s>]/, `${file}: a style element (Tauri would give style-src a nonce, and inline styles would stop)`);
    assert.doesNotMatch(html, /\son[a-z]+=/i, `${file}: an inline handler`);
  }
});
