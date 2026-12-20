#!/usr/bin/env node
// The GitHub side of a release, used by .github/workflows/release.yml.
//
//   node scripts/github-release.mjs draft v1.2.3       create (or refresh) the draft release, notes from CHANGELOG.md
//   node scripts/github-release.mjs checksums v1.2.3   SHA256SUMS.txt of every asset, uploaded next to them
//   node scripts/github-release.mjs upload v1.2.3 FILE…  files of a build into the draft (the Windows installer, the command line's archives)
//   node scripts/github-release.mjs updater v1.2.3     the Windows installer into latest.json, next to tauri-action's Linux entries
//
// publishedReleases() is used by scripts/image.mjs to tag the server image.
//
// Needs GITHUB_TOKEN (or GH_TOKEN) with contents: write. GITHUB_REPOSITORY
// defaults to ProAnima/SignalLab. A published release is never modified:
// publishing is a person's decision, made on the releases page.

import { createHash } from "node:crypto";
import { appendFileSync, readFileSync } from "node:fs";
import { basename } from "node:path";
import { releaseNotes } from "./changelog.mjs";
import { fail, isMain } from "./lib.mjs";

const repository = process.env.GITHUB_REPOSITORY || "ProAnima/SignalLab";
const token = process.env.GITHUB_TOKEN || process.env.GH_TOKEN;
const API = `https://api.github.com/repos/${repository}`;
const UPLOADS = `https://uploads.github.com/repos/${repository}`;
const SUMS = "SHA256SUMS.txt";
const LATEST = "latest.json";

/** What an asset is served as, by its name. */
function contentType(name) {
  if (name.endsWith(".zip")) return "application/zip";
  if (name.endsWith(".gz")) return "application/gzip";
  if (name.endsWith(".json")) return "application/json";
  if (name.endsWith(".sig") || name.endsWith(".txt")) return "text/plain";
  return "application/octet-stream";
}

/**
 * latest.json with the Windows installer as the one Windows entry. Tauri's updater looks for
 * `windows-x86_64-<bundle type>` first, then `windows-x86_64`: NSIS and MSI copies of 1.x and the
 * new installer's copies all land here. The link sits beside the Linux ones (tauri-action's base).
 */
export function withWindows(latest, { name, signature, repository: repo = repository }) {
  if (!latest?.platforms || typeof latest.platforms !== "object") throw new Error(`${LATEST} has no platforms`);
  if (!signature?.trim()) throw new Error(`${name}.sig is empty`);
  const linux = Object.values(latest.platforms).find((entry) => entry?.url)?.url;
  const base = linux ? new URL(".", linux).href : `https://github.com/${repo}/releases/latest/download/`;
  const platforms = Object.fromEntries(Object.entries(latest.platforms).filter(([key]) => !key.startsWith("windows-")));
  platforms["windows-x86_64"] = { signature: signature.trim(), url: new URL(encodeURIComponent(name), base).href };
  return { ...latest, platforms };
}

async function github(url, { method = "GET", body, headers = {}, raw = false } = {}) {
  const response = await fetch(url, {
    method,
    headers: { ...(token && { Authorization: `Bearer ${token}` }), Accept: "application/vnd.github+json", "X-GitHub-Api-Version": "2022-11-28", ...headers },
    body,
  });
  if (!response.ok) throw new Error(`${method} ${url} → ${response.status} ${await response.text()}`);
  return raw ? response : response.status === 204 ? null : response.json();
}

/** The release for `tag`, drafts included (the tag lookup endpoint skips drafts). */
async function findRelease(tag) {
  for (let page = 1; page < 20; page++) {
    const releases = await github(`${API}/releases?per_page=100&page=${page}`);
    const found = releases.find((release) => release.tag_name === tag);
    if (found || releases.length < 100) return found ?? null;
  }
  return null;
}

/** Every published release (no drafts) as `{version, prerelease}`. */
export async function publishedReleases() {
  const found = [];
  for (let page = 1; page < 20; page++) {
    const releases = await github(`${API}/releases?per_page=100&page=${page}`);
    for (const release of releases.filter((item) => !item.draft)) {
      found.push({ version: release.tag_name.replace(/^v/, ""), prerelease: release.prerelease });
    }
    if (releases.length < 100) break;
  }
  return found;
}

function output(name, value) {
  if (process.env.GITHUB_OUTPUT) appendFileSync(process.env.GITHUB_OUTPUT, `${name}=${value}\n`);
}

function summary(text) {
  if (process.env.GITHUB_STEP_SUMMARY) appendFileSync(process.env.GITHUB_STEP_SUMMARY, `${text}\n`);
}

async function draft(tag) {
  const version = tag.replace(/^v/, "");
  const body = releaseNotes(version);
  const existing = await findRelease(tag);
  let release;
  if (existing && !existing.draft) {
    fail(`${tag} is already published (${existing.html_url}); a published release is not modified`);
  } else if (existing) {
    release = await github(`${API}/releases/${existing.id}`, { method: "PATCH", body: JSON.stringify({ body, name: `Signal Lab ${version}` }) });
    console.log(`refreshed the draft for ${tag}: ${release.html_url}`);
  } else {
    release = await github(`${API}/releases`, {
      method: "POST",
      body: JSON.stringify({ tag_name: tag, name: `Signal Lab ${version}`, body, draft: true, prerelease: version.includes("-") }),
    });
    console.log(`created a draft for ${tag}: ${release.html_url}`);
  }
  output("id", release.id);
  summary(`Draft release for **${tag}**: ${release.html_url}`);
}

async function download(asset) {
  const response = await github(`${API}/releases/assets/${asset.id}`, { headers: { Accept: "application/octet-stream" }, raw: true });
  return Buffer.from(await response.arrayBuffer());
}

async function updater(tag) {
  const release = await findRelease(tag);
  if (!release) fail(`no release for ${tag}`);
  if (!release.draft) fail(`${tag} is already published; its assets are not changed`);
  const assets = await github(`${API}/releases/${release.id}/assets?per_page=100`);
  const name = `Signal-Lab-Setup-${tag.replace(/^v/, "")}.exe`;
  const find = (wanted) => assets.find((asset) => asset.name === wanted) ?? fail(`the draft for ${tag} has no ${wanted}`);
  const latest = JSON.parse((await download(find(LATEST))).toString("utf8"));
  const signature = (await download(find(`${name}.sig`))).toString("utf8");
  find(name);
  const next = withWindows(latest, { name, signature });
  await github(`${API}/releases/assets/${find(LATEST).id}`, { method: "DELETE" });
  await github(`${UPLOADS}/releases/${release.id}/assets?name=${LATEST}`, {
    method: "POST",
    headers: { "Content-Type": contentType(LATEST) },
    body: JSON.stringify(next, null, 2) + "\n",
  });
  console.log(`${LATEST}: ${Object.keys(next.platforms).join(", ")}`);
  summary(`\`${LATEST}\`: ${Object.keys(next.platforms).map((key) => `\`${key}\``).join(", ")}`);
}

async function sha256(asset) {
  // The asset endpoint redirects to storage; fetch drops the token across that redirect.
  const response = await github(`${API}/releases/assets/${asset.id}`, { headers: { Accept: "application/octet-stream" }, raw: true });
  const hash = createHash("sha256");
  for await (const chunk of response.body) hash.update(chunk);
  return hash.digest("hex");
}

async function checksums(tag) {
  const release = await findRelease(tag);
  if (!release) fail(`no release for ${tag}`);
  if (!release.draft) fail(`${tag} is already published; its assets are not changed`);
  const assets = (await github(`${API}/releases/${release.id}/assets?per_page=100`)).filter((asset) => asset.name !== SUMS);
  if (!assets.length) fail(`the release for ${tag} has no assets to sum`);
  const lines = [];
  for (const asset of assets.sort((a, b) => a.name.localeCompare(b.name))) {
    const sum = await sha256(asset);
    lines.push(`${sum}  ${asset.name}`);
    console.log(`${sum}  ${asset.name} (${(asset.size / 1048576).toFixed(1)} MiB)`);
  }
  const old = (await github(`${API}/releases/${release.id}/assets?per_page=100`)).find((asset) => asset.name === SUMS);
  if (old) await github(`${API}/releases/assets/${old.id}`, { method: "DELETE" });
  await github(`${UPLOADS}/releases/${release.id}/assets?name=${SUMS}`, {
    method: "POST",
    headers: { "Content-Type": "text/plain" },
    body: lines.join("\n") + "\n",
  });
  summary(`\`${SUMS}\`\n\n\`\`\`\n${lines.join("\n")}\n\`\`\`\n\nReview and publish: ${release.html_url}`);
}

/** Files into the draft for `tag`, each replacing an asset of the same name (a rebuilt tag). */
async function upload(tag, files) {
  const release = await findRelease(tag);
  if (!release) fail(`no release for ${tag}`);
  if (!release.draft) fail(`${tag} is already published; its assets are not changed`);
  const assets = await github(`${API}/releases/${release.id}/assets?per_page=100`);
  for (const file of files) {
    const name = basename(file);
    const old = assets.find((asset) => asset.name === name);
    if (old) await github(`${API}/releases/assets/${old.id}`, { method: "DELETE" });
    const bytes = readFileSync(file);
    await github(`${UPLOADS}/releases/${release.id}/assets?name=${encodeURIComponent(name)}`, {
      method: "POST",
      headers: { "Content-Type": contentType(name) },
      body: bytes,
    });
    console.log(`uploaded ${name} (${(bytes.length / 1048576).toFixed(1)} MiB) to the draft for ${tag}`);
  }
}

if (isMain(import.meta.url)) {
  const [command, tag, ...files] = process.argv.slice(2);
  if (!token) fail("GITHUB_TOKEN (or GH_TOKEN) is required");
  const known = { draft, checksums, updater, upload: (version) => upload(version, files) };
  if (!tag || !/^v\d/.test(tag) || !Object.hasOwn(known, command) || (command === "upload" && !files.length)) {
    fail("usage: node scripts/github-release.mjs draft|checksums|updater vX.Y.Z | upload vX.Y.Z FILE…");
  }
  const work = known[command](tag);
  work.catch((error) => fail(error.message ?? String(error)));
}
