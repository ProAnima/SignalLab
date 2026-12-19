---
title: API セキュリティチェック
description: テストが許されている API が、本来どう振る舞うべきかを、実験のノードと 3 つのスターターテンプレートで確かめます。ロール別のアクセス、レスポンスが露出するもの、レート制限、サーバーサイドリクエストフォージェリ、セキュリティヘッダーを扱います。
---

# API セキュリティチェック

実験は、ほかのものと同じように API のセキュリティも確かめられます。リクエストを送り、返ってきたものを判定するのです。Signal Lab は弱点を探しに行きません。スキャナーではないからです。API が誰に対して何をすべきかをあなたが決め、実行のたびに、エディターでも、コマンドラインでも、CI でも、そのとおりになっていることを確かめます。

::: warning
チェックするのは、自分が所有している、またはテストが許されている API だけにしてください。スターターテンプレートはループバックを指しています。パラメーターは自分のテスト環境に変え、他人のホストには決して向けないでください。
:::

## 各チェックで見つかるもの {#map}

| 見つけたいもの | 使うもの | OWASP API Security Top 10 (2023) |
| --- | --- | --- |
| あるユーザーが別のユーザーのオブジェクトや、別のロール向けの機能に届いてしまう | [[ui:exp.templateAccess]]（マトリクスで実行） | API1 Broken Object Level Authorization, API5 Broken Function Level Authorization |
| レスポンスが本来含めないフィールドを持つ、またはクライアントが設定すべきでないフィールドを返す | `"additionalProperties": false` を付けた [[ui:exp.node.assert_schema]] | API3 Broken Object Property Level Authorization |
| クライアントが呼び出せる速さに上限がない | [[ui:exp.templateRateLimit]]（負荷をかけ、そのあと 429 と `Retry-After` をチェック） | API4 Unrestricted Resource Consumption |
| サーバーが渡された URL を取得してしまう | [[ui:exp.templateSsrf]]（何も聞こえてはならない待機） | API7 Server Side Request Forgery |
| HSTS、nosniff、CSP の欠落、認証情報付きですべてのオリジンを信頼する CORS、フラグのない Cookie | [[ui:exp.node.assert_security]] | API8 Security Misconfiguration |

テンプレートは [[ui:exp.templates]] で開くか、名前で実行します。
`signallab run ssrf-canary`。

## ロール別のアクセス {#access}

[[ui:exp.templateAccess]] は、同じリクエストを、管理者として、一般ユーザーとして、認証情報なしで、3 つ同時に送り、各ステータスをそのロールが得るべきものと比べます。トークンはシークレット（`{{secret.ADMIN_TOKEN}}` と `{{secret.USER_TOKEN}}`）なので、ステップにも、レポートにも、インスペクターにも現れません（[データとテンプレート](data.md#secrets)）。

| パラメーター | 内容 | 既定値 |
| --- | --- | --- |
| `api` | API のベース URL | `http://127.0.0.1:8080` |
| `path` | リクエストのパス | `/users/1/orders` |
| `admin`、`user`、`guest` | 各ロールが得るべきステータス | `200`、`200`、`401` |

1 回の実行でチェックするのは 1 つのパスです。多くをチェックするのがマトリクスで、オブジェクトまたは機能ごとに 1 行を書き、各ロールが得るべきステータスを添えます。別のユーザーのオブジェクトは、そのユーザーには拒否されるべきです（オブジェクトレベル）。管理者の機能は、それ以外の全員に拒否されるべきです（機能レベル）。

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

各行は独立した実行で、サマリーと JUnit レポートでは、その値で名前が付きます。[実行のマトリクス](../automation/cli.md#matrix)を参照してください。

## レスポンスが露出するもの {#schema}

[[ui:exp.node.http]] リクエストのあとに [[ui:exp.node.assert_schema]] ノードを置くと、レスポンスの JSON を、API が返すべきものを記したスキーマに照らして調べます。返してよいフィールドを書き、すべてのオブジェクトに `"additionalProperties": false` を付けます。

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

`password_hash` や `is_admin` を含むレスポンスは失敗し、判定は各フィールドを JSON ポインターで示します。`/password_hash`、`/owner/email` のようにです。マスアサインメントを調べるには、クライアントが設定すべきでないフィールド（リクエストボディの `"is_admin": true` など）を送り、応答がそれを受け入れていないことを確かめます。[JSON Schema](nodes.md#node-assert_schema) を参照してください。

## レート制限 {#rate-limit}

[[ui:exp.templateRateLimit]] は、[負荷](load.md)のもとで、1 秒間に 20 リクエスト、同時 4 件のバーストを 1 秒間、5 件だけを許すエミュレートされた API に送ります。しきい値は `error_rate > 0` で、バーストは拒否に出会わなければなりません。そのあとのもう 1 件のリクエストは、少なくとも 1 秒の `Retry-After` を伴う 429 を得なければなりません。

実際の制限をチェックするには、`api` を自分のサービスに向けてエミュレーターを取り除き、制限がかかるはずになるまでレートと継続時間を上げます。ステップが成功するかどうかは負荷のしきい値で決まります。[負荷テスト](load.md#thresholds)を参照してください。

## サーバーサイドリクエストフォージェリ {#canary}

[[ui:exp.templateSsrf]] は、API に URL を取得させます。`POST {{api}}/fetch` に `{"url": "{{canary}}/latest/meta-data/"}` を付けて送り、その URL は、クラウドのメタデータの代わりになる、ループバック上のエミュレートされた内部サービスです。同じアドレスの [[ui:exp.node.wait_http]] はリクエストが来ないことを期待します。API がその URL を取得してしまうと、待機がそのリクエストを捕まえて実行が失敗し、メソッド、パス、送信元が示されます。

| パラメーター | 内容 | 既定値 |
| --- | --- | --- |
| `api` | URL を受け取る API | `http://127.0.0.1:8080` |
| `canary` | 待機とエミュレーターが待ち受けるアドレス | `http://127.0.0.1:18199` |

リクエストは、自分の API が URL を受け取るもの（ダウンロードするアバター、呼び出す Webhook、インポートするドキュメントなど）に変えてください。同じカナリアは、注入されたコールバックも捕まえます。テスト対象のシステムに、絶対に呼び出してはならない場所でカナリアのアドレスを渡します。[カナリア](nodes.md#canary)を参照してください。

## セキュリティヘッダー {#headers}

リクエストのあとの [[ui:exp.node.assert_security]] ノードは、HSTS、nosniff、CSP、CORS、Cookie のフラグを判定し、ルールごとに独立した判定を下します。CORS を試すには、その前のリクエストに外部のオリジンを付けます。

1. [[ui:exp.node.http]] ノードに、ヘッダー `Origin` を `https://attacker.example` として追加します。
2. その後ろに [[ui:exp.node.assert_security]] を追加します。
3. 実行します。そのオリジンに対して `Access-Control-Allow-Origin: https://attacker.example` と `Access-Control-Allow-Credentials: true` で答える API は、このルールで失敗します。

当てはまらないルール（http 上の HSTS、`Origin` のない CORS、Cookie が設定されていないときの Cookie）は該当なしとなり、ステップを失敗させません。[セキュリティヘッダー](nodes.md#node-assert_security)を参照してください。

## 結果 {#results}

どのチェックも、ほかと同じステップです。実行を成功または失敗させ、タイムラインに表示され、実行レポートに残ります。スキーマまたはセキュリティのチェックは、判定（ルール、状態、理由、読み取った値）もステップに保ち、レポートにも `signallab run --json` の JSON にも入ります。コマンドラインと JUnit レポートは、判定ごとに 1 行を挙げます。[`run_experiment`](../automation/mcp.md#tools-experiments) がアシスタントに返す答えも同じです。実行後にノードを選ぶと、[[ui:exp.verdicts]] の下に表示されます。
