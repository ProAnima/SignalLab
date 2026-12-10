/**
 * What Signal Lab tells the system (ProAnima Brand, area `system`): how a run
 * that went on without a look ended, said the way the brand says it.
 *
 * - A run in progress shows on the taskbar button as a moving bar (`sys-overlay`:
 *   the progress of a long task), in the desktop app.
 * - A run that ends while the window is not in front: its mark on the taskbar
 *   button (`error` for a failure, `live` for a pass, which goes after 3 s —
 *   `sys-state-when`), cleared when the window is back in front; and its sound,
 *   `success` or `error` (`sys-snd-classes`: a signal, the outcome of what ran
 *   unattended), from the brand's own voice (`src/brand/pa-sound.js`), while the
 *   setting `sound.signals` is on. Each repeats what the timeline and the
 *   console already show (`sys-snd-visible`); a run watched in the window makes
 *   no sound.
 *
 * Signal Lab has no tray icon and sends no system notifications: see
 * docs/develop/system.md.
 */
import { useEffect } from "react";
import { Image } from "@tauri-apps/api/image";
import { getCurrentWindow, ProgressBarStatus } from "@tauri-apps/api/window";
import { configure, play, unlock } from "../brand/pa-sound.js";
import { EV, on, type ExperimentEnded } from "./api";
import { isDesktop } from "./platform";
import { useStore } from "./store";
import liveIcon from "../brand/status/live.svg";
import errorIcon from "../brand/status/error.svg";

import { SOUND_SIGNALS_KEY } from "./settings";

export { SOUND_SIGNALS_KEY };

/** How long a passed run's mark stays on the taskbar button. */
const LIVE_MS = 3000;

/** The stored setting, on unless it says false. */
export function readSoundSignals(): boolean {
  try {
    return localStorage.getItem(SOUND_SIGNALS_KEY) !== "false";
  } catch {
    return true;
  }
}

/** The window is not what the person is looking at: minimised, behind another, or the page hidden. */
const unattended = () => document.hidden || !document.hasFocus();

/** The overlay's size on the taskbar button (Windows draws it at 16 px; 32 for high DPI). */
const SIZE = 32;

/**
 * A mark as the shell takes it: the brand's drawing rendered here, as raw RGBA
 * (no image decoder in the shell, so no new dependency there).
 */
async function imageOf(url: string): Promise<Image> {
  const picture = new window.Image(SIZE, SIZE);
  picture.src = url;
  await picture.decode();
  const canvas = document.createElement("canvas");
  canvas.width = canvas.height = SIZE;
  const g = canvas.getContext("2d")!;
  g.drawImage(picture, 0, 0, SIZE, SIZE);
  return Image.new(new Uint8Array(g.getImageData(0, 0, SIZE, SIZE).data.buffer), SIZE, SIZE);
}

async function mark(state: "live" | "error" | null): Promise<void> {
  if (!isDesktop) return;
  try {
    await getCurrentWindow().setOverlayIcon(state ? await imageOf(state === "error" ? errorIcon : liveIcon) : undefined);
  } catch {
    // Not Windows, or an older shell: the window shows the outcome anyway.
  }
}

async function progress(running: boolean): Promise<void> {
  if (!isDesktop) return;
  try {
    await getCurrentWindow().setProgressBar({ status: running ? ProgressBarStatus.Indeterminate : ProgressBarStatus.None });
  } catch {
    // As above.
  }
}

/** Mounted once in the shell: follows runs and the setting. */
export function SystemSignals({ soundSignals }: { soundSignals: boolean }) {
  const { jobs } = useStore();
  const running = jobs.some((job) => job.kind === "experiment");

  useEffect(() => { configure({ signals: soundSignals, effects: false }); }, [soundSignals]);

  // Browsers start audio only after a gesture: the first click or key of the session.
  useEffect(() => {
    const first = () => { unlock(); window.removeEventListener("pointerdown", first); window.removeEventListener("keydown", first); };
    window.addEventListener("pointerdown", first);
    window.addEventListener("keydown", first);
    return () => { window.removeEventListener("pointerdown", first); window.removeEventListener("keydown", first); };
  }, []);

  useEffect(() => { void progress(running); }, [running]);

  useEffect(() => {
    let clear: number | undefined;
    const ended = on<ExperimentEnded>(EV.experimentEnded, (event) => {
      if (!unattended()) return;
      const failed = !!event.payload.error;
      play(failed ? "error" : "success");
      window.clearTimeout(clear);
      void mark(failed ? "error" : "live");
      if (!failed) clear = window.setTimeout(() => void mark(null), LIVE_MS);
    });
    // Back in front: the person sees the outcome in the window; the mark has done its work.
    const back = () => { if (!unattended()) { window.clearTimeout(clear); void mark(null); } };
    window.addEventListener("focus", back);
    document.addEventListener("visibilitychange", back);
    return () => {
      window.clearTimeout(clear);
      ended.then((off) => off());
      window.removeEventListener("focus", back);
      document.removeEventListener("visibilitychange", back);
    };
  }, []);

  return null;
}
