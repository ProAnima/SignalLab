---
title: API 安全检查
description: 用实验节点和三个起步模板，检查一个你有权测试的 API 是否做到了它应该做的——按角色的访问、响应暴露了什么、速率限制、服务端请求伪造和安全标头。
---

# API 安全检查

实验可以像检查其他任何东西一样检查 API 的安全：发出请求，然后评判返回的内容。
Signal Lab 不会去寻找弱点——它不是扫描器。由你说明这个 API 应该对谁做什么，
而每一次运行——在编辑器中、在命令行上或在 CI 里——都会证明它确实做到了。

::: warning
只检查你拥有或被允许测试的 API。起步模板指向环回地址；请把它们的参数改成你自己的
测试环境，绝不要改成别人的主机。
:::

## 每项检查能发现什么 {#map}

| 要发现 | 使用 | OWASP API Security Top 10 (2023) |
| --- | --- | --- |
| 一个用户访问了另一个用户的对象，或访问了本该属于另一个角色的功能 | [[ui:exp.templateAccess]]，配合矩阵运行 | API1 Broken Object Level Authorization, API5 Broken Function Level Authorization |
| 响应携带了不该有的字段，或回显了客户端不该设置的字段 | 带 `"additionalProperties": false` 的 [[ui:exp.node.assert_schema]] | API3 Broken Object Property Level Authorization |
| 对客户端调用的速度没有限制 | [[ui:exp.templateRateLimit]]——先施加负载，再检查 429 和 `Retry-After` | API4 Unrestricted Resource Consumption |
| 服务器去获取了交给它的 URL | [[ui:exp.templateSsrf]]——一个必须什么都听不到的等待 | API7 Server Side Request Forgery |
| 缺少 HSTS、nosniff 或 CSP，CORS 信任任何带凭据的来源，cookie 缺少标志 | [[ui:exp.node.assert_security]] | API8 Security Misconfiguration |

在 [[ui:exp.templates]] 下打开这些模板，或按名称运行：
`signallab run ssrf-canary`。

## 按角色的访问 {#access}

[[ui:exp.templateAccess]] 同时发出同一个请求三次——以管理员身份、以普通用户身份、
不带凭据——并把每个状态与该角色应得的状态比较。令牌是机密，
`{{secret.ADMIN_TOKEN}}` 和 `{{secret.USER_TOKEN}}`，因此它们绝不会出现在步骤、
报告或检查器中（[数据和模板](data.md#secrets)）。

| 参数 | 内容 | 默认值 |
| --- | --- | --- |
| `api` | API 的基础 URL | `http://127.0.0.1:8080` |
| `path` | 请求的路径 | `/users/1/orders` |
| `admin`、`user`、`guest` | 每个角色应得的状态 | `200`、`200`、`401` |

一次运行检查一个路径。矩阵则能检查许多：每个对象或功能一行，写上每个角色应得的
状态。另一个用户的对象应当拒绝该用户（对象级）；管理员的功能应当拒绝其他所有人
（功能级）。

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

每一行都是一次独立的运行，在摘要和 JUnit 报告中以它的值命名。参见
[一组运行的矩阵](../automation/cli.md#matrix)。

## 响应暴露了什么 {#schema}

在 [[ui:exp.node.http]] 请求之后放一个 [[ui:exp.node.assert_schema]] 节点，按一份
描述 API 应当返回什么的模式来检查响应的 JSON。写下它可以返回的字段，并在每个
对象上写 `"additionalProperties": false`：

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

带有 `password_hash` 或 `is_admin` 的响应会失败，判定会用 JSON 指针指出每个字段：
`/password_hash`、`/owner/email`。要查找批量赋值，就发送一个客户端不该设置的字段
——请求正文里的 `"is_admin": true`——再检查应答没有接受它。参见
[JSON Schema](nodes.md#node-assert_schema)。

## 速率限制 {#rate-limit}

[[ui:exp.templateRateLimit]] 在[负载](load.md)下发出一次突发——每秒 20 个请求，持续
一秒，同时 4 个——对象是一个只允许五个请求的模拟 API，阈值为 `error_rate > 0`：
这次突发必须遭到拒绝。随后再发一个请求，必须得到 429，并带有至少一秒的
`Retry-After`。

把 `api` 指向你自己的服务并移除模拟器，就能检查真实的限制；把速率和时长提高到
限制应当生效为止。负载的阈值决定该步骤是否通过；参见[负载测试](load.md#thresholds)。

## 服务端请求伪造 {#canary}

[[ui:exp.templateSsrf]] 让一个 API 去获取一个 URL——`POST {{api}}/fetch`，带
`{"url": "{{canary}}/latest/meta-data/"}`——这个 URL 是环回地址上一个模拟的内部
服务，代替云的元数据。同一地址上的一个 [[ui:exp.node.wait_http]] 期望没有请求：
如果 API 真的去获取了这个 URL，等待就会捕获该请求，运行失败，并指出方法、路径
和发送者。

| 参数 | 内容 | 默认值 |
| --- | --- | --- |
| `api` | 接受 URL 的 API | `http://127.0.0.1:8080` |
| `canary` | 等待和模拟器监听的地址 | `http://127.0.0.1:18199` |

把请求改成你的 API 接受 URL 的那一个——要下载的头像、要调用的 webhook、要导入的
文档。同一个金丝雀也能捕获被注入的回调：把金丝雀的地址交给被测系统，放在任何它
绝不该调用的地方。参见[金丝雀](nodes.md#canary)。

## 安全标头 {#headers}

请求之后的 [[ui:exp.node.assert_security]] 节点评判 HSTS、nosniff、CSP、CORS 和
cookie 标志，每条规则各有一条判定。要试探 CORS，就在它之前的请求上放一个外来
来源：

1. 在 [[ui:exp.node.http]] 节点上，添加标头 `Origin`，值为
   `https://attacker.example`。
2. 在它之后，添加 [[ui:exp.node.assert_security]]。
3. 运行。如果 API 以 `Access-Control-Allow-Origin: https://attacker.example` 和
   `Access-Control-Allow-Credentials: true` 回答该来源，这条规则就会失败。

不适用的规则——http 上的 HSTS、没有 `Origin` 的 CORS、没有设置 cookie 时的
cookie——会被标为不适用，并不会使步骤失败。参见
[安全标头](nodes.md#node-assert_security)。

## 结果 {#results}

每项检查都是与其他步骤一样的步骤：它使运行通过或失败，时间线会显示它，运行报告会
保留它。模式或安全检查还会在其步骤上保留它的判定——规则、状态、原因和它读取到
的值——在报告中，也在 `signallab run --json` 的 JSON 中；命令行和 JUnit 报告每条
判定列一行，[`run_experiment`](../automation/mcp.md#tools-experiments) 给助手的回答也是如此。运行之后，选中该节点，即可在 [[ui:exp.verdicts]] 下看到它们。
