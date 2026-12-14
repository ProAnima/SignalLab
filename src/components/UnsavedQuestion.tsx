import { useEffect, useId, useRef } from "react";
import { useT } from "../lib/i18n";

/**
 * "Close without saving?" (ProAnima Brand `dlg-keep`, the shared `dialog.unsaved.*`
 * strings): asked when a window with something typed in it is closed by Esc or its
 * cross. *Keep editing* is focused and is what Esc answers; nothing else closes it.
 */
export function UnsavedQuestion({ onKeep, onDiscard }: { onKeep: () => void; onDiscard: () => void }) {
  const t = useT();
  const id = useId();
  const dialog = useRef<HTMLDialogElement>(null);
  const keep = useRef<HTMLButtonElement>(null);

  useEffect(() => {
    const element = dialog.current!;
    element.showModal();
    keep.current?.focus();
    return () => element.close();
  }, []);

  return <dialog ref={dialog} className="save-signal-dialog unsaved-dialog" role="alertdialog"
    aria-labelledby={`${id}title`} aria-describedby={`${id}body`}
    onCancel={(event) => { event.preventDefault(); onKeep(); }}>
    <div className="unsaved-body">
      <h2 id={`${id}title`}>{t("dialog.unsaved.title")}</h2>
      <p id={`${id}body`}>{t("dialog.unsaved.body")}</p>
      <footer className="btn-row">
        <button type="button" className="danger" onClick={onDiscard}>{t("dialog.unsaved.discard")}</button>
        <button type="button" className="primary" ref={keep} onClick={onKeep}>{t("dialog.unsaved.keep")}</button>
      </footer>
    </div>
  </dialog>;
}
