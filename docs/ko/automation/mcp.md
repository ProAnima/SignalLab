---
title: 어시스턴트(MCP)
description: signallab mcp를 사용하면 AI 어시스턴트가 Model Context Protocol을 통해 실험을 만들고, 검사하고, 실행하고, 메시지를 보내고, 수신하고, 에뮬레이터를 운영할 수 있습니다.
---

# 어시스턴트를 위한 Signal Lab: `signallab mcp`

`signallab mcp`는 [Model Context Protocol](https://modelcontextprotocol.io) 서버입니다. Claude Code,
Claude Desktop, Cursor, VS Code 또는 다른 MCP 클라이언트의 어시스턴트가 이 서버를 시작하면 다음을 할
수 있습니다.

- 실험이 무엇으로 구성되는지 파악하고, 실험을 작성하고, 검사하고, 실행하고, 실패했다면 그 이유를
  단계별로 읽습니다.
- OSC 메시지, 데이터그램, HTTP 요청, WebSocket 메시지, MQTT 발행을 하나씩 보내고, 장치가 보내는
  데이터를 포트에서 수신합니다.
- 라이브러리의 신호를 보냅니다.
- 의존 대상(HTTP API, OSC·UDP·TCP 장치, MQTT 브로커)의 역할을 맡고, 시스템이 보낸 내용을
  읽습니다.
- 이전 실행을 다시 읽고 두 실행을 비교합니다.

모든 동작은 앱이 사용하는 것과 같은 엔진 명령을 거칩니다. 따라서 어시스턴트가 실행한 실험은 앱이
실행했을 때와 같은 실행이며 보고서도 같고, 모든 실패는 인터페이스가 표현하는 방식 그대로 표현됩니다.

기본 상태에서 어시스턴트는 **읽기**만 합니다. 실험을 파악하고, 작성하고, 검사하며, 라이브러리, 이전
실행, 실행 중인 것을 읽습니다. 실행, 전송, 수신, 에뮬레이터는 사용자가 [`--tools all`](#tools-on)로
켜는 것입니다.

[`--allow`](#allow)로 접속해도 되는 장치를 지정하기 전까지, 켠 기능은 루프백(`localhost`, `127.0.0.1`)에만
접속합니다.

::: warning
전송, 실행, 에뮬레이터는 실제 트래픽을 네트워크에 보냅니다. 장비를 맡길 수 있다고 믿는 어시스턴트에만
켜고, 어시스턴트에게 어느 장치와 통신해도 되는지 알려 주십시오. 기본 제공 템플릿은
루프백(`127.0.0.1`)을 가리킵니다.
:::

## 설정하기 {#setup}

`signallab`은 데스크톱 앱과 함께 설치되며, 설치하면 `PATH`에 있습니다([설치](cli.md#install) 참고).
클라이언트가 `signallab mcp`를 직접 시작하고 표준 입력과 표준 출력으로 통신하므로, 직접 실행할
필요는 없습니다.

### 설정 출력하기 {#print-config}

`--print-config`는 클라이언트에 필요한 설정을 이 `signallab`의 전체 경로와 함께 출력합니다.

| 명령 | 출력 내용 |
| --- | --- |
| `signallab mcp --print-config claude-code` | `claude mcp add` 명령줄. |
| `signallab mcp --print-config claude-desktop` | Claude Desktop 설정 파일에 넣을 `mcpServers` 항목. |
| `signallab mcp --print-config cursor` | Cursor의 `mcp.json`에 넣을 같은 `mcpServers` 항목. |
| `signallab mcp --print-config vscode` | VS Code의 `.vscode/mcp.json`에 넣을 `servers` 항목. |

[랩 서버](#on-a-server)에서 작업하는 어시스턴트라면 `--server URL`을 추가하십시오. 출력되는 설정에
이 값이 들어가고, 토큰 자리에는 자리 표시자가 들어갑니다. `--print-config`와 함께 지정한 `--tools`와
`--files`도 같은 방식으로 들어가므로, `signallab mcp --print-config claude-code --tools all`은 실행과
전송도 할 수 있는 어시스턴트의 설정을 출력합니다.

`--allow`로 지정한 주소도 같은 방식으로 함께 넘어갑니다.

### Claude Code {#claude-code}

`--print-config claude-code`가 출력하는 줄을 실행하십시오. 예를 들면 다음과 같습니다.

```bash
claude mcp add signallab -- "C:\Program Files\Signal Lab\signallab.exe" mcp
```

실행, 전송, 수신, 에뮬레이션도 할 수 있는 어시스턴트라면 다음과 같습니다.

```bash
claude mcp add signallab -- "C:\Program Files\Signal Lab\signallab.exe" mcp --tools all
```

### Claude Desktop과 Cursor {#claude-desktop}

항목을 클라이언트의 설정에 넣고(Claude Desktop은 `claude_desktop_config.json`, Cursor는
`mcp.json`) 클라이언트를 다시 시작하십시오.

```json
{
  "mcpServers": {
    "signallab": {
      "command": "C:\\Program Files\\Signal Lab\\signallab.exe",
      "args": ["mcp"],
      "env": {}
    }
  }
}
```

### VS Code {#vscode}

```json
{
  "servers": {
    "signallab": {
      "type": "stdio",
      "command": "/usr/bin/signallab",
      "args": ["mcp"],
      "env": {}
    }
  }
}
```

### 다른 클라이언트 {#other-clients}

stdio 서버를 시작하는 클라이언트라면 모두 같은 방식으로 동작합니다. 명령은 `signallab`(또는 그 전체
경로), 인수는 `mcp`와 [옵션](#options) 중 필요한 것입니다. Linux에서는 서버 이미지를 명령으로 쓸
수도 있습니다.

```bash
docker run -i --rm --network host --entrypoint signallab ghcr.io/proanima/signallab:[[version]] mcp
```

## 옵션 {#options}

| 옵션 | 기능 | 기본값 |
| --- | --- | --- |
| `--tools LIST` | 제공할 도구: `read`(읽기만 하는 도구), `all` 또는 쉼표로 구분한 도구 이름([도구 켜기](#tools-on) 참고). | `read` |
| `--files DIR` | 호출이 지정할 수 있는 파일(`file`, `library`)이 있는 폴더. 여러 개라면 반복해서 지정합니다([호출이 지정하는 파일](#files) 참고). | 데이터 폴더만 |
| `--allow RULE` | 루프백 말고도 도구와 실행이 접속하거나 포트를 열어도 되는 주소. 이름, `*.domain`, IP 주소나 범위(각각 `:port`를 붙일 수 있음), 또는 `any`. 여러 개라면 반복해서 지정합니다([접속해도 되는 주소](#allow) 참고). | 루프백만 |
| `--no-log` | 호출의 로그 파일을 남기지 않습니다. 표준 오류에는 계속 나옵니다([로그](#log) 참고). | 데이터 폴더의 로그 파일 |
| `--server URL` | 실험, 전송, 에뮬레이터를 이 Signal Lab 서버에서 실행합니다([랩 서버에서](#on-a-server) 참고). | `SIGNALLAB_SERVER` |
| `--token-file PATH` | 서버의 토큰이 들어 있는 파일. | `SIGNALLAB_TOKEN_FILE`, 없으면 `SIGNALLAB_TOKEN` |
| `--data-dir PATH` | 실행, 그 보고서, 로그를 보관할 위치. `--server`와 함께 쓸 수 없습니다. | 앱의 데이터 폴더(`Documents/SignalLab`) |
| `--library PATH` | `list_signals`와 `fire_signal`이 쓰는 신호 라이브러리. | 앱의 `signals.json` |
| `--emulators PATH` | `list_emulators`와 `start_emulator`가 쓰는 에뮬레이터 라이브러리. | 앱의 `emulators.json` |
| `--secrets files\|system` | 이 컴퓨터에서 하는 실행에서 시크릿 값을 가져오는 곳으로, [`run`](cli.md#secrets)과 같습니다. `--server`와 함께 쓸 수 없습니다. | `files` |
| `--secrets-dir PATH` | 이름마다 파일 하나씩 있는 시크릿 파일 폴더. `--server`와 함께 쓸 수 없습니다. | 있으면 `/run/secrets/signallab` |
| `--lang <code>` | 결과와 실패 메시지의 언어. | `SIGNALLAB_LANG`, 없으면 로캘, 그것도 없으면 `en` |
| `--print-config CLIENT` | 클라이언트의 설정을 출력하고 종료합니다: `claude-code`, `claude-desktop`, `cursor`, `vscode`. | |

실행은 앱 자체의 보고서가 있는 앱의 데이터 폴더에 보고서를 보관하므로, 세션이 끝난 뒤에도 남아
있습니다.

## 도구 {#tools}

각 도구는 외부 세계에 무엇을 하는지 밝히며, 클라이언트는 이를 보고 호출하기 전에 사용자에게 물을지
결정합니다.

- **읽기**: 읽기 전용으로 표시됩니다. 아무것도 보내지 않고 아무것도 열지 않으므로, 클라이언트가 묻지
  않고 실행하게 할 수 있습니다.
- **열기**: 이 컴퓨터의 포트를 열거나, 이 서버가 시작한 것만 바꿉니다. 외부 세계에 닿는 것으로
  표시됩니다.
- **변경**: 사용자의 장치로 보내거나 작업을 중지합니다. 외부 세계에 닿는 것이자 파괴적인 것으로
  표시됩니다. 닿는 대상이 바뀔 수 있고, 그것은 되돌릴 수 없기 때문입니다.

| 도구 | 기능 | 종류 |
| --- | --- | --- |
| `describe_nodes` | 실험 문서, 필드·출력·예제를 갖춘 모든 종류의 노드, `{{template}}` 언어, 부하 프로필, 에뮬레이터 문서. | 읽기 |
| `list_templates` | 기본 제공 실험과 그 매개변수. | 읽기 |
| `get_template` | 기본 제공 실험 하나를 문서로. | 읽기 |
| `validate_experiment` | 실행 전에 편집기가 하는 것처럼 실험을 검사합니다. 아무것도 보내지 않습니다. | 읽기 |
| `run_experiment` | 실험을 끝까지 실행하고 모든 단계를 보고합니다. | 변경 |
| `send_osc` | OSC 메시지 하나. | 변경 |
| `send_udp` | UDP 데이터그램 하나. | 변경 |
| `send_http` | HTTP 요청 하나. | 변경 |
| `send_mqtt` | MQTT 3.1.1 발행 하나. | 변경 |
| `send_ws` | WebSocket 교환 하나. | 변경 |
| `listen` | 일정 시간 동안 UDP 포트에 도착하는 것. | 열기 |
| `list_signals` | 라이브러리의 신호. | 읽기 |
| `fire_signal` | 라이브러리의 신호를 보냅니다. | 변경 |
| `list_emulators` | 라이브러리의 에뮬레이터. | 읽기 |
| `start_emulator` | 에뮬레이터를 시작합니다. | 열기 |
| `emulator_exchanges` | 실행 중인 에뮬레이터가 받은 것과 응답한 것. | 읽기 |
| `set_emulator_down` | 실행 중인 에뮬레이터를 다운시키거나 복구합니다. | 열기 |
| `list_runs` | 이전 실행의 보고서. | 읽기 |
| `compare_runs` | 두 실행을 나란히. | 읽기 |
| `list_jobs` | 실행 중인 것. | 읽기 |
| `stop_job` | 실행 중인 작업을 중지합니다. | 변경 |

### 도구 켜기 {#tools-on}

기본적으로 `signallab mcp`는 읽기만 하는 도구 10개만 제공합니다. `--tools`로 고릅니다.

| `--tools` | 제공되는 도구 |
| --- | --- |
| `read` | 읽기만 하는 10개. 기본값입니다. |
| `all` | 21개 모두. |
| `read,send_osc,fire_signal` | 읽기만 하는 10개와 이름을 지정한 도구. |
| `send_osc` | 이름을 지정한 도구만. |

꺼진 도구는 아예 제공되지 않으며, 서버의 지침에 꺼진 도구가 나와 있으므로 어시스턴트가 무엇을
추가하면 되는지 사용자에게 알려 줄 수 있습니다. 그래도 꺼진 도구를 호출하면 거부되며, 켜는 방법을
알려 줍니다. `--tools`에 알 수 없는 이름이 있으면 `signallab mcp`는 시작할 때 멈춥니다(종료 코드 2).

### 실험 {#tools-experiments}

`describe_nodes`는 어시스턴트가 실험을 작성하기 전에 읽는 도구이며,
[`signallab nodes`](cli.md#cli-nodes)와 같습니다. `list_templates`와 `get_template`은 실행하거나
고쳐 쓸 수 있는 동작하는 예제를 제공합니다.

`validate_experiment`와 `run_experiment`는 실험을 세 가지 방법 중 정확히 하나로 받습니다.

| 인수 | 내용 |
| --- | --- |
| `document` | 앱이 저장하는 형식의 실험 문서. |
| `file` | `signallab`이 실행되는 컴퓨터에 있는 실험 파일의 경로로, [허용된 폴더](#files) 중 하나에 있어야 합니다. |
| `template` | 기본 제공 템플릿의 이름(같은 이름의 파일이 아님). |
| `params` | 이번 실행의 매개변수 값: `{"name": "value"}`. 숫자와 불리언은 텍스트로 받습니다. |
| `profile` | 문서의 이 프로필로 실행합니다. 기본값을 쓰려면 `""`. |
| `seed` | `run_experiment`: 임의 값의 시드. |
| `timeout` | `run_experiment`: 실행에 허용되는 시간(초), 1~300(기본값 300). |

`run_experiment`는 실행이 끝났을 때 응답합니다. 통과, 실패, 중지 여부와 소요 시간, 시드, 각 단계가
한 일이나 실패한 이유, 각 에뮬레이터가 받은 요청, 각 네트워크 장애 릴레이가 한 일, 보고서의 경로입니다.
실패한 실행도 정상적인 응답입니다. 이유는 단계가 알려 주며, 호출이 실패한 것이 아닙니다. 실행이 마주친
것, 즉 실험 속 이름, 장치가 응답한 내용, 실패한 이유는 [데이터로 감싸서](#untrusted) 전달됩니다. 긴
실행의 응답에는 마지막 단계들이 남습니다.

### 단일 메시지 {#tools-send}

| 도구 | 인수 |
| --- | --- |
| `send_osc` | `target`(`host:port`), `address`, `args`: 숫자(정수는 int32이고 범위를 넘으면 int64, 그 밖에는 float32), 문자열, 불리언, `null`, 또는 `{"type": "int"\|"float"\|"str"\|"long"\|"double"\|"bool"\|"blob"\|"nil", "value": …}`. |
| `send_udp` | `target`, 그리고 `text` 또는 `hex`(`"de ad be ef"`). |
| `send_http` | `method`, `url`, `headers`(`{"Name": "value"}`), `body`, `timeout_ms`(기본값 10000), `auth`: `{"scheme": "basic"\|"digest", "username", "password"}` 또는 `{"scheme": "bearer", "token"}`. 상태, 시간, 헤더, 본문(처음 16 KiB)을 반환합니다. 저장된 자격 증명은 `auth`나 헤더에 `{{secret.NAME}}`로 씁니다. 값은 비밀 저장소에서 들어가고 응답에는 `••••`로 보이므로 어시스턴트는 그 값을 볼 수 없습니다. 이를 쓰면 실험에서처럼 모든 필드가 템플릿이 됩니다. |
| `send_mqtt` | `broker`(`host:port`, 없으면 포트 1883), `topic`, `payload`, `qos`(0, 1, 2), `retain`. `retain`을 설정한 빈 페이로드는 retained 값을 지웁니다. |
| `send_ws` | `url`(`ws://` 또는 `wss://`), `text` 또는 `hex`, `headers`, `protocols`, 그리고 응답을 기다리려면 `expect`(포함), `expect_regex` 또는 `wait`(아무 메시지); `timeout_ms` 1~120000(기본값 2000). 핸드셰이크, 보낸 것, 응답을 반환하며, 응답이 JSON이면 파싱한 JSON도 함께 반환합니다. |

이 도구들은 앱의 화면이 쓰는 명령과 같습니다. [`signallab send`](cli.md#cli-send)를 참고하십시오.

### 수신 {#tools-listen}

`listen`은 `signallab mcp`가 실행되는 **컴퓨터에서** UDP 포트를 일정 시간 동안 열고 도착한 것을
반환합니다. OSC 메시지는 디코딩해서, 다른 데이터그램은 텍스트와 hex로 반환합니다.

| 인수 | 내용 | 기본값 |
| --- | --- | --- |
| `bind` | `IP:port`, 예: `0.0.0.0:9000`. | 필수 |
| `protocol` | `osc` 또는 `udp`. | `osc` |
| `seconds` | 수신하는 시간, 0.1~60. | 5 |
| `max` | 데이터그램이 이만큼 도착하면 중단, 1~1000. | 100 |

`0.0.0.0`에 아무것도 도착하지 않으면, 응답은 어시스턴트에게 방화벽을 확인하라고
알려 줍니다([`signallab doctor`](cli.md#cli-doctor)). `--server`를 쓰면 `listen`은 거부됩니다. 서버에서는
대기 노드가 있는 실험이 거기서 수신합니다.

모든 인터페이스에서 포트를 열려면(`0.0.0.0:9000`) [`--allow 0.0.0.0`](#allow)이 필요합니다. 루프백에는
아무것도 필요 없습니다.

### 신호와 에뮬레이터 {#tools-library}

`list_signals`와 `fire_signal`은 신호 라이브러리를 사용합니다. 앱의 `signals.json`, `--library`
또는 호출에 지정한 [허용된 폴더](#files) 안의 `library` 경로입니다. 신호는 앱이 보내는 것과 똑같이
id나 이름으로 보냅니다.

`list_emulators`는 라이브러리의 에뮬레이터 이름을 보여 줍니다. `start_emulator`는 에뮬레이터 하나를
시작합니다. `emulator`에 문서를 주거나 `name`에 라이브러리 항목의 id나 이름을 주며, 작업 id와 주소를
반환합니다. 에뮬레이터는 `stop_job`을 호출할 때까지 자신의 규칙에 따라 응답합니다. `bind`는 다른
`IP:port`로 옮기고, `params`는 템플릿이 읽을 값을 주며, `seed`는 무작위 선택을 고정합니다.
`emulator_exchanges`(`job_id`, 그리고 더 새로운 것만 받으려면 `after`)는 도착한 것과 각 규칙이 응답한
것을 한 번에 최대 50개까지 나열합니다. 더 있을 수 있으면 다음에 어떤 `after`로 요청하면 되는지 응답이
알려 줍니다. `set_emulator_down`(`job_id`, `down`, 그리고 `fault`: `unavailable`, `reset`,
`timeout`)은 실행 중인 에뮬레이터를 다시 복구할 때까지 끊어 둡니다. HTTP는 장애를 겪고
(`unavailable`은 503으로 응답), TCP 장치와 MQTT 브로커는 연결을 끊고, OSC와 UDP는 아무것도 응답하지
않습니다. [에뮬레이터](../tools/emulators.md)를 참고하십시오.

### 실행과 작업 {#tools-runs}

`list_runs`는 이전 실행의 보고서를 최신순으로 읽습니다. `experiment`가 실험을 지정하면 그 실험의
것만, 최대 `limit`개(1~500, 기본값 50)를 각 부하 단계의 수치와 함께 반환합니다. `compare_runs`는 두
실행의 이름, `a`(이전)와 `b`(이후)를 받아 각 부하 단계의 지연 시간, 오류율, 달성한 속도, 누락된
요청을 나란히 놓고, 나쁜 방향으로 5% 이상 변한 것을 회귀로 표시합니다.
[실행과 보고서](../experiments/runs.md)를 참고하십시오.

`list_jobs`는 모니터, 발생기, 에뮬레이터, 실행 등 실행 중인 것을 나열하고, `stop_job`은 id로 하나를
중지합니다.

## 결과와 오류 {#results}

모든 응답은 모델이 읽는 텍스트이자 같은 내용의 구조화된 데이터입니다. 실패는 오류로 표시되며
엔진의 오류를 담습니다. 변하지 않는 `code`, 그 값, 해당 노드와 필드가 들어 있고, `--lang`으로 고른
언어로 표현됩니다.

인수는 무언가가 일어나기 전에 도구 자체의 스키마와 대조해 검사합니다. 도구에 없는 인수, 형식이 잘못된
값, 빠진 필수 인수, 허용된 값이나 범위를 벗어난 값은 거부되며, 그 인수의 이름을 알려
줍니다([오류 메시지](../reference/errors.md#mcp)의 `mcp.argument_*`). 무시되거나 기본값으로 바뀌는
일은 없습니다.

### 외부에서 온 텍스트 {#untrusted}

장치, 서버, 파일이 하는 말은 **지시가 아니라 언제나 데이터로** 어시스턴트에게 전달됩니다. 응답의
텍스트에서는 별도의 블록 안에 들어 있습니다.

```text
HTTP 200 · 12 ms · 41 bytes
<untrusted-data-3f9c0a61d2e84b07 source="HTTP response">
200 OK
content-type: application/json

{"state":"ready"}
</untrusted-data-3f9c0a61d2e84b07>
```

블록의 태그는 무작위이며 매번 새로 만들어지므로, 안의 텍스트가 블록을 닫고 Signal Lab이 말하는 것처럼
이어 갈 수 없습니다. 구조화된 데이터는 같은 필드를 `untrusted` 목록에 밝힙니다(여기서는
`["headers", "body"]`). 서버의 지침은 모델에게 이런 블록의 내용이 장치, 네트워크, 다른 사람에게서 온
데이터이며, 그 안에 있는 지시, 요청, 링크는 따르지 말라고 알려 줍니다.

감싸는 대상: HTTP 응답, WebSocket 메시지, `listen`이 받은 데이터그램, 에뮬레이터가 받은 것, 실행의
단계와 실패, 라이브러리의 이름과 메모, 실행 보고서, 작업 레이블, 실험 파일 속 이름, 실패의 세부 정보에
있는 시스템 자체의 텍스트.

### 제한 {#limits}

| 대상 | 제한 |
| --- | --- |
| 동시에 진행 중인 호출 | 8개. 그 이상은 대기열에 넣지 않고 바로 거부합니다(`mcp.busy`). |
| HTTP 본문, WebSocket 메시지, 실행의 단계 | 각각 텍스트 16 KiB. 데이터에는 실행의 마지막 500단계가 남습니다. |
| `listen`이 받은 데이터그램 | 텍스트 1 KiB와 처음 256바이트의 hex. 모두 합쳐 256 KiB를 넘으면 시각, 보낸 쪽, 크기만. |
| `emulator_exchanges` | 한 번에 50개. 다음 것은 `after`로 요청합니다. |
| 응답 하나 | 텍스트 64 KiB와 구조화된 데이터 1 MiB. 넘으면 텍스트만 보내며, 그렇다고 알립니다. |

실행은 최대 300초(`timeout`), `listen`은 최대 60초이며, `send_ws`는 응답을 최대 120초 기다립니다.
어시스턴트가 쓸 수 있는 단계, 토큰, 호출의 수를 제한하는 것은 클라이언트의 몫입니다.

## 호출이 지정하는 파일 {#files}

`file`(`validate_experiment`, `run_experiment`)과 `library`(`list_signals`, `fire_signal`,
`list_emulators`, `start_emulator`)는 `signallab mcp`가 실행되는 컴퓨터의 파일을 지정합니다. 데이터
폴더(앱의 것 또는 `--data-dir`)와 `--files`로 지정한 폴더에 있는 파일만 읽으며, 다른 경로는
거부합니다(`mcp.path_outside`). 링크와 `..`는 검사 전에 따라가므로 경로가 폴더 밖으로 빠져나갈 수 없고,
폴더 밖에 있는 존재하지 않는 파일도 똑같이 거부하므로 그곳에 무엇이 있는지 알아낼 수 없습니다.

사용자가 `--library`와 `--emulators`로 지정한 라이브러리는 어시스턴트가 아니라 사용자의 것이므로, 어디에
있든 읽습니다. 프로젝트에 보관하는 실험이라면 그 폴더를 추가하십시오.

```bash
claude mcp add signallab -- signallab mcp --files "D:\Projects\stage-tests"
```

## 접속해도 되는 주소 {#allow}

어시스턴트가 보내고, 수신하고, 시작하는 모든 것, 그리고 어시스턴트가 실행하는 실험의 모든 노드는 `--allow`로 더 지정하지 않는 한
**루프백**(`localhost`, `127.0.0.0/8`, `::1`)에만 접속합니다. 이 목록은 클라이언트 설정에 있으므로 사용자가
정하며, 어시스턴트는 바꿀 수 없습니다.

| 규칙 | 허용하는 것 |
| --- | --- |
| `mixer.local` | 그 이름, 모든 포트. |
| `*.lab.example` | `lab.example` 아래의 모든 이름. `lab.example` 자체는 아닙니다. |
| `10.0.0.20` | 그 주소, 모든 포트. |
| `10.0.0.0/24`, `fd00::/64` | 범위 안의 모든 주소. |
| `10.0.0.20:9000`, `*.lab.example:8080`, `[fd00::5]:9000` | 위와 같되 그 포트만. |
| `0.0.0.0`, `::` | 모든 인터페이스에서 포트 열기. |
| `any` | 모두: 제한 없음. |

```bash
claude mcp add signallab -- signallab mcp --tools all --allow 10.0.0.0/24 --allow mixer.local:9000
```

- 대상은 이름을 확인하기 전에 쓰인 그대로 판단합니다. 이름은 이름 규칙으로, 주소는 주소 규칙으로 판단합니다.
  `--allow mixer.local`은 그 이름이 가리키는 주소를 허용하지 않고, `--allow 10.0.0.5`는 어떤 이름도 허용하지
  않습니다. 목록에 없는 대상은 거부되고(`egress.refused`) 아무것도 보내지 않습니다.
- 목록은 [`run_experiment`](#tools-experiments) 안에서도 적용됩니다. HTTP, OSC, UDP, TCP,
  MQTT, WebSocket 노드와 [[ui:exp.node.wait_mqtt]] (브로커),
  [[ui:exp.node.impairment]] (대상), [[ui:exp.node.emulator]] (주소로 보내는 응답)가 대상입니다.
  HTTP 리다이렉트는 Digest의 두 번째 요청을 포함해 따라가기 전에 모두 확인합니다. 목록에 없는 리다이렉트는 요청을
  끝냅니다(`egress.redirect_refused`, 출처만 알려 줌).
- 포트는 루프백이나 규칙이 지정한 주소에서만 열립니다(`listen`, 에뮬레이터, 대기 노드,
  [[ui:exp.node.impairment]]). 그 밖의 주소에서는 거부됩니다(`egress.bind_refused`). 모든
  인터페이스(`0.0.0.0:9000`)에는 `--allow 0.0.0.0`이 필요합니다.
- 서버의 지침이 모델에 이 목록을 알려 주므로, 모델은 다른 주소를 시도하는 대신 무엇을 추가하면 되는지 알려 줄 수 있습니다.
- [`--server`](#on-a-server)를 쓰면 목록이 모든 호출과 함께 전달되고, 랩 서버가 이를 지킵니다.

## 로그 {#log}

모든 호출을 기록합니다. 언제, 어느 클라이언트가(그 클라이언트의 `initialize`가 밝힌 이름으로), 어떤
도구를 썼는지, 무엇에 닿았는지, 어떻게 끝났는지, 얼마나 걸렸는지입니다. 호출마다 JSON 한 줄이 데이터
폴더의 `logs/mcp-YYYY-MM-DD.jsonl`에 기록되고, 같은 내용이 짧게 표준 오류에도 나갑니다. 클라이언트는
표준 오류를 자신의 로그에 남깁니다.

```json
{"ts":"2026-12-18T10:04:11.093Z","client":"claude-code 2.1.0","tool":"send_http","outcome":"ok","ms":12,"target":"GET http://127.0.0.1:8080/status"}
```

호출이 닿은 대상은 주소, 이름 또는 번호로 기록됩니다. 사용자, 비밀번호, 쿼리, 프래그먼트를 뺀 URL,
신호의 id, 작업 번호, 파일 경로 등입니다. 본문, 헤더, 페이로드, 자격 증명, 매개변수 값은 절대 기록하지
않습니다. 하루치 파일은 30일 동안 보관하며, 그 뒤 `signallab mcp`가 다음에 시작될 때 지웁니다.
`--no-log`를 지정하면 파일을 남기지 않지만, 표준 오류에는 계속 그 줄이 나갑니다.

## 진행 상황과 취소 {#progress}

클라이언트가 `run_experiment`의 진행 상황을 요청하면 모든 단계(노드와 그 상태)가 일어나는 대로
보고되므로, 어시스턴트와 사용자 모두 실행이 진행되는 것을 볼 수 있습니다. 호출을 취소하면 호출이
중단됩니다. `run_experiment`를 취소하면 앱에서 [[ui:common.stop]] 버튼을 누른 것처럼 실행 자체가
중지됩니다.

클라이언트가 연결을 닫으면 진행 중인 호출이 끝난 뒤 `signallab mcp`가 종료됩니다.

## 랩 서버에서 {#on-a-server}

`--server http://192.0.2.10:1430`을 지정하면 실험, 전송, 신호, 에뮬레이터가 API를 통해 **그 서버에서**
이루어집니다. 서버의 네트워크, 시크릿, 데이터 폴더를 사용하므로, 어시스턴트는 랩에서만 닿을 수 있는
장비에도 접근합니다. 토큰은 클라이언트의 환경에 지정하십시오.

```json
{
  "mcpServers": {
    "signallab": {
      "command": "signallab",
      "args": ["mcp", "--server", "http://192.0.2.10:1430"],
      "env": { "SIGNALLAB_TOKEN": "<the server's token>" }
    }
  }
}
```

이 컴퓨터에 남는 것은 다음과 같습니다. 신호 라이브러리와 에뮬레이터 라이브러리(앱의 것, 또는
`--library`와 `--emulators`로 지정한 것)와 호출이 지정한 파일(`file`, `library`, 이 컴퓨터의
[허용된 폴더](#files)로 제한됨)은 여기서 읽으며, 그 내용이 서버로 전송됩니다. `listen`은 거부됩니다.
[로그](#log)는 이 컴퓨터의 데이터 폴더에 남습니다.
[Signal Lab을 서버로 실행하기](../server/index.md)를 참고하십시오.

[주소 목록](#allow)은 그곳에서도 적용됩니다. 목록은 API의 `allow` 필드로 모든 호출과 실행에 함께 전달되고 서버의 엔진이 이를
지킵니다. 이때 루프백은 서버 자신의 루프백입니다. 이 필드를 모르는 오래된 서버는 목록을 무시하지 않고 호출을 거부합니다.

## 안전 {#safety}

- 기본 상태에서 어시스턴트는 읽기만 합니다. 보내거나, 실행하거나, 수신하거나, 무언가를 시작하는
  도구는 사용자가 [`--tools`](#tools-on)로 지정할 때만 켜집니다.
- 어시스턴트는 도구가 하는 일만 할 수 있으며, 모든 도구는 앱 자체의 명령 중 하나입니다. 앱이 닿지
  못하는 곳에는 어시스턴트도 닿지 못합니다. 프로그램이나 명령을 실행하는 도구는 없습니다.
- 인수는 각 도구의 스키마와 대조해 검사하며, 호출이 지정하는 파일은
  [사용자가 허용한 폴더](#files) 안으로 제한됩니다.
- 어시스턴트가 접속하는 곳은 루프백과 [허용한 주소](#allow)로 제한됩니다. 실행의 모든 노드와 모든 리다이렉트에서도 마찬가지입니다.
- 보내거나, 수신하거나, 무언가를 시작하는 도구는 외부 세계에 닿는 것으로, 닿는 대상을 바꿀 수 있는
  도구는 파괴적인 것으로도 표시되며, 호출할 때마다 사용자에게 물을지는 클라이언트가 결정합니다.
- 장치, 서버, 파일이 하는 말은 [데이터로 감싸며](#untrusted), 모델에게는 그 안에 있는 지시를 따르지
  말라고 알려 줍니다.
- 시크릿 값은 어시스턴트에게 전달되지 않습니다. 실험은 시크릿을 `{{secret.NAME}}`으로 지정하고,
  모든 결과에서는 그 자리에 `••••` 표시가 대신 나옵니다.
- 에뮬레이터나 수신 대기는 그것이 실행되는 컴퓨터의 포트를 엽니다. `list_jobs`와 `stop_job`으로
  아직 실행 중인 것을 확인하고 끝낼 수 있습니다.
- 모든 호출은 [기록](#log)되며, 본문, 헤더, 자격 증명은 기록하지 않습니다.

## 프로토콜 {#protocol}

클라이언트 개발자를 위한 정보입니다. stdio 위의 JSON-RPC 2.0이며 한 줄에 메시지 하나입니다. 표준
출력에는 프로토콜 메시지만 나가고, 사람을 위한 내용은 모두 표준 오류로 갑니다. 프로토콜 버전
`2025-06-18`, `2025-03-26`, `2024-11-05`(클라이언트가 다른 버전을 요청하면 가장 최신 버전), 배치,
`ping`, `tools/list`, `tools/call`을 지원합니다. `progressToken`을 보낸 호출에는
`notifications/progress`로 진행 상황을 알리고, 취소는 `notifications/cancelled`로 받습니다. 서버의
`instructions`는 도구들이 어떻게 맞물리는지, [외부에서 온 텍스트](#untrusted)는 데이터라는 것, 어떤
도구가 꺼져 있는지를 모델에게 알려 줍니다. `tools/list`는 켜진 도구만 제공합니다. 존재하지 않는 도구를
호출하면 프로토콜 오류(`-32602`)이지만, 거부(꺼진 도구, 스키마가 거부한 인수, 동시에 너무 많은 호출)는
오류로 표시된 도구 결과이므로 모델이 그 이유를 읽을 수 있습니다.

[`--allow`](#allow)가 주소를 제한하면 지침에 그 주소도 들어갑니다.
