/**
 * What About says and where its links go (ProAnima Brand `about-content`,
 * `about-copyright`, `about-links`, `about-details`). Pure.
 */
import type { AppInfo } from "./api";

export const REPOSITORY = "https://github.com/ProAnima/SignalLab";
/** Third-party components and their licences; the same texts ship in public/licenses/. */
export const NOTICES = `${REPOSITORY}/blob/main/THIRD-PARTY-NOTICES.md`;
/** `name.contact`: the studio's address, the feedback form's way out when it cannot send (fb-result). */
export const CONTACT = "info@proanima.net";
/** `name.copyright`: the studio, never a person's name or address. */
export const COPYRIGHT = "© 2026 ProAnima Studio";
/** What Signal Lab sends anywhere: update checks, statistics, feedback (the documentation's page). */
export const PRIVACY_PAGE = "server/security#outside";
/** Every keyboard shortcut. */
export const SHORTCUTS_PAGE = "reference/shortcuts";

/**
 * "Support the project" (`about-support`): Signal Lab is open source, so About may
 * carry one quiet link to the studio's sponsor page, under the copyright, with the
 * brand's `support.note` beside it. It shows only once the brand publishes that
 * page (`standard.support.published`); a test holds both values to
 * src/brand/standard.json, so the copy of the brand that publishes it says so here.
 */
export const SUPPORT = { url: "https://github.com/sponsors/ProAnima", published: false } as const;

/**
 * The studio's site speaks every language of the brand's set, each under its
 * folder; Brazilian Portuguese and Chinese keep the folders they were published
 * under (`pt-br`, `zh`). Anything else gets the English page.
 */
const SITE_LANGUAGES: Record<string, string> = {
  ru: "ru", en: "en", de: "de", fr: "fr", es: "es", "pt-BR": "pt-br", "zh-Hans": "zh", ja: "ja", ko: "ko", hi: "hi", ar: "ar",
};
const siteFolder = (lang: string) => SITE_LANGUAGES[lang] ?? "en";

/** Signal Lab's page on the studio's site, in the interface's language. */
export function productSite(lang: string): string {
  return `https://proanima.net/${siteFolder(lang)}/products/signal-lab/`;
}

/** The studio's terms, where the legal line `name.legal` lives (`about-links`), in the interface's language. */
export function legalPage(lang: string): string {
  return `https://proanima.net/${siteFolder(lang)}/terms/`;
}

/** What is new in this version: its release's notes. */
export function releaseNotes(version: string): string {
  return `${REPOSITORY}/releases/tag/v${version}`;
}

/** *Copy details*: version, build, system and language, to paste into a message to the studio. */
export function aboutDetails({ version, build, info, lang }: { version: string; build: string; info: AppInfo | null; lang: string }): string {
  return [
    `Signal Lab ${version} (${build})`,
    `System: ${info ? `${info.os} ${info.arch}` : "unknown"}${info?.mode === "server" ? ", server" : ""}`,
    `Language: ${lang}`,
  ].join("\n") + "\n";
}
