/// <reference types="vite/client" />

/** The release version, from package.json (see vite.config.ts). */
declare const __APP_VERSION__: string;

/** The build: the commit it was made from (see vite.config.ts), `dev` without git. */
declare const __APP_BUILD__: string;
