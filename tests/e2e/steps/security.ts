/** API security checks in the experiment editor: the SSRF canary, a JSON schema and the security headers. */
import { T, textOf, until, button, buttonWith, checkbox, control, unnamed, click, type, setChecked, key, type Key, type StepArgs, type Expect } from "../dsl";
import { openTemplate, runAndWait, selectNode } from "./experiment";

/** The account the tour's API returns: two fields, nothing else allowed. */
const ACCOUNT_SCHEMA = {
  type: "object",
  required: ["id", "name"],
  additionalProperties: false,
  properties: { id: { type: "integer" }, name: { type: "string" } },
};

/** Adds a node after the selected one with Add next, by its name in the add menu. */
async function addNext(editor: HTMLElement, properties: HTMLElement, kind: Key, expect: Expect) {
  await click(buttonWith(properties, T("exp.addNext")));
  const search = await until("the add menu", () => document.querySelector<HTMLInputElement>(".experiment-add-menu input"));
  await type(search, T(kind));
  key(search, { key: "Enter", code: "Enter" });
  await until(`${T(kind)} in the properties`, () => textOf(editor.querySelector(".experiment-properties h2")) === T(kind));
  const added = editor.querySelector<HTMLElement>(".experiment-properties")!;
  const nameless = unnamed(added);
  expect(`${T(kind)}: every field and button has a name`, nameless.length === 0, nameless.join(" | "));
  return added;
}

const verdictRows = (properties: HTMLElement) => [...properties.querySelectorAll<HTMLElement>(".experiment-verdicts li")];
const hasField = (root: HTMLElement, label: string) => { try { return !!control(root, label); } catch { return false; } };

export async function experimentSecurity(expect: Expect, args: StepArgs) {
  // The SSRF canary, its emulated internal service and its wait moved to a free port.
  const editor = await openTemplate("exp.templateSsrf");
  const canary = `127.0.0.1:${args.canary}`;
  const api = `http://127.0.0.1:${args.port}`;
  await click(button(editor, T("exp.params")));
  let params = await until("the parameters", () => document.querySelector<HTMLElement>(".experiment-params"));
  // First an API that takes the URL and never fetches it: the fixture's /safe/fetch only answers.
  await type(control(params, T("exp.paramValue"), 0), `${api}/safe`);
  await type(control(params, T("exp.paramValue"), 1), `http://${canary}`);
  await click(button(params, T("exp.close")));
  const emulator = await selectNode(editor, "exp.node.emulator");
  await click(button(emulator, T("emu.edit")));
  const dialog = await until("the emulator dialog", () => document.querySelector<HTMLDialogElement>("dialog.emu-dialog[open]"));
  await type(control(dialog, T("emu.bind")), canary);
  await click(button(dialog, T("emu.done")));
  await until("the dialog to close", () => !document.querySelector("dialog.emu-dialog[open]"));

  const wait = await selectNode(editor, "exp.node.wait_http", 0, expect);
  const node = () => [...editor.querySelectorAll<HTMLElement>(".experiment-node")].find((element) => textOf(element.querySelector(".experiment-node-type")) === T("exp.node.wait_http"))!;
  const ports = () => [...node().querySelectorAll<HTMLElement>(".experiment-port.output")]
    .map((element) => ["next", "matched", "timeout"].find((port) => element.classList.contains(port)) ?? "?").sort().join(",");
  expect("the template's wait expects no request", (control(wait, T("exp.expect")) as HTMLSelectElement).value === "none");
  expect("a canary has one output", ports() === "next", ports());
  expect("…and no variable to write", !hasField(wait, T("exp.replyVariable")));
  // Back to an ordinary wait and to a canary again: the outputs follow, and the wire to End with them.
  await type(control(wait, T("exp.expect")), "request");
  await until("the ordinary wait's outputs", () => ports() === "matched,timeout");
  expect("an ordinary wait writes a variable", hasField(wait, T("exp.replyVariable")));
  await type(control(wait, T("exp.expect")), "none");
  await until("the canary's one output", () => ports() === "next");
  await type(control(wait, T("exp.listenOn")), canary);

  let { outcome, rows } = await runAndWait(editor, 20000);
  expect("an API that never fetches the URL passes", outcome === T("exp.passed"), `${outcome} · ${rows.join(" | ")}`);
  expect("…the canary heard nothing", rows.some((row) => row.includes(T("exp.step.quiet", { ms: 2000, unmatched: 0 }))), rows.join(" | "));

  // Then the API that fetches whatever URL it is handed: the canary catches the request.
  await click(button(editor, T("exp.params")));
  params = await until("the parameters", () => document.querySelector<HTMLElement>(".experiment-params"));
  await type(control(params, T("exp.paramValue"), 0), api);
  await click(button(params, T("exp.close")));
  ({ outcome, rows } = await runAndWait(editor, 20000));
  expect("an API that fetches the URL fails at the canary", outcome.startsWith(T("exp.failed")), `${outcome} · ${rows.join(" | ")}`);
  expect("…naming the request it caught", rows.some((row) => row.includes("GET /latest/meta-data/") && row.includes(canary)), rows.join(" | "));

  // A JSON schema and the security headers after an HTTP request.
  const checks = await openTemplate("exp.templateHttp");
  await type(control(await selectNode(checks, "exp.node.http"), "URL"), `${api}/account`);
  const status = await selectNode(checks, "exp.node.assert_status");
  let schema = await addNext(checks, status, "exp.node.assert_schema", expect);
  const text = control(schema, T("field.schema")) as HTMLTextAreaElement;
  await type(text, "{");
  expect("text that is not JSON is marked, with why", text.classList.contains("invalid") && textOf(schema).includes(T("exp.schemaNotJson")), textOf(schema));
  await type(text, JSON.stringify(ACCOUNT_SCHEMA, null, 2));
  expect("a schema clears the mark", !text.classList.contains("invalid") && !textOf(schema).includes(T("exp.schemaNotJson")));
  const security = await addNext(checks, schema, "exp.node.assert_security", expect);
  expect("every rule is on in a new node", ["hsts", "nosniff", "csp", "cors", "cookies"].every((rule) => checkbox(security, T(`exp.rule.${rule}` as Key)).checked));
  await setChecked(checkbox(security, T("exp.rule.cors")), false);

  ({ outcome, rows } = await runAndWait(checks));
  expect("a careful API passes both checks", outcome === T("exp.passed"), `${outcome} · ${rows.join(" | ")}`);
  const judged = await until("the security verdicts", () => verdictRows(security).length > 0 && verdictRows(security));
  const states = judged.map((row) => row.className).join(",");
  expect("four verdicts: HSTS not applicable over http, the other three passed", states === "skipped,held,held,held", `${states} · ${judged.map(textOf).join(" | ")}`);
  expect("…and none for CORS, which is off", !judged.some((row) => textOf(row).includes(T("exp.rule.cors"))));

  await type(control(await selectNode(checks, "exp.node.http"), "URL"), `${api}/account/leaky`);
  ({ outcome, rows } = await runAndWait(checks));
  expect("a response with a field the schema does not allow fails", outcome.startsWith(T("exp.failed")), `${outcome} · ${rows.join(" | ")}`);
  schema = await selectNode(checks, "exp.node.assert_schema");
  const broken = await until("the schema's verdicts", () => verdictRows(schema).length > 0 && verdictRows(schema));
  expect("…naming the field by its pointer", broken.length === 1 && broken[0].classList.contains("broken") && textOf(broken[0]).includes("/password_hash"), broken.map(textOf).join(" | "));
}
