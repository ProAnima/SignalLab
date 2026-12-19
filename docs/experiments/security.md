---
title: API security checks
description: Check an API you are allowed to test against what it should do — access by role, what a response exposes, rate limits, server-side request forgery and security headers — with experiment nodes and three starter templates.
---

# API security checks

An experiment can check an API's security as it checks anything else: send the
requests, then judge what came back. Signal Lab does not go looking for
weaknesses — it is not a scanner. You say what the API should do for whom, and
a run proves that it does, every time, in the editor, on the command line or in
CI.

::: warning
Check only APIs you own or are allowed to test. The starter templates point at
loopback; change their parameters to your own test environment, never to
someone else's host.
:::

## What each check catches {#map}

| To catch | Use | OWASP API Security Top 10 (2023) |
| --- | --- | --- |
| One user reaching another user's objects, or a function meant for another role | [[ui:exp.templateAccess]], run with a matrix | API1 Broken Object Level Authorization, API5 Broken Function Level Authorization |
| A response carrying fields it should not, or echoing ones the client should not set | [[ui:exp.node.assert_schema]] with `"additionalProperties": false` | API3 Broken Object Property Level Authorization |
| No limit on how fast a client may call | [[ui:exp.templateRateLimit]] — a load, then a check for 429 and `Retry-After` | API4 Unrestricted Resource Consumption |
| The server fetching a URL it was handed | [[ui:exp.templateSsrf]] — a wait that must hear nothing | API7 Server Side Request Forgery |
| Missing HSTS, nosniff or CSP, CORS that trusts any origin with credentials, cookies without their flags | [[ui:exp.node.assert_security]] | API8 Security Misconfiguration |

Open the templates under [[ui:exp.templates]], or run them by name:
`signallab run ssrf-canary`.

## Access by role {#access}

[[ui:exp.templateAccess]] sends the same request three times at once — as an
administrator, as an ordinary user and with no credentials — and compares each
status with what that role should get. The tokens are secrets,
`{{secret.ADMIN_TOKEN}}` and `{{secret.USER_TOKEN}}`, so they never appear in a
step, a report or the Inspector ([Data and templates](data.md#secrets)).

| Parameter | What | Default |
| --- | --- | --- |
| `api` | The API's base URL | `http://127.0.0.1:8080` |
| `path` | The request's path | `/users/1/orders` |
| `admin`, `user`, `guest` | The status each role should get | `200`, `200`, `401` |

One run checks one path. A matrix checks many: one row per object or function,
with the status each role should get. Another user's object should be refused to
the user (object level); an administrator's function should be refused to anyone
else (function level).

```json
[
  { "path": "/users/1/orders", "admin": 200, "user": 200, "guest": 401 },
  { "path": "/users/2/orders", "admin": 200, "user": 403, "guest": 401 },
  { "path": "/admin/users",    "admin": 200, "user": 403, "guest": 401 }
]
```

```bash
SIGNALLAB_SECRET_ADMIN_TOKEN=… SIGNALLAB_SECRET_USER_TOKEN=… \
  signallab run access-matrix --param api=http://127.0.0.1:8080 \
  --matrix-file roles.json --junit junit.xml
```

Each row is a run of its own, named by its values in the summary and the JUnit
report. See [A matrix of runs](../automation/cli.md#matrix).

## What a response exposes {#schema}

A [[ui:exp.node.assert_schema]] node after an [[ui:exp.node.http]] request
checks the response's JSON against a schema of what the API should return. Write
the fields it may return, and `"additionalProperties": false` on every object:

```json
{
  "type": "object",
  "required": ["id", "name"],
  "additionalProperties": false,
  "properties": {
    "id": { "type": "integer" },
    "name": { "type": "string" },
    "owner": { "type": "object", "additionalProperties": false, "properties": { "id": { "type": "integer" } } }
  }
}
```

A response with `password_hash` or `is_admin` fails, and the verdicts name each
field by its JSON pointer: `/password_hash`, `/owner/email`. To look for mass
assignment, send a field the client should not set — `"is_admin": true` in a
request's body — and check that the answer does not take it. See
[JSON schema](nodes.md#node-assert_schema).

## Rate limits {#rate-limit}

[[ui:exp.templateRateLimit]] sends a burst under [load](load.md) — 20 requests
a second for a second, 4 at once — against an emulated API that allows five,
with the threshold `error_rate > 0`: the burst must meet refusals. One more
request then must get 429, with a `Retry-After` of at least a second.

Point `api` at your own service and remove the emulator to check the real limit;
raise the rate and the duration until the limit should apply. A load's
thresholds decide whether the step passes; see [Load testing](load.md#thresholds).

## Server-side request forgery {#canary}

[[ui:exp.templateSsrf]] asks an API to fetch a URL — `POST {{api}}/fetch` with
`{"url": "{{canary}}/latest/meta-data/"}` — where the URL is an emulated internal
service on loopback, standing in for a cloud's metadata. A
[[ui:exp.node.wait_http]] on the same address expects no request: if the API
ever fetches the URL, the wait catches the request and the run fails, naming the
method, the path and who sent it.

| Parameter | What | Default |
| --- | --- | --- |
| `api` | The API that takes a URL | `http://127.0.0.1:8080` |
| `canary` | The address the wait and the emulator listen on | `http://127.0.0.1:18199` |

Change the request to the one your API takes a URL in — an avatar to download, a
webhook to call, a document to import. The same canary catches an injected
callback: give the system under test the canary's address anywhere it should
never call. See [A canary](nodes.md#canary).

## Security headers {#headers}

A [[ui:exp.node.assert_security]] node after a request judges HSTS, nosniff,
CSP, CORS and cookie flags, each rule a verdict of its own. To try CORS, put a
foreign origin on the request before it:

1. On the [[ui:exp.node.http]] node, add the header `Origin` with
   `https://attacker.example`.
2. After it, add [[ui:exp.node.assert_security]].
3. Run. An API that answers that origin with
   `Access-Control-Allow-Origin: https://attacker.example` and
   `Access-Control-Allow-Credentials: true` fails the rule.

A rule that does not apply — HSTS over plain http, CORS without an `Origin`,
cookies when none are set — is not applicable, and does not fail the step. See
[Security headers](nodes.md#node-assert_security).

## Results {#results}

Every check is a step like any other: it passes or fails the run, the timeline
shows it, and the run's report keeps it. A schema or security check also keeps
its verdicts — rule, state, reason and the values it read — on its step, in the
report and in the JSON of `signallab run --json`; the command line and the JUnit
report list one line per verdict, and so does what [`run_experiment`](../automation/mcp.md#tools-experiments) answers an assistant. After a run, select the node to see them under
[[ui:exp.verdicts]].
