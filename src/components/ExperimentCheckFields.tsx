import { useEffect, useMemo, useState } from "react";
import type { SecurityRule } from "../lib/api";
import { SECURITY_RULES } from "../lib/experimentCatalog";
import { useT } from "../lib/i18n";
import { useFieldIds } from "../lib/hooks";

/** Whether `text` is JSON that says `value`: the draft already shows it. */
function says(text: string, value: unknown): boolean {
  try { return JSON.stringify(JSON.parse(text)) === JSON.stringify(value); } catch { return false; }
}

/**
 * *JSON schema*'s schema, edited as JSON text. Each edit that parses to a
 * schema (an object, or true/false) is kept at once; text that does not parse
 * stays in the field, marked, and the last valid schema stays the node's. The
 * engine compiles it when the document is checked, so a schema that parses but
 * is not one is reported there, on this field.
 */
export function SchemaField({ schema, onChange }: { schema: unknown; onChange: (schema: unknown) => void }) {
  const t = useT();
  const ids = useFieldIds();
  const shown = useMemo(() => JSON.stringify(schema, null, 2), [schema]);
  const [draft, setDraft] = useState(shown);
  const [invalid, setInvalid] = useState(false);
  // Changed from outside (undo, a paste): the draft follows, unless it already says the same.
  useEffect(() => {
    setDraft((current) => says(current, schema) ? current : shown);
    setInvalid(false);
  }, [schema, shown]);
  const edit = (text: string) => {
    setDraft(text);
    try {
      const value: unknown = JSON.parse(text);
      const isSchema = typeof value === "boolean" || (typeof value === "object" && value !== null && !Array.isArray(value));
      setInvalid(!isSchema);
      if (isSchema) onChange(value);
    } catch {
      setInvalid(true);
    }
  };
  return <>
    <label data-tip={t("exp.schemaHint")}>{t("field.schema")}
      <textarea data-primary className={invalid ? "experiment-schema invalid" : "experiment-schema"} spellCheck={false} rows={10}
        value={draft} aria-invalid={invalid} aria-describedby={invalid ? ids("schema-error") : undefined} onChange={(event) => edit(event.target.value)} /></label>
    {invalid && <p className="experiment-field-error" id={ids("schema-error")} role="alert">{t("exp.schemaNotJson")}</p>}
  </>;
}

/** *Security headers*' rules: a box for each, in the order they are judged; at least one stays on. */
export function SecurityRulesField({ rules, onChange }: { rules: SecurityRule[]; onChange: (rules: SecurityRule[]) => void }) {
  const t = useT();
  const toggle = (rule: SecurityRule, on: boolean) => onChange(SECURITY_RULES.filter((candidate) => candidate === rule ? on : rules.includes(candidate)));
  return <fieldset className="experiment-rules">
    <legend data-tip={t("exp.rulesHint")}>{t("field.rules")}</legend>
    {SECURITY_RULES.map((rule) => {
      const on = rules.includes(rule);
      return <label key={rule} className="checkbox experiment-check" data-tip={t(`exp.ruleHint.${rule}`)}>
        <input type="checkbox" checked={on} disabled={on && rules.length === 1} onChange={(event) => toggle(rule, event.target.checked)} />{t(`exp.rule.${rule}`)}
      </label>;
    })}
  </fieldset>;
}
