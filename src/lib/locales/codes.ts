/**
 * The studio's languages (ProAnima Brand `standard.languages`, `src/brand/pa-lang.js`)
 * and what Signal Lab adds to each: where its documentation lives. Pure and free of
 * dictionaries, so the documentation's own script can read it.
 */
import { LANGUAGES, NAMES, matchLanguage } from "../../brand/pa-lang.js";

export { LANGUAGES, NAMES, matchLanguage };

/**
 * The folder of a language's documentation, which is also its address on the site
 * (`/SignalLab/pt/`). Portuguese and Chinese keep the folders they were published
 * under before the codes became `pt-BR` and `zh-Hans`, so links people saved still
 * work; English is the site's root.
 */
const DOCS_FOLDERS: Record<string, string> = { en: "", "pt-BR": "pt", "zh-Hans": "zh" };

export function docsFolderOf(code: string): string {
  return DOCS_FOLDERS[code] ?? code;
}

/** The language of a documentation folder (`pt` → `pt-BR`), English for the root or an unknown one. */
export function codeOfDocsFolder(folder: string): string {
  return LANGUAGES.find((code) => code !== "en" && docsFolderOf(code) === folder) ?? "en";
}
