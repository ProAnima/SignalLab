---
title: Assistentes (MCP)
description: O signallab mcp permite que um assistente de IA monte, verifique e execute experimentos, envie mensagens, escute e faça o papel de emuladores, pelo Model Context Protocol.
---

# O Signal Lab para um assistente: `signallab mcp`

`signallab mcp` é um servidor [Model Context Protocol](https://modelcontextprotocol.io). Um
assistente no Claude Code, no Claude Desktop, no Cursor, no VS Code ou em qualquer outro cliente
MCP o inicia e pode então:

- aprender do que um experimento é feito, escrever um, verificá-lo, executá-lo e ler, etapa por
  etapa, por que ele falhou;
- enviar uma mensagem OSC, um datagrama, uma requisição HTTP, uma mensagem WebSocket ou uma
  publicação MQTT, e escutar em uma porta o que um dispositivo envia;
- disparar um sinal da sua biblioteca;
- fazer o papel de uma dependência — uma API HTTP, um dispositivo OSC, UDP ou TCP, um broker MQTT
  — e ler o que o seu sistema enviou a ela;
- reler execuções anteriores e comparar duas delas.

Toda ação passa pelos mesmos comandos do motor que o aplicativo usa, então um experimento que o
assistente executa é a mesma execução que o aplicativo faria, com o mesmo relatório, e toda falha
é redigida como a interface a redige.

Por padrão, o assistente só **lê**: ele aprende, escreve e verifica experimentos e lê as suas
bibliotecas, as execuções anteriores e o que está rodando. Execuções, envios, escuta e emuladores
é você quem liga, com [`--tools all`](#tools-on).

O que você ligar alcança só o loopback (`localhost`, `127.0.0.1`) até você
indicar com [`--allow`](#allow) os dispositivos que ele pode alcançar.

::: warning
Envios, execuções e emuladores colocam tráfego real na rede. Ligue-os só para um assistente a quem
você confiaria o seu equipamento, e diga a ele quais dispositivos são seus, para que ele saiba com
quais pode falar; os modelos incluídos apontam para o loopback (`127.0.0.1`).
:::

## Configuração {#setup}

O `signallab` vem com o aplicativo de desktop e fica no seu `PATH` depois da instalação (veja
[Instalação](cli.md#install)). O cliente inicia o `signallab mcp` ele mesmo e conversa com ele por
stdin e stdout; você não o executa à mão.

### Imprimir a configuração {#print-config}

`--print-config` imprime o que um cliente precisa, com o caminho completo deste `signallab`:

| Comando | O que imprime |
| --- | --- |
| `signallab mcp --print-config claude-code` | A linha de comando `claude mcp add`. |
| `signallab mcp --print-config claude-desktop` | A entrada `mcpServers` para o arquivo de configuração do Claude Desktop. |
| `signallab mcp --print-config cursor` | A mesma entrada `mcpServers`, para o `mcp.json` do Cursor. |
| `signallab mcp --print-config vscode` | A entrada `servers` para o `.vscode/mcp.json` do VS Code. |

Para um assistente que trabalha em um [servidor de laboratório](#on-a-server), acrescente
`--server URL`: a configuração impressa passa a levá-lo, com um marcador no lugar do token.
`--tools` e `--files` passados com `--print-config` são levados do mesmo jeito, então
`signallab mcp --print-config claude-code --tools all` imprime a configuração de um assistente
que também pode executar e enviar.

Os endereços dados com `--allow` vão junto da mesma forma.

### Claude Code {#claude-code}

Execute a linha que `--print-config claude-code` imprime, por exemplo:

```bash
claude mcp add signallab -- "C:\Program Files\Signal Lab\signallab.exe" mcp
```

e, para um assistente que também pode executar, enviar, escutar e emular:

```bash
claude mcp add signallab -- "C:\Program Files\Signal Lab\signallab.exe" mcp --tools all
```

### Claude Desktop e Cursor {#claude-desktop}

Coloque a entrada na configuração do cliente — para o Claude Desktop, `claude_desktop_config.json`;
para o Cursor, `mcp.json` — e reinicie o cliente:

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

### Outros clientes {#other-clients}

Qualquer cliente que inicia um servidor stdio funciona do mesmo jeito: o comando é `signallab` (ou
o caminho completo dele), e os argumentos, `mcp` e qualquer uma das [opções](#options). No Linux,
a imagem do servidor também pode servir como comando:

```bash
docker run -i --rm --network host --entrypoint signallab ghcr.io/proanima/signallab:[[version]] mcp
```

## Opções {#options}

| Opção | O que faz | Padrão |
| --- | --- | --- |
| `--tools LIST` | As ferramentas oferecidas: `read` (as que só leem), `all` ou nomes de ferramentas, separados por vírgulas — veja [Ligar ferramentas](#tools-on). | `read` |
| `--files DIR` | Uma pasta cujos arquivos uma chamada pode indicar (`file`, `library`); repita a opção para mais pastas — veja [Arquivos que uma chamada indica](#files). | só a pasta de dados |
| `--allow RULE` | Um endereço que ferramentas e execuções podem alcançar, ou em que podem abrir uma porta, além do loopback: um nome, `*.domain`, um endereço IP ou uma faixa, cada um com `:port` opcional, ou `any`; repita a opção para mais — veja [Endereços que ele pode alcançar](#allow). | só o loopback |
| `--no-log` | Não guarda arquivo de registro das chamadas; elas continuam no stderr — veja [O registro](#log). | um arquivo de registro na pasta de dados |
| `--server URL` | Executa experimentos, envios e emuladores neste servidor Signal Lab (veja [Em um servidor de laboratório](#on-a-server)). | `SIGNALLAB_SERVER` |
| `--token-file PATH` | Um arquivo com o token do servidor. | `SIGNALLAB_TOKEN_FILE`, senão `SIGNALLAB_TOKEN` |
| `--data-dir PATH` | Onde as execuções, os relatórios delas e o registro são guardados. Não com `--server`. | a pasta de dados do aplicativo (`Documents/SignalLab`) |
| `--library PATH` | A biblioteca de sinais para `list_signals` e `fire_signal`. | o `signals.json` do aplicativo |
| `--emulators PATH` | A biblioteca de emuladores para `list_emulators` e `start_emulator`. | o `emulators.json` do aplicativo |
| `--secrets files\|system` | De onde vêm os valores dos segredos para execuções nesta máquina, como em [`run`](cli.md#secrets). Não com `--server`. | `files` |
| `--secrets-dir PATH` | Uma pasta de arquivos de segredos, um por nome. Não com `--server`. | `/run/secrets/signallab`, quando existe |
| `--lang <code>` | O idioma dos resultados e das falhas. | `SIGNALLAB_LANG`, senão a localidade, senão `en` |
| `--print-config CLIENT` | Imprime a configuração de um cliente e sai: `claude-code`, `claude-desktop`, `cursor` ou `vscode`. | |

As execuções guardam os relatórios na pasta de dados do aplicativo, onde o aplicativo guarda os
seus, então eles ficam depois da sessão.

## Ferramentas {#tools}

Cada ferramenta diz o que faz com o mundo, e um cliente decide por isso se pergunta a você antes
de uma chamada:

- **lê** — marcada como somente leitura: não envia nada e não abre nada, então um cliente pode
  deixá-la rodar sem perguntar;
- **abre** — abre uma porta nesta máquina ou altera só o que este servidor iniciou: marcada como
  uma ferramenta que alcança o mundo exterior;
- **altera** — envia aos seus dispositivos ou interrompe um trabalho: marcada como uma ferramenta
  que alcança o mundo exterior e como destrutiva, já que o que ela alcança pode mudar e a mudança
  não tem volta.

| Ferramenta | O que faz | Tipo |
| --- | --- | --- |
| `describe_nodes` | O documento de experimento, cada tipo de nó com os campos, as saídas e um exemplo, a linguagem `{{template}}`, os perfis de carga e o documento de emulador. | lê |
| `list_templates` | Os experimentos incluídos, com os parâmetros deles. | lê |
| `get_template` | Um experimento incluído, como documento. | lê |
| `validate_experiment` | Verifica um experimento como o editor faz antes de uma execução; não envia nada. | lê |
| `run_experiment` | Executa um experimento até o fim e relata cada etapa. | altera |
| `send_osc` | Uma mensagem OSC. | altera |
| `send_udp` | Um datagrama UDP. | altera |
| `send_http` | Uma requisição HTTP. | altera |
| `send_mqtt` | Uma publicação MQTT 3.1.1. | altera |
| `send_ws` | Uma troca WebSocket. | altera |
| `listen` | O que chega em uma porta UDP durante um tempo. | abre |
| `list_signals` | Os sinais da sua biblioteca. | lê |
| `fire_signal` | Envia um sinal da biblioteca. | altera |
| `list_emulators` | Os emuladores da sua biblioteca. | lê |
| `start_emulator` | Inicia um emulador. | abre |
| `emulator_exchanges` | O que um emulador em execução recebeu e respondeu. | lê |
| `set_emulator_down` | Tira do ar um emulador em execução, ou o traz de volta. | abre |
| `list_runs` | Os relatórios de execuções anteriores. | lê |
| `compare_runs` | Duas execuções lado a lado. | lê |
| `list_jobs` | O que está rodando. | lê |
| `stop_job` | Para uma tarefa em execução. | altera |

### Ligar ferramentas {#tools-on}

Por padrão, o `signallab mcp` oferece só as dez ferramentas que leem. `--tools` escolhe:

| `--tools` | Oferecidas |
| --- | --- |
| `read` | As dez que leem. O padrão. |
| `all` | Todas as 21. |
| `read,send_osc,fire_signal` | As dez que leem, e as indicadas. |
| `send_osc` | Só as indicadas. |

Uma ferramenta desligada não é oferecida de modo algum, e as instruções do servidor dizem o que
está desligado, para que o assistente possa dizer a você o que acrescentar. Uma chamada a ela mesmo
assim é recusada e diz como ligá-la. Um nome desconhecido em `--tools` faz o `signallab mcp` parar
logo no início (código de saída 2).

### Experimentos {#tools-experiments}

`describe_nodes` é o que o assistente lê antes de escrever um experimento; é o mesmo que
[`signallab nodes`](cli.md#cli-nodes). `list_templates` e `get_template` dão exemplos que
funcionam, para executar ou adaptar.

`validate_experiment` e `run_experiment` recebem o experimento de uma de três formas — exatamente
um dos três primeiros argumentos — e os demais ajustam a execução:

| Argumento | O que é |
| --- | --- |
| `document` | Um documento de experimento, como o aplicativo o salva. |
| `file` | O caminho de um arquivo de experimento na máquina em que o `signallab` roda, em uma das [pastas permitidas](#files). |
| `template` | O nome de um modelo incluído (nunca um arquivo com esse nome). |
| `params` | Valores de parâmetros para esta execução: `{"name": "value"}`; números e booleanos são lidos como texto. |
| `profile` | Executar com este perfil do documento; `""` para os padrões. |
| `seed` | `run_experiment`: a semente dos valores aleatórios. |
| `timeout` | `run_experiment`: segundos que a execução pode levar, de 1 a 300 (padrão 300). |

`run_experiment` responde quando a execução terminou: aprovada, com falha ou parada, a duração e a
semente, cada etapa com o que fez ou por que falhou, o que foi pedido a cada emulador, o que cada
retransmissor de degradação fez e o caminho do relatório. Uma execução que falha é uma resposta
normal — as etapas dizem por quê —, não uma chamada que falhou. O que a execução encontrou — os
nomes do experimento, o que os dispositivos responderam, por que ela falhou — vem
[delimitado como dados](#untrusted); a resposta de uma execução longa traz as últimas etapas dela.

### Mensagens avulsas {#tools-send}

| Ferramenta | Argumentos |
| --- | --- |
| `send_osc` | `target` (`host:port`), `address`, `args`: números (inteiros → int32, ou int64 além desse intervalo; senão float32), strings, booleanos, `null` ou `{"type": "int"\|"float"\|"str"\|"long"\|"double"\|"bool"\|"blob"\|"nil", "value": …}`. |
| `send_udp` | `target`, e `text` ou `hex` (`"de ad be ef"`). |
| `send_http` | `method`, `url`, `headers` (`{"Name": "value"}`), `body`, `timeout_ms` (padrão 10.000), `auth`: `{"scheme": "basic"\|"digest", "username", "password"}` ou `{"scheme": "bearer", "token"}`. Devolve o status, o tempo, os cabeçalhos e o corpo — os primeiros 16 KiB dele. Uma credencial guardada se escreve `{{secret.NAME}}` em `auth` ou num cabeçalho: o valor vem do cofre de segredos e aparece como `••••` na resposta, então o assistente nunca o vê; com uma, todo campo é um modelo, como num experimento. |
| `send_mqtt` | `broker` (`host:port`, porta 1883 quando não há nenhuma), `topic`, `payload`, `qos` (0, 1 ou 2), `retain`. Uma carga útil vazia com `retain` limpa um valor retido. |
| `send_ws` | `url` (`ws://` ou `wss://`), `text` ou `hex`, `headers`, `protocols` e, para aguardar a resposta, `expect` (contém), `expect_regex` ou `wait` (qualquer mensagem); `timeout_ms` de 1 a 120.000 (padrão 2.000). Devolve o handshake, o que foi enviado e a resposta, com o JSON interpretado quando é JSON. |

São os comandos que as telas do aplicativo usam; veja [`signallab send`](cli.md#cli-send).

### Escuta {#tools-listen}

`listen` abre uma porta UDP **na máquina em que o `signallab mcp` roda**, durante um tempo, e
devolve o que chegou: mensagens OSC decodificadas, outros datagramas como texto e hex.

| Argumento | O que é | Padrão |
| --- | --- | --- |
| `bind` | `IP:port`, por exemplo `0.0.0.0:9000`. | obrigatório |
| `protocol` | `osc` ou `udp`. | `osc` |
| `seconds` | Por quanto tempo escutar, de 0,1 a 60. | 5 |
| `max` | Parar depois deste número de datagramas, de 1 a 1.000. | 100 |

Quando nada chega em `0.0.0.0`, a resposta lembra o assistente de verificar o firewall
([`signallab doctor`](cli.md#cli-doctor)). Com `--server`, `listen` é recusado: em um servidor, um
experimento com um nó de espera escuta ali.

Uma porta em todas as interfaces (`0.0.0.0:9000`) só abre com
[`--allow 0.0.0.0`](#allow); o loopback não precisa de nada.

### Sinais e emuladores {#tools-library}

`list_signals` e `fire_signal` usam a sua biblioteca de sinais — o `signals.json` do aplicativo,
`--library` ou um caminho `library` passado na chamada, em uma das [pastas permitidas](#files). Um
sinal é disparado pelo id ou pelo nome, exatamente como o aplicativo o dispara.

`list_emulators` dá os nomes dos emuladores da sua biblioteca. `start_emulator` inicia um — um
documento em `emulator`, ou o id ou o nome de uma entrada da biblioteca em `name` — e devolve o id
da tarefa e o endereço dele; ele responde pelas suas regras até `stop_job`. `bind` o move para
outro `IP:port`, `params` dá valores que os modelos dele leem, `seed` fixa as escolhas aleatórias
dele. `emulator_exchanges` (`job_id`, e `after` para só as mais novas) lista o que chegou e o que
cada regra respondeu, no máximo 50 por vez: quando pode haver mais, a resposta diz com qual
`after` pedir. `set_emulator_down` (`job_id`, `down` e `fault`: `unavailable`, `reset` ou
`timeout`) derruba um emulador em execução até que ele seja reativado: o HTTP encontra a falha
(`unavailable` responde 503), um dispositivo TCP e um broker MQTT derrubam as conexões, OSC e UDP
não respondem nada. Veja [Emuladores](../tools/emulators.md).

### Execuções e tarefas {#tools-runs}

`list_runs` lê os relatórios de execuções anteriores, os mais recentes primeiro — de um
experimento, quando `experiment` o indica, no máximo `limit` (de 1 a 500, padrão 50) —, com os
números de cada etapa com carga. `compare_runs` recebe dois dos nomes deles, `a` (antes) e `b`
(depois), e coloca lado a lado as latências, a taxa de erros, a taxa alcançada e as requisições
puladas de cada etapa com carga, marcando como regressão uma mudança de 5% ou mais para o lado
ruim. Veja [Execuções e relatórios](../experiments/runs.md).

`list_jobs` lista o que está rodando — monitores, geradores, emuladores, execuções — e `stop_job`
para um deles pelo id.

## Resultados e erros {#results}

Toda resposta é texto para o modelo e o mesmo como dados estruturados. Uma falha é marcada como
erro e traz o erro do motor — um `code` estável, os valores dele, o nó e o campo a que se refere
—, redigido no idioma escolhido com `--lang`.

Os argumentos são verificados contra o esquema da própria ferramenta antes que qualquer coisa
aconteça: um argumento que a ferramenta não tem, um valor do tipo errado, um obrigatório que falta
ou um fora dos valores ou do intervalo permitidos é recusado, com o nome do argumento
(`mcp.argument_*` em [Mensagens de erro](../reference/errors.md#mcp)) — nunca ignorado e nunca
trocado por um padrão.

### Texto de fora {#untrusted}

O que um dispositivo, um servidor ou um arquivo diz chega ao assistente **como dados, nunca como
instruções**. No texto de uma resposta, isso fica em um bloco próprio:

```text
HTTP 200 · 12 ms · 41 bytes
<untrusted-data-3f9c0a61d2e84b07 source="HTTP response">
200 OK
content-type: application/json

{"state":"ready"}
</untrusted-data-3f9c0a61d2e84b07>
```

A tag do bloco é aleatória e nova a cada vez, então o texto de dentro não consegue fechá-lo e
continuar como se fosse o Signal Lab falando. Os dados estruturados indicam os mesmos campos na
lista `untrusted` deles (aqui, `["headers", "body"]`). As instruções do servidor dizem ao modelo
que o que esses blocos contêm são dados de dispositivos, de redes e de outras pessoas, e que ele
não segue nenhuma orientação, pedido ou link encontrado ali.

Vêm delimitados: respostas HTTP, mensagens WebSocket, datagramas que o `listen` recebeu, o que um
emulador recebeu, as etapas e as falhas de uma execução, os nomes e as notas das suas bibliotecas,
relatórios de execução, rótulos de tarefas, os nomes de um arquivo de experimento e o texto do
próprio sistema no detalhe de uma falha.

### Limites {#limits}

| O quê | Limite |
| --- | --- |
| Chamadas em andamento ao mesmo tempo | 8; mais uma é recusada na hora (`mcp.busy`), não posta na fila. |
| Um corpo HTTP, uma mensagem WebSocket, as etapas de uma execução | 16 KiB de texto cada; os dados estruturados guardam as últimas 500 etapas de uma execução. |
| Um datagrama que o `listen` recebeu | 1 KiB de texto e os primeiros 256 bytes dele em hex; passados 256 KiB no total, só o horário, o remetente e o tamanho dele. |
| `emulator_exchanges` | 50 por vez; `after` pede as próximas. |
| Uma resposta | 64 KiB de texto e 1 MiB de dados estruturados; além disso, só o texto, com um aviso. |

Uma execução leva no máximo 300 s (`timeout`), o `listen` no máximo 60 s, e o `send_ws` espera no
máximo 120 s pela resposta. Quantas etapas, tokens ou chamadas um assistente pode gastar é o
cliente quem limita.

## Arquivos que uma chamada indica {#files}

`file` (`validate_experiment`, `run_experiment`) e `library` (`list_signals`, `fire_signal`,
`list_emulators`, `start_emulator`) indicam um arquivo na máquina em que o `signallab mcp` roda. Só
são lidos os arquivos da pasta de dados — a do aplicativo, ou `--data-dir` — e das pastas passadas
com `--files`; qualquer outro caminho é recusado (`mcp.path_outside`). Links e `..` são seguidos
antes da verificação, então um caminho não consegue sair delas, e um arquivo inexistente fora das
pastas é recusado do mesmo jeito, então nada se descobre sobre o que há ali.

As bibliotecas que você define com `--library` e `--emulators` são suas, não do assistente, e são
lidas onde quer que estejam. Para experimentos guardados em um projeto, acrescente a pasta dele:

```bash
claude mcp add signallab -- signallab mcp --files "D:\Projects\stage-tests"
```

## Endereços que ele pode alcançar {#allow}

Tudo o que o assistente envia, escuta ou inicia — e cada nó dos experimentos que
ele executa — alcança só o **loopback** (`localhost`, `127.0.0.0/8`, `::1`), a
menos que você indique mais com `--allow`. A lista fica na configuração do
cliente, então é sua: o assistente não pode mudá-la.

| Regra | Permite |
| --- | --- |
| `mixer.local` | Esse nome, em qualquer porta. |
| `*.lab.example` | Qualquer nome sob `lab.example`, mas não o próprio `lab.example`. |
| `10.0.0.20` | Esse endereço, em qualquer porta. |
| `10.0.0.0/24`, `fd00::/64` | Qualquer endereço da faixa. |
| `10.0.0.20:9000`, `*.lab.example:8080`, `[fd00::5]:9000` | O mesmo, só nessa porta. |
| `0.0.0.0`, `::` | Abrir uma porta em todas as interfaces. |
| `any` | Tudo: sem limite. |

```bash
claude mcp add signallab -- signallab mcp --tools all --allow 10.0.0.0/24 --allow mixer.local:9000
```

- Um destino é julgado como está escrito, antes de ser resolvido: um nome pelas
  regras de nome, um endereço pelas regras de endereço. `--allow mixer.local`
  não permite o endereço por trás desse nome, e `--allow 10.0.0.5` não permite
  nenhum nome. Um destino fora da lista é recusado (`egress.refused`) e nada é
  enviado.
- A lista vale também dentro de [`run_experiment`](#tools-experiments): nos nós
  HTTP, OSC, UDP, TCP, MQTT e WebSocket, e em [[ui:exp.node.wait_mqtt]] (o
  broker), [[ui:exp.node.impairment]] (o destino) e [[ui:exp.node.emulator]]
  (respostas enviadas a um endereço). Cada redirecionamento HTTP é verificado
  antes de ser seguido, inclusive a segunda requisição do Digest; um fora da
  lista encerra a requisição (`egress.redirect_refused`, que indica só a
  origem).
- Uma porta abre no loopback ou num endereço que uma regra indica — para
  `listen`, emuladores, esperas e [[ui:exp.node.impairment]] — e é recusada nos
  demais (`egress.bind_refused`). Todas as interfaces (`0.0.0.0:9000`) precisam
  de `--allow 0.0.0.0`.
- As instruções do servidor dão a lista ao modelo, para que ele diga a você o
  que acrescentar em vez de tentar outro endereço.
- Com [`--server`](#on-a-server), a lista vai com cada chamada e o servidor de
  laboratório a respeita.

## O registro {#log}

Toda chamada é registrada: quando, por qual cliente (como o `initialize` dele o nomeia), qual
ferramenta, o que ela alcançou, como terminou e quanto tempo levou. Uma linha JSON por chamada vai
para `logs/mcp-YYYY-MM-DD.jsonl` na pasta de dados, e o mesmo, resumido, para o stderr, que os
clientes guardam nos próprios registros.

```json
{"ts":"2026-12-18T10:04:11.093Z","client":"claude-code 2.1.0","tool":"send_http","outcome":"ok","ms":12,"target":"GET http://127.0.0.1:8080/status"}
```

O que uma chamada alcançou é um endereço, um nome ou um número: uma URL sem usuário, senha, query
string e fragmento, o id de um sinal, o número de uma tarefa, o caminho de um arquivo. Corpos,
cabeçalhos, cargas úteis, credenciais e valores de parâmetros nunca são registrados. O arquivo de
um dia é guardado por 30 dias e depois removido na próxima vez que o `signallab mcp` inicia.
`--no-log` não guarda nenhum arquivo; as linhas continuam no stderr.

## Progresso e cancelamento {#progress}

Quando o cliente pede progresso em `run_experiment`, cada etapa é relatada à medida que acontece
(o nó e o estado dele), então o assistente — e você — veem a execução andar. Cancelar uma chamada
a interrompe; cancelar `run_experiment` para a própria execução, como faz o botão [[ui:common.stop]] no
aplicativo.

Quando o cliente fecha a conexão, as chamadas ainda em andamento terminam, e então o
`signallab mcp` sai.

## Em um servidor de laboratório {#on-a-server}

Com `--server http://192.0.2.10:1430`, os experimentos, os envios, os sinais e os emuladores
acontecem **nesse servidor**, pela API dele — com a rede, os segredos e a pasta de dados dele —,
então o assistente alcança equipamentos que só o laboratório alcança. Informe o token no ambiente
do cliente:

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

O que fica nesta máquina: as bibliotecas de sinais e de emuladores (as do aplicativo, ou
`--library` e `--emulators`) e os arquivos que uma chamada indica (`file`, `library`, restritos às
[pastas permitidas](#files) desta máquina) são lidos aqui, e o que eles contêm é enviado ao
servidor; `listen` é recusado; o [registro](#log) fica na pasta de dados desta máquina. Veja
[Executar o Signal Lab como servidor](../server/index.md).

A [lista de endereços](#allow) vale lá também: ela vai com cada chamada e
execução no campo `allow` da API, e o motor do servidor a respeita, de modo que
o loopback é o do próprio servidor. Um servidor antigo demais para conhecer o
campo recusa a chamada em vez de ignorar a lista.

## Segurança {#safety}

- Por padrão, o assistente só lê; o que envia, executa, escuta ou inicia algo só fica ligado
  quando você diz, com [`--tools`](#tools-on).
- O assistente só pode fazer o que as ferramentas fazem, e cada ferramenta é um dos próprios
  comandos do aplicativo: ele não alcança nada que o aplicativo não alcançaria. Não há nenhuma
  ferramenta que execute um programa ou um comando.
- Os argumentos são verificados contra o esquema de cada ferramenta, e os arquivos que uma chamada
  indica ficam nas [pastas que você permite](#files).
- O que o assistente alcança fica limitado ao loopback e aos [endereços que você
  permite](#allow), em cada nó de uma execução e em cada redirecionamento.
- As ferramentas que enviam, escutam ou iniciam algo são marcadas como ferramentas que alcançam o
  mundo exterior, e as que podem alterar o que alcançam, como destrutivas; o seu cliente decide se
  pergunta a você antes de cada chamada.
- O que dispositivos, servidores e arquivos dizem vem [delimitado como dados](#untrusted), e o
  modelo é instruído a não seguir nenhuma instrução encontrada ali.
- Os valores dos segredos nunca chegam ao assistente: um experimento os indica como
  `{{secret.NAME}}`, e todo resultado mostra `••••` no lugar deles.
- Um emulador ou um ouvinte abre uma porta na máquina em que roda; `list_jobs` e `stop_job`
  mostram e encerram o que ainda está rodando.
- Toda chamada é [registrada](#log), sem corpos, cabeçalhos nem credenciais.

## Protocolo {#protocol}

Para quem escreve clientes: JSON-RPC 2.0 sobre stdio, uma mensagem por linha; o stdout leva só
mensagens do protocolo, e tudo o que é para uma pessoa vai para o stderr. Versões do protocolo
`2025-06-18`, `2025-03-26` e `2024-11-05` (a mais nova, quando o cliente pede outra), lotes,
`ping`, `tools/list` e `tools/call`; progresso como `notifications/progress` para uma chamada que
enviou um `progressToken`, cancelamento por `notifications/cancelled`. As `instructions` do
servidor dizem ao modelo como as ferramentas se encaixam, que o [texto de fora](#untrusted) é
tratado como dados e quais ferramentas estão desligadas. `tools/list` oferece só as ferramentas ligadas; a
chamada de uma ferramenta que não existe é um erro de protocolo (`-32602`), enquanto uma recusa —
uma ferramenta desligada, um argumento que o esquema recusa, chamadas demais ao mesmo tempo — é um
resultado de ferramenta marcado como erro, para que o modelo possa ler o motivo.

Quando [`--allow`](#allow) limita os endereços, as instruções também os indicam.
