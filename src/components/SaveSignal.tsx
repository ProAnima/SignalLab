import { useEffect, useId, useRef, useState, type KeyboardEvent } from "react";
import type { Signal, SignalBody } from "../lib/api";
import { useStore } from "../lib/store";
import { useT } from "../lib/i18n";
import { usePersistentState } from "../lib/hooks";
import { allFolders, canonicalBody, normalizeFolder, signalPlace } from "../lib/library";
import { makeId } from "../lib/signals";
import { describeError } from "../lib/errors";
import { Icon } from "./Icon";
import { UnsavedQuestion } from "./UnsavedQuestion";

/**
 * Ctrl+S inside a sender saves it, as the Save button there would: an update
 * when it is bound and changed, the dialog when it is not yet in the library.
 */
export function saveShortcut(event: KeyboardEvent<HTMLElement>) {
  if (!(event.ctrlKey || event.metaKey) || event.code !== "KeyS" || event.shiftKey || event.altKey) return;
  event.preventDefault();
  event.currentTarget.querySelector<HTMLButtonElement>("[data-save-signal]:not(:disabled)")?.click();
}

/**
 * What a sender (HTTP, OSC, MQTT) needs to keep its message in the signal
 * library. Once saved — or opened from the library — the sender is bound to
 * that signal: Save updates it, Save as… makes another, and the chip says
 * where it lives and opens it there. `signalId` is the sender's to keep, so
 * the binding survives a restart. While the library file cannot be read,
 * nothing here writes it: the buttons are off and say why.
 */
export function SaveSignal({ body, signalId, onSignalId, suggestName, onShow }: {
  /** What the sender would send right now. */
  body: SignalBody;
  signalId: string | null;
  onSignalId: (id: string | null) => void;
  /** A name for a new signal, from what is being sent ("GET /api/login"). */
  suggestName: string;
  /** Open a signal in the library. */
  onShow?: (id: string) => void;
}) {
  const t = useT();
  const { library, setLibrary, pushLog, libraryError } = useStore();
  const [asking, setAsking] = useState(false);
  const bound = signalId ? library.find((signal) => signal.id === signalId) ?? null : null;
  const changed = !!bound && canonicalBody(bound.body) !== canonicalBody(body);
  // The file is being fixed: what is wrong with it, instead of what the button would do.
  const blocked = libraryError !== null ? describeError(libraryError, t).text : null;

  const update = () => {
    if (!bound) { setAsking(true); return; }
    if (!changed) return;
    setLibrary(library.map((signal) => signal.id === bound.id ? { ...signal, body: structuredClone(body) } : signal));
    pushLog("ok", "signals", "log.signalUpdated", { name: signalPlace(bound) });
  };

  return <span className="save-signal">
    {bound
      ? <button className="ghost" disabled={!changed || !!blocked} data-tip={blocked ?? (changed ? `${t("sig.saveHint", { name: signalPlace(bound) })} · Ctrl+S` : t("sig.savedHint"))} onClick={update} data-save-signal>
        {changed ? t("sig.save") : <><Icon name="check" />{t("sig.savedState")}</>}</button>
      : <button className="ghost" disabled={!!blocked} data-tip={blocked ?? `${t("sig.saveNewHint")} · Ctrl+S`} onClick={() => setAsking(true)} data-save-signal>{t("sig.saveNew")}</button>}
    {bound && <button className="ghost sm" disabled={!!blocked} data-tip={blocked ?? t("sig.saveAsHint")} onClick={() => setAsking(true)}>{t("sig.saveAs")}</button>}
    {bound && <button className="link-btn save-signal-chip" data-tip={t("sig.showInLibrary")} aria-label={`${t("sig.showInLibrary")}: ${signalPlace(bound)}`}
      onClick={() => onShow?.(bound.id)}><Icon name="bookmark" /><span className="icon-text">{signalPlace(bound)}{changed && <em> · {t("sig.changed")}</em>}</span></button>}
    {asking && <SaveDialog body={body} suggestName={bound?.name ?? suggestName} folder={bound?.group}
      onClose={() => setAsking(false)} onSaved={(signal) => { setAsking(false); onSignalId(signal.id); }} />}
  </span>;
}

/** Name and folder for a new signal; the folder can be a new one ("API/Auth"). */
function SaveDialog({ body, suggestName, folder, onClose, onSaved }: {
  body: SignalBody;
  suggestName: string;
  folder?: string;
  onClose: () => void;
  onSaved: (signal: Signal) => void;
}) {
  const t = useT();
  const { library, folders, setLibrary, pushLog, libraryError } = useStore();
  // Where the last one went is where the next one usually goes.
  const [lastFolder, setLastFolder] = usePersistentState("signal-lab.save.folder", "");
  const [name, setName] = useState(suggestName);
  const [place, setPlace] = useState(folder ?? lastFolder);
  const [first] = useState({ name: suggestName, place: folder ?? lastFolder });
  const [asking, setAsking] = useState(false);
  const dialog = useRef<HTMLDialogElement>(null);
  const nameField = useRef<HTMLInputElement>(null);
  const id = useId();

  useEffect(() => {
    const element = dialog.current!;
    element.showModal();
    nameField.current?.select();
    return () => element.close();
  }, []);

  const save = () => {
    if (libraryError !== null) return;
    const clean = name.trim();
    if (!clean) { nameField.current?.focus(); return; }
    const group = normalizeFolder(place);
    const signal: Signal = { id: makeId(clean, library), name: clean, group, note: "", body: structuredClone(body) };
    setLibrary([...library, signal]);
    setLastFolder(group);
    pushLog("ok", "signals", "log.signalSaved", { name: signalPlace(signal) });
    onSaved(signal);
  };

  return <dialog ref={dialog} className="save-signal-dialog" aria-labelledby={`${id}title`}
    onCancel={(event) => {
      event.preventDefault();
      if (name !== first.name || place !== first.place) setAsking(true); else onClose();
    }}>
    <form method="dialog" onSubmit={(event) => { event.preventDefault(); save(); }}>
      <h2 id={`${id}title`}>{t("sig.saveTitle")}</h2>
      <div className="field">
        <label htmlFor={`${id}name`}>{t("sig.name")}</label>
        <input id={`${id}name`} ref={nameField} value={name} required onChange={(event) => setName(event.target.value)} />
      </div>
      <div className="field">
        <label htmlFor={`${id}folder`} data-tip={t("sig.folderHint")}>{t("sig.group")}</label>
        <input id={`${id}folder`} list={`${id}folders`} value={place} placeholder={t("sig.topLevel")} onChange={(event) => setPlace(event.target.value)} />
        <datalist id={`${id}folders`}>{allFolders(library, folders).map((path) => <option key={path} value={path} />)}</datalist>
      </div>
      <footer className="btn-row">
        <button type="button" className="ghost" onClick={onClose}>{t("common.cancel")}</button>
        <button type="submit" className="primary" disabled={libraryError !== null}
          data-tip={libraryError !== null ? describeError(libraryError, t).text : undefined}>{t("sig.saveConfirm")}</button>
      </footer>
    </form>
    {asking && <UnsavedQuestion onKeep={() => { setAsking(false); nameField.current?.focus(); }} onDiscard={onClose} />}
  </dialog>;
}
