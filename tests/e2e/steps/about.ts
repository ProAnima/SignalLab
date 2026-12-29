/**
 * The settings window, About in it, and the feedback form: who makes the app, a screenshot pasted with
 * Ctrl+V and shown, the logs attached and shown — with the data folder left
 * out — and the form sent to the tour's stand-in for the studio's hub, which
 * the runner then reads. Against a server the tour did not start (the image),
 * nothing is sent: that server would send to the real hub.
 */
import { ASKED_KEY, ENABLED_KEY, INSTALL_KEY } from "../../../src/lib/consent";
import { sectionsFor, type SectionId } from "../../../src/lib/settings";
import { CONTACT, SUPPORT } from "../../../src/lib/about";
import { T, button, checkbox, click, closeOverlays, control, hasButton, key, setChecked, sleep, textOf, type, unnamed, untipped, until, type Expect, type Key, type StepArgs } from "../dsl";

/** A small PNG made here, as a screenshot tool would put it on the clipboard. */
async function screenshotFile(): Promise<File> {
  const canvas = document.createElement("canvas");
  canvas.width = 240;
  canvas.height = 140;
  const g = canvas.getContext("2d")!;
  g.fillStyle = "#3ee6b0";
  g.fillRect(0, 0, 240, 140);
  const blob = await new Promise<Blob>((resolve, reject) => canvas.toBlob((made) => made ? resolve(made) : reject(new Error("no PNG from the canvas")), "image/png"));
  return new File([blob], "image.png", { type: "image/png" });
}

/** The settings window open on `section`: its page shown, under its heading. */
async function turnTo(settings: HTMLElement, section: SectionId) {
  const item = settings.querySelector<HTMLButtonElement>(`.settings-nav [data-section="${section}"]`);
  if (!item) throw new Error(`no ${section} in the settings`);
  if (item.getAttribute("aria-current") !== "page") await click(item, `the settings' ${section}`);
  return until(`the ${section} page`, () => settings.querySelector<HTMLElement>(`.settings-page[data-section="${section}"]`));
}

/**
 * Privacy: the statistics' switch, off after the tour's no; on and off again it
 * acts at once, and off makes a new install id. Under it the install number, or
 * after turning off the previous one until its message is closed. A server's page
 * sends no statistics and has no Privacy.
 */
async function privacy(expect: Expect, settings: HTMLElement, args: StepArgs) {
  if (args.mode !== "desktop") {
    expect("a server's settings have no Privacy: it sends no statistics", !settings.querySelector('.settings-nav [data-section="privacy"]'));
    return;
  }
  const page = await turnTo(settings, "privacy");
  const box = checkbox(page, T("settings.statistics.enabled.label"));
  expect("the switch is off after the tour's no", !box.checked && localStorage.getItem(ENABLED_KEY) === "false");
  const id = localStorage.getItem(INSTALL_KEY);
  const number = () => textOf(page.querySelector(".install"));
  expect("the install number under the switch, to copy, with the statistics off too",
    !!id && number().includes(T("settings.install_id.label")) && number().includes(id) && !!button(page, T("action.copy")), number());
  await setChecked(box, true);
  expect("on: kept at once, the first answer's date kept", localStorage.getItem(ENABLED_KEY) === "true" && localStorage.getItem(ASKED_KEY) !== null);
  await setChecked(box, false);
  await sleep(50);
  const after = localStorage.getItem(INSTALL_KEY);
  expect("off again: kept at once, with a new install id", localStorage.getItem(ENABLED_KEY) === "false" && !!after && after !== id, `${id} → ${after}`);
  const message = await until("the previous number's message", () => page.querySelector<HTMLElement>(".install-previous"));
  expect("the previous number in its place, with the studio's address", number().includes(T("settings.install_id.old")) && number().includes(id!) && number().includes(CONTACT) && !number().includes(after!), number());
  await click(button(message, T("action.close")));
  await until("closed: the new number is back", () => number().includes(after!) && !number().includes(id!));
}

/**
 * The settings window (ProAnima Brand set-order): Ctrl+, and the header's gear
 * open it on General, the ? on About; its sections in the studio's order, each
 * with named controls; the language there is the setting the header's menu
 * shows; About as the brand writes it, with no person's name or address.
 */
async function settingsWindow(expect: Expect, args: StepArgs) {
  const header = document.querySelector<HTMLElement>(".header")!;
  key(document.body, { key: ",", code: "Comma", ctrlKey: true });
  let settings = await until("Ctrl+, opens the settings", () => document.querySelector<HTMLDialogElement>("dialog.settings-dialog[open]"));
  expect("…on General", settings.querySelector(".settings-page")?.getAttribute("data-section") === "general");
  settings.dispatchEvent(new MouseEvent("click", { bubbles: true, cancelable: true }));
  await sleep(150);
  expect("a click beside the settings leaves them open (dlg-outside)", settings.open && !!document.querySelector("dialog.settings-dialog[open]"));
  const order = [...settings.querySelectorAll<HTMLButtonElement>(".settings-nav [data-section]")];
  expect("the sections in the studio's order, the empty ones left out", order.map((item) => item.dataset.section).join() === sectionsFor(args.mode === "desktop").join(), order.map((item) => item.dataset.section).join());
  expect("…each named as the brand names it", order.every((item) => textOf(item) === T(`settings.section.${item.dataset.section}` as Key)));
  const misses: string[] = [];
  for (const item of order) {
    const page = await turnTo(settings, item.dataset.section as SectionId);
    if (textOf(page.querySelector("h3")) !== textOf(item)) misses.push(`${item.dataset.section}: heading`);
    for (const nameless of [...unnamed(page), ...untipped(page)]) misses.push(`${item.dataset.section}: ${nameless}`);
  }
  expect("every section has its heading and every control a name", misses.length === 0, misses.join(" | "));

  const general = await turnTo(settings, "general");
  const language = control(general, T("settings.language.label")) as HTMLSelectElement;
  expect("sound signals are on by default (sound.signals)", checkbox(general, T("settings.sound.signals.label")).checked && localStorage.getItem("sound.signals") !== "false");
  expect("the language is the shared setting, following the system", language.value === localStorage.getItem("language") || (language.value === "system" && localStorage.getItem("language") === null), language.value);
  closeOverlays();
  await until("Escape closes it", () => !document.querySelector("dialog.settings-dialog[open]"));

  await click(button(header, T("settings.title")));
  settings = await until("the gear opens the settings", () => document.querySelector<HTMLDialogElement>("dialog.settings-dialog[open]"));
  closeOverlays();
  await until("closed", () => !document.querySelector("dialog.settings-dialog[open]"));

  await click(button(header, T("about.open")));
  settings = await until("the ? opens About", () => document.querySelector<HTMLDialogElement>("dialog.settings-dialog[open]"));
  const about = await until("About", () => settings.querySelector<HTMLElement>('.settings-page[data-section="about"]'));
  const facts = textOf(about);
  expect("About: the name, by ProAnima, the version and the studio's copyright",
    facts.includes("Signal Lab") && facts.includes(T("app.by")) && facts.includes(T("about.version", { version: args.version })) && facts.includes("© 2026 ProAnima Studio"), facts);
  expect("…and no person's name or e-mail address", !/Ian Panaev|@proanima\.net/.test(facts), facts);
  for (const link of ["about.site", "update.whats_new", "feedback.title", "about.licences", "about.legal", "about.privacy"] as const) {
    expect(`…a link: ${T(link)}`, !!button(about, T(link)));
  }
  expect("…and Copy details", !!button(about, T("about.copy")));
  expect(SUPPORT.published ? "…and Support the project, with the brand's note" : "…and no Support the project before the brand publishes its page",
    SUPPORT.published ? !!button(about, T("support.link")) && facts.includes(T("support.note")) : !hasButton(about, T("support.link")) && !facts.includes(T("support.note")), facts);
  const updates = await turnTo(settings, "updates");
  expect(args.mode === "desktop" ? "Updates: Check for updates and the daily look" : "Updates: a server updates with its image",
    args.mode === "desktop" ? !!button(updates, T("settings.updates.check")) && !!checkbox(updates, T("settings.updates.auto.label")) : textOf(updates).includes(T("update.server")), textOf(updates));
  if (args.mode === "desktop") {
    const pressed = updates.querySelector<HTMLButtonElement>('.segmented [aria-pressed="true"]');
    expect("…and the channel, stable by default", textOf(pressed) === T("settings.updates.stable"), textOf(pressed));
  }
  await privacy(expect, settings, args);
  return settings;
}

export async function feedback(expect: Expect, args: StepArgs) {
  const settings = await settingsWindow(expect, args);
  const about = await turnTo(settings, "about");
  await click(button(about, T("feedback.title")));
  const form = await until("the feedback form", () => document.querySelector<HTMLDialogElement>("dialog.feedback-dialog[open]"));
  expect("the settings give way to the form", !document.querySelector("dialog.settings-dialog[open]"));
  const message = "E2E: the form reaches the developers";
  await type(control(form, T("feedback.message")), message);
  await type(control(form, T("feedback.email")), "tour@example.com");

  // Ctrl+V with an image on the clipboard: the paste event a webview fires.
  const clipboard = new DataTransfer();
  clipboard.items.add(await screenshotFile());
  control(form, T("feedback.message")).dispatchEvent(new ClipboardEvent("paste", { clipboardData: clipboard, bubbles: true, cancelable: true }));
  const thumbnail = await until("the pasted screenshot", () => form.querySelector<HTMLImageElement>(".feedback-shot img"));
  await until("its thumbnail drawn", () => thumbnail.complete && thumbnail.naturalWidth > 0, 4000).catch(() => null);
  expect("a pasted screenshot is shown — the page may draw it", thumbnail.naturalWidth === 240, `${thumbnail.naturalWidth} px wide`);
  expect("…named for when it was pasted", /^screenshot-\d{4}-\d\d-\d\d-\d{6}\.png$/.test(thumbnail.alt), thumbnail.alt);

  await click(button(form, T("feedback.show"), { index: 0 }));
  const shown = await until("the console log", () => form.querySelector<HTMLElement>(".feedback-preview"));
  const log = shown.textContent ?? "";
  expect("the console log is attached, in English", log.includes(T("log.ready")), log.slice(0, 300));
  expect("…without the data folder's path", !!args.dataDir && !log.includes(args.dataDir), log.slice(0, 300));
  const unnamedForm = [...unnamed(form), ...untipped(form)];
  expect("every control of the form has a name", unnamedForm.length === 0, unnamedForm.join(" | "));

  if (!args.send) {
    await click(button(form, T("common.cancel")));
    await until("the form closed", () => !document.querySelector("dialog.feedback-dialog[open]"));
    return;
  }
  await click(button(form, T("feedback.send")));
  const sent = await until("the answer", () => form.querySelector<HTMLElement>(".feedback-sent") ?? form.querySelector<HTMLElement>(".error-message"), 20_000);
  expect("the service took it and gave a reference", sent.classList.contains("feedback-sent") && textOf(sent).includes("e2e"), textOf(sent));
  await click(button(form, T("action.close")));
  await until("the form closed", () => !document.querySelector("dialog.feedback-dialog[open]"));
  return { message };
}
