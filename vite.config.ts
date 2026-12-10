import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
// The one place the version is written; Tauri reads it too (tauri.conf.json).
import packageJson from "./package.json";
import { execFileSync } from "node:child_process";

/**
 * The build's number beside the version in About (ProAnima Brand `about-version`):
 * the commit it was built from — CI's, else this checkout's — or `dev` where
 * there is no git (a source archive).
 */
function buildNumber(): string {
  // @ts-expect-error process is a nodejs global
  const ci: string | undefined = process.env.GITHUB_SHA;
  if (ci) return ci.slice(0, 7);
  try {
    return execFileSync("git", ["rev-parse", "--short=7", "HEAD"], { encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] }).trim() || "dev";
  } catch {
    return "dev";
  }
}

// @ts-expect-error process is a nodejs global
const host = process.env.TAURI_DEV_HOST;

// https://vite.dev/config/
export default defineConfig(async () => ({
  plugins: [react()],
  define: { __APP_VERSION__: JSON.stringify(packageJson.version), __APP_BUILD__: JSON.stringify(buildNumber()) },

  // Vite options tailored for Tauri development and only applied in `tauri dev` or `tauri build`
  //
  // 1. prevent Vite from obscuring rust errors
  clearScreen: false,
  // 2. tauri expects a fixed port, fail if that port is not available
  server: {
    port: 1420,
    strictPort: true,
    // Bind the IPv4 loopback explicitly. Node 17+ resolves `localhost` to
    // ::1 first, while the Tauri shell dials 127.0.0.1 — leaving this unset
    // makes `tauri dev` hang on "Waiting for your frontend dev server".
    host: host || "127.0.0.1",
    hmr: host
      ? {
          protocol: "ws",
          host,
          port: 1421,
        }
      : undefined,
    watch: {
      // 3. tell Vite to ignore watching `src-tauri`
      ignored: ["**/src-tauri/**"],
    },
  },
}));
