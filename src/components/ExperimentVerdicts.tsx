import type { ExperimentStep, Verdict } from "../lib/api";
import { useT, type TKey, type Translate } from "../lib/i18n";
import { Icon } from "./Icon";

const MARK = { passed: "check", failed: "x", skipped: "minus" } as const;
const STATE = { passed: "exp.verdictPassed", failed: "exp.verdictFailed", skipped: "exp.verdictSkipped" } as const;
/** The class an `.experiment-verdicts` row takes: a load's thresholds say held and broken. */
const ROW = { passed: "held", failed: "broken", skipped: "skipped" } as const;

/** One verdict in words: `exp.verdict.<rule>.<reason>` filled with what it read. */
export const verdictText = (verdict: Verdict, t: Translate) =>
  t(`exp.verdict.${verdict.rule}.${verdict.reason}` as TKey, verdict.params ?? {});

/**
 * What the last run's schema or security check judged on this node, rule by
 * rule. A schema that broke in more places than the step kept says how many
 * more there were.
 */
export function VerdictResult({ step }: { step: ExperimentStep }) {
  const t = useT();
  const verdicts = step.verdicts ?? [];
  const total = step.error?.code === "check.schema_failed" ? Number(step.error.params?.n ?? 0) : 0;
  const hidden = Math.max(0, total - verdicts.length);
  return <div className="experiment-load-result experiment-verdict-result">
    <p className="section-label">{t("exp.verdicts")}</p>
    <ul className="experiment-verdicts">{verdicts.map((verdict, index) =>
      <li key={index} className={ROW[verdict.state]}>
        <Icon name={MARK[verdict.state]} label={t(STATE[verdict.state])} />
        <span>{verdict.rule === "schema" ? verdictText(verdict, t) : <><b>{t(`exp.rule.${verdict.rule}`)}</b> {verdictText(verdict, t)}</>}</span>
      </li>)}</ul>
    {hidden > 0 && <p className="experiment-verdicts-more">{t("exp.verdictsMore", { n: hidden })}</p>}
  </div>;
}
