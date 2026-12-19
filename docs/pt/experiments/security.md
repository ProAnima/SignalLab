---
title: Verificações de segurança de API
description: Verifique uma API que você tem permissão para testar contra o que ela deveria fazer — acesso por perfil, o que uma resposta expõe, limites de taxa, server-side request forgery e cabeçalhos de segurança — com nós de experimento e três modelos iniciais.
---

# Verificações de segurança de API

Um experimento pode verificar a segurança de uma API como verifica qualquer outra coisa: envia as
requisições e depois julga o que voltou. O Signal Lab não sai procurando falhas — ele não é um
scanner. Você diz o que a API deve fazer para quem, e uma execução prova que ela faz, sempre, no
editor, na linha de comando ou no CI.

::: warning
Verifique apenas APIs que você possui ou tem permissão para testar. Os modelos iniciais apontam
para o loopback; troque os parâmetros deles pelo seu próprio ambiente de teste, nunca pelo host de
outra pessoa.
:::

## O que cada verificação pega {#map}

| Para pegar | Use | OWASP API Security Top 10 (2023) |
| --- | --- | --- |
| Um usuário alcançando objetos de outro usuário, ou uma função destinada a outro perfil | [[ui:exp.templateAccess]], executado com uma matriz | API1 Broken Object Level Authorization, API5 Broken Function Level Authorization |
| Uma resposta com campos que não deveria ter, ou que repete campos que o cliente não deveria definir | [[ui:exp.node.assert_schema]] com `"additionalProperties": false` | API3 Broken Object Property Level Authorization |
| Nenhum limite para a velocidade com que um cliente pode chamar | [[ui:exp.templateRateLimit]] — uma carga, depois uma verificação de 429 e `Retry-After` | API4 Unrestricted Resource Consumption |
| O servidor buscando uma URL que lhe foi entregue | [[ui:exp.templateSsrf]] — uma espera que não deve ouvir nada | API7 Server Side Request Forgery |
| HSTS, nosniff ou CSP ausentes, CORS que confia em qualquer origem com credenciais, cookies sem os atributos | [[ui:exp.node.assert_security]] | API8 Security Misconfiguration |

Abra os modelos em [[ui:exp.templates]], ou execute-os pelo nome:
`signallab run ssrf-canary`.

## Acesso por perfil {#access}

[[ui:exp.templateAccess]] envia a mesma requisição três vezes ao mesmo tempo — como administrador,
como usuário comum e sem credenciais — e compara cada status com o que aquele perfil deveria
receber. Os tokens são segredos, `{{secret.ADMIN_TOKEN}}` e `{{secret.USER_TOKEN}}`, então nunca
aparecem em uma etapa, em um relatório nem no Inspetor ([Dados e modelos](data.md#secrets)).

| Parâmetro | O quê | Padrão |
| --- | --- | --- |
| `api` | A URL base da API | `http://127.0.0.1:8080` |
| `path` | O caminho da requisição | `/users/1/orders` |
| `admin`, `user`, `guest` | O status que cada perfil deve receber | `200`, `200`, `401` |

Uma execução verifica um caminho. Uma matriz verifica muitos: uma linha por objeto ou função, com o
status que cada perfil deve receber. O objeto de outro usuário deve ser recusado ao usuário (nível
de objeto); uma função de administrador deve ser recusada a todos os demais (nível de função).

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

Cada linha é uma execução própria, nomeada pelos seus valores no resumo e no relatório JUnit. Veja
[Uma matriz de execuções](../automation/cli.md#matrix).

## O que uma resposta expõe {#schema}

Um nó [[ui:exp.node.assert_schema]] depois de uma requisição [[ui:exp.node.http]] verifica o JSON da
resposta contra um schema do que a API deveria devolver. Escreva os campos que ela pode devolver, e
`"additionalProperties": false` em cada objeto:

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

Uma resposta com `password_hash` ou `is_admin` falha, e os vereditos apontam cada campo pelo seu
JSON pointer: `/password_hash`, `/owner/email`. Para procurar mass assignment, envie um campo que o
cliente não deveria definir — `"is_admin": true` no corpo de uma requisição — e verifique que a
resposta não o aceita. Veja [JSON schema](nodes.md#node-assert_schema).

## Limites de taxa {#rate-limit}

[[ui:exp.templateRateLimit]] envia uma rajada sob [carga](load.md) — 20 requisições por segundo
durante um segundo, 4 ao mesmo tempo — contra uma API emulada que aceita cinco, com o limiar
`error_rate > 0`: a rajada precisa encontrar recusas. Mais uma requisição então deve receber 429,
com um `Retry-After` de pelo menos um segundo.

Aponte `api` para o seu próprio serviço e remova o emulador para verificar o limite real; aumente a
taxa e a duração até o ponto em que o limite deveria valer. Os limiares de uma carga decidem se a
etapa é aprovada; veja [Teste de carga](load.md#thresholds).

## Server-side request forgery {#canary}

[[ui:exp.templateSsrf]] pede a uma API que busque uma URL — `POST {{api}}/fetch` com
`{"url": "{{canary}}/latest/meta-data/"}` — em que a URL é um serviço interno emulado no loopback,
fazendo o papel dos metadados de uma nuvem. Um [[ui:exp.node.wait_http]] no mesmo endereço não espera
nenhuma requisição: se a API chegar a buscar a URL, a espera pega a requisição e a execução falha,
dizendo o método, o caminho e quem a enviou.

| Parâmetro | O quê | Padrão |
| --- | --- | --- |
| `api` | A API que recebe uma URL | `http://127.0.0.1:8080` |
| `canary` | O endereço em que a espera e o emulador escutam | `http://127.0.0.1:18199` |

Troque a requisição por aquela em que a sua API recebe uma URL — um avatar a baixar, um webhook a
chamar, um documento a importar. O mesmo canário pega um callback injetado: entregue ao sistema
sob teste o endereço do canário em qualquer lugar que ele nunca deveria chamar. Veja
[Um canário](nodes.md#canary).

## Cabeçalhos de segurança {#headers}

Um nó [[ui:exp.node.assert_security]] depois de uma requisição julga HSTS, nosniff, CSP, CORS e os
atributos dos cookies, cada regra com um veredito próprio. Para testar o CORS, ponha uma origem
estranha na requisição anterior:

1. No nó [[ui:exp.node.http]], adicione o cabeçalho `Origin` com `https://attacker.example`.
2. Depois dele, adicione [[ui:exp.node.assert_security]].
3. Execute. Uma API que responde a essa origem com
   `Access-Control-Allow-Origin: https://attacker.example` e
   `Access-Control-Allow-Credentials: true` reprova a regra.

Uma regra que não se aplica — HSTS sobre http simples, CORS sem `Origin`, cookies quando nenhum é
definido — fica como não aplicável e não reprova a etapa. Veja
[Cabeçalhos de segurança](nodes.md#node-assert_security).

## Resultados {#results}

Toda verificação é uma etapa como as outras: aprova ou reprova a execução, a linha do tempo a
mostra e o relatório da execução a guarda. Uma verificação de schema ou de segurança também guarda
os seus vereditos — regra, estado, motivo e os valores que leu — na sua etapa, no relatório e no
JSON de `signallab run --json`; a linha de comando e o relatório JUnit listam uma linha por
veredito, assim como a resposta de [`run_experiment`](../automation/mcp.md#tools-experiments) a um assistente. Depois de uma execução, selecione o nó para vê-los em [[ui:exp.verdicts]].
