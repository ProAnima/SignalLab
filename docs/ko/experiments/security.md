---
title: API 보안 검사
description: 테스트할 권한이 있는 API가 해야 할 일을 기준으로 검사합니다 — 역할별 접근, 응답이 드러내는 것, 속도 제한, 서버 측 요청 위조, 보안 헤더를 실험 노드와 시작용 템플릿 세 개로 확인합니다.
---

# API 보안 검사

실험은 다른 것을 검사하듯 API의 보안도 검사할 수 있습니다. 요청을 보내고, 돌아온 것을
판정합니다. Signal Lab은 약점을 찾아다니지 않습니다 — 스캐너가 아닙니다. API가 누구에게
무엇을 해야 하는지를 여러분이 정하면, 실행이 편집기에서든 명령줄에서든 CI에서든 매번
그대로 되는지 증명합니다.

::: warning
직접 소유하거나 테스트할 권한이 있는 API만 검사하십시오. 시작용 템플릿은 루프백을
가리킵니다. 매개변수는 여러분의 테스트 환경으로 바꾸고, 다른 사람의 호스트로는 절대
바꾸지 마십시오.
:::

## 각 검사가 잡아내는 것 {#map}

| 잡을 것 | 사용할 것 | OWASP API Security Top 10 (2023) |
| --- | --- | --- |
| 한 사용자가 다른 사용자의 객체에 접근하거나, 다른 역할을 위한 기능에 접근함 | 매트릭스와 함께 실행하는 [[ui:exp.templateAccess]] | API1 Broken Object Level Authorization, API5 Broken Function Level Authorization |
| 응답이 있어서는 안 되는 필드를 담거나, 클라이언트가 설정해서는 안 되는 필드를 되돌려 줌 | `"additionalProperties": false`가 있는 [[ui:exp.node.assert_schema]] | API3 Broken Object Property Level Authorization |
| 클라이언트가 얼마나 빨리 호출할 수 있는지에 제한이 없음 | [[ui:exp.templateRateLimit]] — 부하를 준 뒤 429와 `Retry-After`를 검사 | API4 Unrestricted Resource Consumption |
| 서버가 받은 URL을 그대로 가져옴 | [[ui:exp.templateSsrf]] — 아무것도 듣지 않아야 하는 대기 | API7 Server Side Request Forgery |
| HSTS, nosniff, CSP 누락, 자격 증명과 함께 모든 오리진을 신뢰하는 CORS, 플래그 없는 쿠키 | [[ui:exp.node.assert_security]] | API8 Security Misconfiguration |

템플릿은 [[ui:exp.templates]] 아래에서 열거나 이름으로 실행하십시오:
`signallab run ssrf-canary`.

## 역할별 접근 {#access}

[[ui:exp.templateAccess]]는 같은 요청을 세 번 동시에 보냅니다 — 관리자로, 일반
사용자로, 자격 증명 없이 — 그리고 각 상태를 그 역할이 받아야 하는 것과 비교합니다.
토큰은 시크릿인 `{{secret.ADMIN_TOKEN}}`과 `{{secret.USER_TOKEN}}`이라서 단계, 보고서,
인스펙터 어디에도 나타나지 않습니다([데이터와 템플릿](data.md#secrets)).

| 매개변수 | 내용 | 기본값 |
| --- | --- | --- |
| `api` | API의 기본 URL | `http://127.0.0.1:8080` |
| `path` | 요청의 경로 | `/users/1/orders` |
| `admin`, `user`, `guest` | 각 역할이 받아야 하는 상태 | `200`, `200`, `401` |

한 번의 실행은 경로 하나를 검사합니다. 매트릭스는 많은 경로를 검사합니다: 객체나 기능마다
한 행에 각 역할이 받아야 하는 상태를 적습니다. 다른 사용자의 객체는 사용자에게
거부되어야 하고(객체 수준), 관리자의 기능은 관리자 외의 누구에게도 거부되어야
합니다(기능 수준).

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

각 행은 독립된 실행이며, 요약과 JUnit 보고서에서 그 값으로 이름이 붙습니다.
[실행 매트릭스](../automation/cli.md#matrix)를 참고하십시오.

## 응답이 드러내는 것 {#schema}

[[ui:exp.node.http]] 요청 뒤의 [[ui:exp.node.assert_schema]] 노드는 응답의 JSON을 API가
돌려줘야 하는 것의 스키마와 대조합니다. 응답에 있을 수 있는 필드를 적고, 모든 객체에
`"additionalProperties": false`를 쓰십시오:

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

`password_hash`나 `is_admin`이 있는 응답은 실패하며, 판정은 각 필드를 JSON 포인터로
알려 줍니다: `/password_hash`, `/owner/email`. 대량 할당을 찾으려면 클라이언트가
설정해서는 안 되는 필드 — 요청 본문의 `"is_admin": true` — 를 보내고 응답이 그것을
받아들이지 않는지 검사하십시오. [JSON schema](nodes.md#node-assert_schema)를
참고하십시오.

## 속도 제한 {#rate-limit}

[[ui:exp.templateRateLimit]]은 [부하](load.md)로 버스트를 보냅니다 — 1초 동안 초당 요청
20개, 동시에 4개 — 다섯 개를 허용하는 에뮬레이션된 API에, 임계값 `error_rate > 0`과
함께: 버스트는 거부를 만나야 합니다. 그다음 요청 하나는 최소 1초의 `Retry-After`와
함께 429를 받아야 합니다.

`api`를 자신의 서비스로 향하게 하고 에뮬레이터를 제거하면 실제 제한을 검사할 수
있습니다. 제한이 적용되어야 할 만큼 속도와 지속 시간을 높이십시오. 단계가 통과하는지는
부하의 임계값이 결정합니다. [부하 테스트](load.md#thresholds)를 참고하십시오.

## 서버 측 요청 위조 {#canary}

[[ui:exp.templateSsrf]]는 API에 URL을 가져오라고 요청합니다 — `POST {{api}}/fetch`,
`{"url": "{{canary}}/latest/meta-data/"}` — 그 URL은 루프백의 에뮬레이션된 내부
서비스이며, 클라우드의 메타데이터를 대신합니다. 같은 주소의 [[ui:exp.node.wait_http]]는
요청이 오지 않기를 기대합니다: API가 그 URL을 가져가면 대기가 그 요청을 잡아 실행이
실패하고, 메서드, 경로, 보낸 쪽을 알려 줍니다.

| 매개변수 | 내용 | 기본값 |
| --- | --- | --- |
| `api` | URL을 받는 API | `http://127.0.0.1:8080` |
| `canary` | 대기와 에뮬레이터가 수신하는 주소 | `http://127.0.0.1:18199` |

요청을 여러분의 API가 URL을 받는 것으로 바꾸십시오 — 내려받을 아바타, 호출할 웹훅,
가져올 문서 등입니다. 같은 카나리가 주입된 콜백도 잡습니다: 테스트 대상 시스템이
절대 호출해서는 안 되는 곳 어디에든 카나리의 주소를 넣어 주십시오.
[카나리](nodes.md#canary)를 참고하십시오.

## 보안 헤더 {#headers}

요청 뒤의 [[ui:exp.node.assert_security]] 노드는 HSTS, nosniff, CSP, CORS, 쿠키
플래그를 판정하며, 규칙마다 독립된 판정이 나옵니다. CORS를 시험하려면 그 앞의 요청에
외부 오리진을 넣으십시오:

1. [[ui:exp.node.http]] 노드에 헤더 `Origin`을 `https://attacker.example`로 추가합니다.
2. 그 뒤에 [[ui:exp.node.assert_security]]를 추가합니다.
3. 실행합니다. 그 오리진에 `Access-Control-Allow-Origin: https://attacker.example`과
   `Access-Control-Allow-Credentials: true`로 답하는 API는 이 규칙에서 실패합니다.

적용되지 않는 규칙 — 일반 http에서의 HSTS, `Origin` 없는 CORS, 쿠키가 없을 때의
쿠키 — 은 해당 없음이며 단계를 실패시키지 않습니다. [보안 헤더](nodes.md#node-assert_security)를
참고하십시오.

## 결과 {#results}

모든 검사는 다른 것과 같은 단계입니다. 실행을 통과시키거나 실패시키고, 타임라인에
표시되며, 실행 보고서가 보관합니다. 스키마나 보안 검사는 판정 — 규칙, 상태, 이유, 읽은
값 — 도 그 단계에 보관하며, 보고서와 `signallab run --json`의 JSON에 들어 있습니다.
명령줄과 JUnit 보고서는 판정마다 한 줄씩 나열합니다. [`run_experiment`](../automation/mcp.md#tools-experiments)이 어시스턴트에게 주는 답도 마찬가지입니다. 실행 뒤에 노드를 선택하면
[[ui:exp.verdicts]] 아래에서 볼 수 있습니다.
