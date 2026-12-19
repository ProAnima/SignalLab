// The editor's side of the API security checks: the canary wait's one output
// and how its wires follow, the two check nodes, their summaries and the
// verdicts' texts in every language.
import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { LOCALES } from "../src/lib/locales/index.ts";
import { connect, createNode, missingOutputs, patchNode, requiredPortsFor, validPortsFor } from "../src/lib/experimentGraph.ts";
import { canRetry, writtenVariable } from "../src/lib/experimentData.ts";
import { schemaSummary } from "../src/lib/experimentText.ts";
import { NODE_CATALOG, SECURITY_RULES } from "../src/lib/experimentCatalog.ts";
import { en } from "../src/lib/locales/en.ts";

const doc = (nodes, edges = []) => ({ version: 10, name: "t", params: [], profiles: [], profile: null, seed: null, nodes, edges });

test("a canary has one output, writes nothing and never retries", () => {
  const wait = createNode("wait_http", 0, 0);
  const canary = { ...wait, expect: "none" };
  assert.deepEqual(validPortsFor(wait), ["matched", "timeout"]);
  assert.deepEqual(validPortsFor(canary), ["next"]);
  assert.deepEqual(requiredPortsFor(canary), ["next"]);
  assert.deepEqual(validPortsFor("wait_http"), ["matched", "timeout"], "by type alone, the ordinary wait");
  assert.equal(writtenVariable(canary), null);
  assert.deepEqual(writtenVariable(wait), { name: "request", port: "matched" });
  assert.equal(canRetry(canary), false);
  assert.equal(canRetry(wait), true);
});

test("turning a wait into a canary and back carries its wires", () => {
  const start = createNode("start", 0, 0);
  const wait = createNode("wait_http", 200, 0);
  const end = createNode("end", 400, 0);
  const alarm = createNode("log", 400, 200);
  let graph = doc([start, wait, end, alarm], [
    { from: start.id, to: wait.id, port: "next" },
    { from: wait.id, to: end.id, port: "matched" },
    { from: wait.id, to: alarm.id, port: "timeout" },
    { from: alarm.id, to: end.id, port: "next" },
  ]);
  graph = patchNode(graph, wait.id, { expect: "none", retry: undefined });
  assert.deepEqual(graph.edges.filter((edge) => edge.from === wait.id), [{ from: wait.id, to: end.id, port: "next" }], "Matched became Next, Timeout went");
  assert.equal(missingOutputs(graph).size, 0);
  assert.equal(connect(graph, wait.id, "timeout", alarm.id), graph, "a canary has no Timeout to wire");
  graph = patchNode(graph, wait.id, { expect: undefined });
  assert.deepEqual(graph.edges.filter((edge) => edge.from === wait.id), [{ from: wait.id, to: end.id, port: "matched" }]);
  // Any other change leaves the wires as they are, port-less ones included.
  const plain = doc([start, end], [{ from: start.id, to: end.id }]);
  assert.equal(patchNode(plain, start.id, { x: 50 }).edges[0], plain.edges[0]);
});

test("the check nodes start as something that runs", () => {
  const schema = createNode("assert_schema", 0, 0);
  assert.equal(typeof schema.schema, "object");
  const security = createNode("assert_security", 0, 0);
  assert.deepEqual(security.rules, [...SECURITY_RULES]);
  for (const type of ["assert_schema", "assert_security"]) {
    assert.equal(NODE_CATALOG[type].group, "check");
    assert.deepEqual(validPortsFor(type), ["next"]);
  }
});

test("a schema is summed up in its own notation", () => {
  assert.equal(schemaSummary({ type: "object", required: ["id", "name"], additionalProperties: false }), "object · required: id, name · additionalProperties: false");
  assert.equal(schemaSummary({ type: ["object", "null"] }), "object | null");
  assert.equal(schemaSummary({ properties: {} }), "{…}");
  assert.equal(schemaSummary(true), "true");
  assert.ok(schemaSummary({ type: "object", required: Array.from({ length: 40 }, (_, i) => `field${i}`) }).length <= 80);
});

test("every verdict the engine gives has a text and every rule a name, in every language", () => {
  const reasons = {
    schema: ["additional", "required", "type", "keyword"],
    hsts: ["ok", "missing", "short", "invalid", "not_https"],
    nosniff: ["ok", "wrong", "missing"],
    csp: ["ok", "report_only", "missing"],
    cors: ["ok", "echoed", "null", "no_origin"],
    cookies: ["ok", "flags", "none"],
  };
  // The engine's reasons, read from its source, are exactly these.
  const source = readFileSync(new URL("../engine/src/response_checks.rs", import.meta.url), "utf8");
  const given = new Set([
    ...[...source.matchAll(/Verdict::new\("(\w+)", VerdictState::\w+, "(\w+)"\)/g)].map(([, rule, reason]) => `${rule}.${reason}`),
    ...[...source.matchAll(/failed\("(\w+)"\)/g)].map(([, reason]) => `schema.${reason}`),
  ]);
  assert.deepEqual([...given].sort(), Object.entries(reasons).flatMap(([rule, list]) => list.map((reason) => `${rule}.${reason}`)).sort());
  for (const { code, dict } of LOCALES) {
    for (const [rule, list] of Object.entries(reasons)) for (const reason of list) assert.ok(dict[`exp.verdict.${rule}.${reason}`], `${code}: exp.verdict.${rule}.${reason}`);
    for (const rule of SECURITY_RULES) {
      assert.ok(dict[`exp.rule.${rule}`], `${code}: exp.rule.${rule}`);
      assert.ok(dict[`exp.ruleHint.${rule}`], `${code}: exp.ruleHint.${rule}`);
    }
  }
  assert.equal(Object.keys(en).filter((key) => key.startsWith("exp.verdict.")).length, Object.values(reasons).flat().length, "no verdict text nobody gives");
});
