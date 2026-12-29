import { useId, useState } from "react";
import { CONTACT } from "../lib/about";
import { useT } from "../lib/i18n";
import { copyText } from "../lib/platform";
import type { InstallNumbers } from "../lib/updates";
import { Icon } from "./Icon";

/**
 * The install number in Privacy, right under the statistics' switch (ProAnima
 * Brand InstallNumber): the studio finds this install's data only by it, so a
 * person can read and copy it, with the statistics off too, as update checks
 * carry it (`stat-number`). When turning them off has dropped the number, the
 * old one stands in its place until the person closes the message
 * (`stat-number-old`): never the two side by side. No number, no row.
 */
export function InstallNumber({ current, previous, onClose }: InstallNumbers & { onClose: () => void }) {
  const t = useT();
  const label = useId();
  return <div className="install" role="status" aria-atomic="false">
    {previous ? <div className="install-previous">
      <div className="install-head">
        <span id={label}>{t("settings.install_id.old")}</span>
        <CopyNumber key={previous} number={previous} label={label} />
        <button type="button" className="ghost sm icon-only" aria-label={t("action.close")} aria-describedby={label} data-tip={t("action.close")} onClick={onClose}>
          <Icon name="x" />
        </button>
      </div>
      <bdi className="install-number" dir="ltr">{previous}</bdi>
      <p>{t("settings.install_id.old_hint", { email: CONTACT })}</p>
    </div> : current && <div className="settings-row">
      <div className="install-name" data-tip={t("settings.install_id.hint")}>
        <span id={label}>{t("settings.install_id.label")}</span>
        <bdi className="install-number" dir="ltr">{current}</bdi>
      </div>
      <CopyNumber key={current} number={current} label={label} tip={t("settings.install_id.hint")} />
    </div>}
  </div>;
}

/** Copy the number, saying on the button that it is copied until the focus moves on. */
function CopyNumber({ number, label, tip }: { number: string; label: string; tip?: string }) {
  const t = useT();
  const [copied, setCopied] = useState(false);
  return <button type="button" className="ghost sm" aria-describedby={label} data-tip={tip}
    onClick={() => void copyText(number).then(setCopied)} onBlur={() => setCopied(false)}>
    <Icon name={copied ? "check" : "copy"} />{t(copied ? "settings.install_id.copied" : "action.copy")}
  </button>;
}
