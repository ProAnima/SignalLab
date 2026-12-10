// Types for pa-lang.js, the brand's language picker (the brand ships the script without them).
export declare const LANGUAGES: readonly string[];
export declare const NAMES: Readonly<Record<string, string>>;
export declare const RTL: readonly string[];
export declare const DEFAULT_LANGUAGE: string;
export declare function matchLanguage(tag: string | null | undefined): string | null;
export declare function languageForCountry(country: string | null | undefined): string | null;
export declare function pickLanguage(options?: { saved?: string | null; system?: string | readonly string[] }): string;
export declare function pickWebLanguage(options?: { saved?: string | null; country?: string | null; browser?: string | readonly string[] }): string;
export declare function dir(code: string): "ltr" | "rtl";
