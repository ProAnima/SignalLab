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
 * The languages the studio's site has pages in, by their folder there. The brand
 * asks for the interface's language; one the site lacks gets its English page.
 */
const SITE_LANGUAGES: Record<string, string> = { ru: "ru", en: "en", es: "es", "zh-Hans": "zh" };

/** Signal Lab's page on the studio's site, in the interface's language where the site has it. */
export function productSite(lang: string): string {
  return `https://proanima.net/${SITE_LANGUAGES[lang] ?? "en"}/products/signal-lab/`;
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
