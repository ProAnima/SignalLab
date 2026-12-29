import { useEffect, useId, useRef, useState, type ReactNode } from "react";
import { useStore } from "../lib/store";
import { LANGS, useI18n, type LanguageChoice } from "../lib/i18n";
import { useUpdates } from "../lib/updates";
import { copyText, isDesktop, openDocs, openExternal } from "../lib/platform";
import { START_PAGE } from "../lib/docs";
import { fmtBytes } from "../lib/format";
import { resetSettings, sectionsFor, type SectionId } from "../lib/settings";
import { aboutDetails, legalPage, productSite, releaseNotes, COPYRIGHT, NOTICES, PRIVACY_PAGE, REPOSITORY, SHORTCUTS_PAGE, SUPPORT } from "../lib/about";
import { BrandMark } from "./Brand";
import { Icon } from "./Icon";
import { InstallNumber } from "./InstallNumber";
import type { IconName } from "../brand/pa-icons.js";

export type { SectionId };

const ICONS: Record<SectionId, IconName> = {
  general: "settings-2",
  appearance: "palette",
  product: "layers",
  hotkeys: "type",
  account: "user",
  updates: "refresh-cw",
  privacy: "shield-check",
  advanced: "sliders-horizontal",
  about: "info",
};

/** The shortcuts that work anywhere, as the reference page lists them first. */
const SHORTCUTS: { keys: string[]; text: "sig.paletteTitle" | "app.docs" | "settings.title" }[] = [
  { keys: ["Ctrl", "K"], text: "sig.paletteTitle" },
  { keys: ["F1"], text: "app.docs" },
  { keys: ["Ctrl", ","], text: "settings.title" },
];

/**
 * The settings window (ProAnima Brand `set-order`): the studio's sections in
 * its order, each shown only when Signal Lab has something in it — General
 * (the language, sound signals, the introduction tour), Keyboard shortcuts, Updates (the
 * desktop app's; a server says how it is updated), Privacy (the desktop app's
 * statistics), Advanced (*Reset settings*) and About. A page is groups of rows,
 * an on/off setting a switch (the brand's Settings). Every change applies at
 * once; there is no Save. Ctrl+, opens it, the header's gear too, and the ?
 * opens it at About. While an update installs, it cannot be closed.
 */
export function SettingsDialog({ section: first, onClose, onFeedback, onTour, soundSignals, onSoundSignals }: {
  section: SectionId;
  soundSignals: boolean;
  onSoundSignals: (on: boolean) => void;
  onClose: () => void;
  onFeedback: () => void;
  onTour: () => void;
}) {
  const { t, lang, choice, setLang } = useI18n();
  const { info, jobs } = useStore();
  const updates = useUpdates();
  const id = useId();
  const dialog = useRef<HTMLDialogElement>(null);
  const statistics = useRef<HTMLInputElement>(null);
  const sections = sectionsFor(isDesktop);
  const [section, setSection] = useState<SectionId>(sections.includes(first) ? first : "general");
  const [copied, setCopied] = useState(false);
  const [notes, setNotes] = useState(false);
  const [reset, setReset] = useState(false);

  useEffect(() => {
    const element = dialog.current!;
    element.showModal();
    return () => element.close();
  }, []);

  // Opened again on another section (the ? while it is open on General): turn to it.
  useEffect(() => { if (sectionsFor(isDesktop).includes(first)) setSection(first); }, [first]);

  const { state, found } = updates;
  const working = state.phase === "downloading" || state.phase === "installing";
  const version = info?.version ?? __APP_VERSION__;

  const general = <>
    <div className="settings-group">
      <div className="settings-row">
        <label htmlFor={`${id}language`}>{t("settings.language.label")}</label>
        <select id={`${id}language`} value={choice} onChange={(event) => setLang(event.target.value as LanguageChoice)}>
          <option value="system">{t("settings.language.system")}</option>
          {LANGS.map((item) => <option key={item.code} value={item.code} lang={item.code}>{item.label}</option>)}
        </select>
      </div>
      <label className="settings-row" data-tip={t("prefs.soundSignalsHint")}>
        <span>{t("settings.sound.signals.label")}</span>
        <input type="checkbox" role="switch" className="switch" checked={soundSignals} onChange={(event) => onSoundSignals(event.target.checked)} />
      </label>
    </div>
    <div className="btn-row">
      <button type="button" className="ghost sm" onClick={onTour} disabled={working}>{t("tour.start")}</button>
    </div>
  </>;

  const hotkeys = <>
    <div className="settings-group">
      {SHORTCUTS.map((shortcut) => <div className="settings-row" key={shortcut.text}>
        <span>{t(shortcut.text)}</span>
        <span className="keys" dir="ltr">{shortcut.keys.map((key, at) => <span key={key}>{at > 0 && "+"}<kbd>{key}</kbd></span>)}</span>
      </div>)}
    </div>
    <button type="button" className="link-btn" onClick={() => void openDocs(SHORTCUTS_PAGE, lang)}>{t("prefs.allShortcuts")}</button>
  </>;

  const updatesSection = !updates.supported
    ? <p className="about-note" data-tip={t("update.serverHint")}>{t("update.server")}</p>
    : <>
      <div className="settings-group">
        <div className="settings-row">
          <span>{t("about.version", { version })}</span>
          {!working && <button type="button" className="ghost sm" disabled={state.phase === "checking"} onClick={() => void updates.check()}>{t("settings.updates.check")}</button>}
        </div>
        <p className="settings-state about-update-state" role="status">
          {state.phase === "checking" && t("update.checking")}
          {state.phase === "current" && t("settings.updates.current")}
          {state.phase === "downloading" && (state.total
            ? t("update.downloading", { percent: Math.floor((state.received / state.total) * 100) })
            : t("update.downloadingBytes", { size: fmtBytes(state.received) }))}
          {state.phase === "installing" && t("update.installing")}
          {(state.phase === "available" || (state.phase === "failed" && state.during === "install")) && found && t("update.available", { version: found.version })}
        </p>
        {(state.phase === "downloading" || state.phase === "failed" || (found && !working)) && <div className="settings-update">
          {state.phase === "downloading" && <progress className="about-progress" max={state.total ?? undefined} value={state.total ? state.received : undefined}
            aria-label={t("settings.section.updates")} />}
          {state.phase === "failed" && <div className="error-message" role="alert">
            <p><span>{t(state.during === "check" ? "update.checkFailed" : "update.installFailed")}</span></p>
            <details className="error-detail"><summary>{t("err.details")}</summary><code>{state.detail}</code></details>
          </div>}
          {found && !working && found.notes && <div className="about-notes">
            <button type="button" className="ghost sm" aria-expanded={notes} onClick={() => setNotes(!notes)}>{t("update.whats_new")}</button>
            {notes && <pre className="feedback-preview" tabIndex={0} aria-label={t("update.whats_new")}>{found.notes}</pre>}
          </div>}
          {found && !working && <div className="btn-row">
            <button type="button" className="primary" onClick={() => void updates.install()}>
              {jobs.length > 0 ? t("update.installStop", { n: jobs.length }) : t("update.install")}
            </button>
          </div>}
        </div>}
      </div>
      <div className="settings-group">
        <div className="settings-row">
          <span id={`${id}channel`}>{t("settings.updates.channel.label")}</span>
          <div className="segmented" role="group" aria-labelledby={`${id}channel`}>
            {(["stable", "beta"] as const).map((channel) => <button key={channel} type="button" aria-pressed={updates.channel === channel}
              disabled={working} onClick={() => { if (updates.channel !== channel) updates.setChannel(channel); }}>{t(`settings.updates.${channel}`)}</button>)}
          </div>
        </div>
        <label className="settings-row" data-tip={t("update.autoHint")}>
          <span>{t("settings.updates.auto.label")}</span>
          <input type="checkbox" role="switch" className="switch" checked={updates.auto} onChange={(event) => updates.setAuto(event.target.checked)} disabled={working} />
        </label>
      </div>
    </>;

  const privacy = <div className="settings-group">
    <label className="settings-row" data-tip={`${t("settings.statistics.hint")} ${t("consent.updates")}`}>
      <span>{t("settings.statistics.enabled.label")}</span>
      <input ref={statistics} type="checkbox" role="switch" className="switch" checked={updates.stats.enabled} onChange={(event) => updates.setStats(event.target.checked)} />
    </label>
    <InstallNumber {...updates.numbers} onClose={() => {
      updates.closePrevious();
      // The button goes with its message: the focus stays in the group, on what is always there.
      statistics.current?.focus();
    }} />
  </div>;

  const advanced = <div className="settings-group">
    <div className="settings-row">
      <span data-tip={t("prefs.resetHint")}>{t("settings.data.reset")}</span>
      <button type="button" className="ghost sm" disabled={working} onClick={() => {
        try { resetSettings(localStorage); } catch { /* storage unavailable: the state below still resets */ }
        setLang("system");
        updates.setAuto(true);
        if (updates.channel !== "stable") updates.setChannel("stable");
        onSoundSignals(true);
        setReset(true);
      }}>{reset ? t("prefs.resetDone") : t("settings.data.reset")}</button>
    </div>
  </div>;

  const links: { label: string; icon: IconName; act: () => void }[] = [
    { label: t("about.site"), icon: "globe", act: () => void openExternal(productSite(lang)) },
    { label: t("update.whats_new"), icon: "scroll-text", act: () => void openExternal(releaseNotes(version)) },
    { label: t("feedback.title"), icon: "mail", act: onFeedback },
    { label: t("about.licences"), icon: "file-text", act: () => void openExternal(NOTICES) },
    { label: t("about.legal"), icon: "scale", act: () => void openExternal(legalPage(lang)) },
    { label: t("about.privacy"), icon: "shield-check", act: () => void openDocs(PRIVACY_PAGE, lang) },
    { label: t("about.source"), icon: "braces", act: () => void openExternal(REPOSITORY) },
    { label: t("app.docs"), icon: "book-open", act: () => void openDocs(START_PAGE, lang) },
  ];

  const about = <div className="settings-about">
    <header className="about-head">
      <BrandMark size={56} />
      <div>
        <h3 className="about-name">{t("app.name")}</h3>
        <p className="about-by">{t("app.by")}</p>
        <p className="about-version"><code>{t("about.version", { version })} · <bdi dir="ltr">{__APP_BUILD__}</bdi></code>
          {updates.supported && updates.channel !== "stable" && <span className="about-channel">{t(`settings.updates.${updates.channel}`)}</span>}</p>
      </div>
    </header>
    <p className="about-tagline">{t("about.tagline")}</p>
    <p className="about-copyright"><bdi dir="ltr">{COPYRIGHT}</bdi> · {t("about.license")} <bdi dir="ltr">MIT</bdi></p>
    {SUPPORT.published && <p className="about-support">
      <button type="button" className="link-btn" onClick={() => void openExternal(SUPPORT.url)} disabled={working}><Icon name="heart" />{t("support.link")}</button>
      <span className="about-support-note">{t("support.note")}</span>
    </p>}
    <ul className="about-links">
      {links.map((link) => <li key={link.label}>
        <button type="button" className="link-btn" onClick={link.act} disabled={working}><Icon name={link.icon} />{link.label}</button>
      </li>)}
    </ul>
    <div className="btn-row">
      <button type="button" className="ghost sm" onClick={() => void copyText(aboutDetails({ version, build: __APP_BUILD__, info, lang })).then(setCopied)}>
        <Icon name={copied ? "check" : "copy"} />{copied ? t("about.copied") : t("about.copy")}
      </button>
    </div>
  </div>;

  const content: Record<SectionId, ReactNode> = {
    general, hotkeys, updates: updatesSection, privacy, advanced, about,
    appearance: null, product: null, account: null,
  };

  return <dialog ref={dialog} className="save-signal-dialog settings-dialog" aria-labelledby={`${id}title`}
    onCancel={(event) => { event.preventDefault(); if (!working) onClose(); }}>
    <div className="settings-frame">
      <nav className="settings-nav" aria-labelledby={`${id}title`}>
        <h2 id={`${id}title`}>{t("settings.title")}</h2>
        {sections.map((item) => <button key={item} type="button" className="settings-nav-item" aria-current={item === section ? "page" : undefined}
          data-section={item} onClick={() => setSection(item)}>
          <Icon name={ICONS[item]} />{t(`settings.section.${item}`)}
        </button>)}
      </nav>
      <section className="settings-page" data-section={section} aria-labelledby={`${id}page`}>
        <div className="settings-page-head">
          <h3 id={`${id}page`}>{t(`settings.section.${section}`)}</h3>
          <button type="button" className="ghost sm icon-only" aria-label={t("action.close")} data-tip={t("action.close")} onClick={onClose} disabled={working}>
            <Icon name="x" />
          </button>
        </div>
        {content[section]}
      </section>
    </div>
  </dialog>;
}
