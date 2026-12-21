---
title: Asistentes (MCP)
description: signallab mcp permite a un asistente de IA construir, comprobar y ejecutar experimentos, enviar mensajes, escuchar y hacer de emulador, mediante el Model Context Protocol.
---

# Signal Lab para un asistente: `signallab mcp`

`signallab mcp` es un servidor del [Model Context Protocol](https://modelcontextprotocol.io). Un
asistente en Claude Code, Claude Desktop, Cursor, VS Code o cualquier otro cliente MCP lo inicia y
a partir de ahí puede:

- saber de qué se compone un experimento, escribir uno, comprobarlo, ejecutarlo y leer, paso a
  paso, por qué falló;
- enviar un mensaje OSC, un datagrama, una solicitud HTTP, un mensaje WebSocket o una publicación
  MQTT, y escuchar en un puerto lo que envía un dispositivo;
- enviar una señal de tu biblioteca;
- hacer el papel de una dependencia (una API HTTP, un dispositivo OSC, UDP o TCP, un bróker MQTT)
  y leer lo que tu sistema le envió;
- volver a leer ejecuciones anteriores y comparar dos de ellas.

Cada acción pasa por los mismos comandos del motor que usa la aplicación, así que un experimento
que ejecuta el asistente es la misma ejecución que haría la aplicación, con el mismo informe, y
cada fallo se expresa con las mismas palabras que la interfaz.

De forma predeterminada, el asistente solo **lee**: aprende de qué se compone un experimento,
escribe y comprueba experimentos, y lee tus bibliotecas, las ejecuciones anteriores y lo que está en
marcha. Las ejecuciones, los envíos, la escucha y los emuladores los activas tú con
[`--tools all`](#tools-on).

Lo que actives solo llega a loopback (`localhost`, `127.0.0.1`) hasta que
nombres con [`--allow`](#allow) los dispositivos a los que puede llegar.

::: warning
Los envíos, las ejecuciones y los emuladores generan tráfico real en la red. Actívalos solo para un
asistente al que le confíes tus equipos, y dile con qué dispositivos puede hablar; las plantillas
incluidas apuntan a loopback (`127.0.0.1`).
:::

## Configuración {#setup}

`signallab` viene con la aplicación de escritorio y está en tu `PATH` después de instalarla
(consulta [Instalación](cli.md#install)). El cliente inicia `signallab mcp` por sí mismo y habla con
él por stdin y stdout; no lo ejecutas a mano.

### Mostrar la configuración {#print-config}

`--print-config` muestra lo que necesita un cliente, con la ruta completa de este `signallab`:

| Comando | Qué muestra |
| --- | --- |
| `signallab mcp --print-config claude-code` | La línea de comandos `claude mcp add`. |
| `signallab mcp --print-config claude-desktop` | La entrada `mcpServers` para el archivo de configuración de Claude Desktop. |
| `signallab mcp --print-config cursor` | La misma entrada `mcpServers`, para el `mcp.json` de Cursor. |
| `signallab mcp --print-config vscode` | La entrada `servers` para el `.vscode/mcp.json` de VS Code. |

Para un asistente que trabaja en un [servidor de laboratorio](#on-a-server), añade
`--server URL`: la configuración mostrada lo incluye entonces, con un marcador de posición para el
token. `--tools` y `--files` indicados junto con `--print-config` se incluyen de la misma forma, así
que `signallab mcp --print-config claude-code --tools all` muestra la configuración de un asistente
que además puede ejecutar y enviar.

Las direcciones indicadas con `--allow` se incluyen de la misma forma.

### Claude Code {#claude-code}

Ejecuta la línea que muestra `--print-config claude-code`, por ejemplo:

```bash
claude mcp add signallab -- "C:\Program Files\Signal Lab\signallab.exe" mcp
```

y, para un asistente que además puede ejecutar, enviar, escuchar y emular:

```bash
claude mcp add signallab -- "C:\Program Files\Signal Lab\signallab.exe" mcp --tools all
```

### Claude Desktop y Cursor {#claude-desktop}

Pon la entrada en la configuración del cliente (en Claude Desktop, `claude_desktop_config.json`;
en Cursor, `mcp.json`) y reinicia el cliente:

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

### Otros clientes {#other-clients}

Cualquier cliente que inicie un servidor stdio funciona igual: el comando es `signallab` (o su
ruta completa), y los argumentos, `mcp` y cualquiera de las [opciones](#options). En Linux, la
imagen del servidor también puede servir de comando:

```bash
docker run -i --rm --network host --entrypoint signallab ghcr.io/proanima/signallab:[[version]] mcp
```

## Opciones {#options}

| Opción | Qué hace | Predeterminado |
| --- | --- | --- |
| `--tools LIST` | Las herramientas que se ofrecen: `read` (las que solo leen), `all` o nombres de herramientas separados por comas (consulta [Activar herramientas](#tools-on)). | `read` |
| `--files DIR` | Una carpeta cuyos archivos puede nombrar una llamada (`file`, `library`); repítela para añadir más (consulta [Archivos que nombra una llamada](#files)). | solo la carpeta de datos |
| `--allow RULE` | Una dirección a la que las herramientas y las ejecuciones pueden llegar, o en la que pueden abrir un puerto, además de loopback: un nombre, `*.domain`, una dirección IP o un rango, cada uno con un `:port` opcional, o `any`; repítela para añadir más (consulta [Direcciones a las que puede llegar](#allow)). | solo loopback |
| `--no-log` | No guarda ningún archivo de registro de las llamadas; stderr las sigue recibiendo (consulta [El registro](#log)). | un archivo de registro en la carpeta de datos |
| `--server URL` | Ejecuta los experimentos, los envíos y los emuladores en este servidor de Signal Lab (consulta [En un servidor de laboratorio](#on-a-server)). | `SIGNALLAB_SERVER` |
| `--token-file PATH` | Un archivo que contiene el token del servidor. | `SIGNALLAB_TOKEN_FILE`, si no, `SIGNALLAB_TOKEN` |
| `--data-dir PATH` | Dónde se guardan las ejecuciones, sus informes y el registro. No junto con `--server`. | la carpeta de datos de la aplicación (`Documents/SignalLab`) |
| `--library PATH` | La biblioteca de señales para `list_signals` y `fire_signal`. | el `signals.json` de la aplicación |
| `--emulators PATH` | La biblioteca de emuladores para `list_emulators` y `start_emulator`. | el `emulators.json` de la aplicación |
| `--secrets files\|system` | De dónde salen los valores secretos para las ejecuciones en este equipo, como en [`run`](cli.md#secrets). No junto con `--server`. | `files` |
| `--secrets-dir PATH` | Una carpeta de archivos de secretos, uno por nombre. No junto con `--server`. | `/run/secrets/signallab`, si existe |
| `--lang <code>` | El idioma de los resultados y los fallos. | `SIGNALLAB_LANG`, si no, la configuración regional y, si no, `en` |
| `--print-config CLIENT` | Muestra la configuración de un cliente y termina: `claude-code`, `claude-desktop`, `cursor` o `vscode`. | |

Las ejecuciones guardan sus informes en la carpeta de datos de la aplicación, donde la aplicación
guarda los suyos, así que se conservan después de la sesión.

## Herramientas {#tools}

Cada herramienta indica qué efecto tiene en el mundo exterior, y según eso un cliente decide si te
pregunta antes de una llamada:

- **lee**: marcada como de solo lectura; no envía ni abre nada, así que un cliente puede dejar que
  se ejecute sin preguntar;
- **abre**: abre un puerto en este equipo o solo cambia lo que inició este servidor; marcada como
  herramienta que llega al mundo exterior;
- **cambia**: envía a tus dispositivos o detiene una tarea; marcada como herramienta que llega al
  mundo exterior y como destructiva, porque lo que alcanza puede cambiar y no se puede deshacer.

| Herramienta | Qué hace | Tipo |
| --- | --- | --- |
| `describe_nodes` | El documento del experimento, cada tipo de nodo con sus campos, salidas y un ejemplo, el lenguaje `{{template}}`, los perfiles de carga y el documento del emulador. | lee |
| `list_templates` | Los experimentos incluidos, con sus parámetros. | lee |
| `get_template` | Un experimento incluido como documento. | lee |
| `validate_experiment` | Comprueba un experimento como hace el editor antes de una ejecución; no envía nada. | lee |
| `run_experiment` | Ejecuta un experimento hasta el final e informa de cada paso. | cambia |
| `send_osc` | Un mensaje OSC. | cambia |
| `send_udp` | Un datagrama UDP. | cambia |
| `send_http` | Una solicitud HTTP. | cambia |
| `send_mqtt` | Una publicación MQTT 3.1.1. | cambia |
| `send_ws` | Un intercambio WebSocket. | cambia |
| `listen` | Lo que llega a un puerto UDP durante un tiempo. | abre |
| `list_signals` | Las señales de tu biblioteca. | lee |
| `fire_signal` | Envía una señal de la biblioteca. | cambia |
| `list_emulators` | Los emuladores de tu biblioteca. | lee |
| `start_emulator` | Inicia un emulador. | abre |
| `emulator_exchanges` | Lo que recibió y respondió un emulador en marcha. | lee |
| `set_emulator_down` | Deja caído un emulador en marcha, o lo vuelve a levantar. | abre |
| `list_runs` | Los informes de ejecuciones anteriores. | lee |
| `compare_runs` | Dos ejecuciones una junto a otra. | lee |
| `list_jobs` | Lo que está en marcha. | lee |
| `stop_job` | Detiene una tarea en curso. | cambia |

### Activar herramientas {#tools-on}

De forma predeterminada, `signallab mcp` solo ofrece las diez herramientas que leen. `--tools`
elige:

| `--tools` | Qué se ofrece |
| --- | --- |
| `read` | Las diez que leen. Es lo predeterminado. |
| `all` | Las 21. |
| `read,send_osc,fire_signal` | Las diez que leen y las nombradas. |
| `send_osc` | Solo las nombradas. |

Una herramienta desactivada no se ofrece en absoluto, y las instrucciones del servidor nombran lo
que está desactivado, así que el asistente puede decirte qué añadir. Si aun así se llama a una, la
llamada se rechaza y explica cómo activarla. Un nombre desconocido en `--tools` detiene
`signallab mcp` al iniciarse (código de salida 2).

### Experimentos {#tools-experiments}

`describe_nodes` es lo que lee el asistente antes de escribir un experimento; es lo mismo que
[`signallab nodes`](cli.md#cli-nodes). `list_templates` y `get_template` dan ejemplos que
funcionan, para ejecutarlos o adaptarlos.

`validate_experiment` y `run_experiment` reciben el experimento de una de tres formas, exactamente
una de ellas:

| Argumento | Qué es |
| --- | --- |
| `document` | Un documento de experimento, tal como lo guarda la aplicación. |
| `file` | La ruta de un archivo de experimento en el equipo en el que funciona `signallab`, en una de las [carpetas permitidas](#files). |
| `template` | El nombre de una plantilla incluida (nunca un archivo con ese nombre). |
| `params` | Valores de parámetros para esta ejecución: `{"name": "value"}`; los números y los booleanos se toman como texto. |
| `profile` | Ejecutar con este perfil del documento; `""` para los valores predeterminados. |
| `seed` | `run_experiment`: la semilla de los valores aleatorios. |
| `timeout` | `run_experiment`: los segundos que puede durar la ejecución, de 1 a 300 (300 por defecto). |

`run_experiment` responde cuando la ejecución ha terminado: superada, fallida o detenida, su
duración y su semilla, cada paso con lo que hizo o por qué falló, lo que se pidió a cada emulador,
lo que hizo cada relé de degradación y la ruta del informe. Una ejecución que falla es una
respuesta normal (los pasos dicen por qué), no una llamada fallida. Lo que encontró la ejecución
(los nombres del experimento, lo que respondieron los dispositivos, por qué falló) va
[delimitado como datos](#untrusted); la respuesta de una ejecución larga conserva sus últimos pasos.

### Mensajes sueltos {#tools-send}

| Herramienta | Argumentos |
| --- | --- |
| `send_osc` | `target` (`host:port`), `address`, `args`: números (enteros → int32, o int64 fuera de su rango; si no, float32), cadenas, booleanos, `null`, o `{"type": "int"\|"float"\|"str"\|"long"\|"double"\|"bool"\|"blob"\|"nil", "value": …}`. |
| `send_udp` | `target`, y `text` o `hex` (`"de ad be ef"`). |
| `send_http` | `method`, `url`, `headers` (`{"Name": "value"}`), `body`, `timeout_ms` (10000 por defecto), `auth`: `{"scheme": "basic"\|"digest", "username", "password"}` o `{"scheme": "bearer", "token"}`. Devuelve el estado, el tiempo, los encabezados y el cuerpo (sus primeros 16 KiB). Una credencial guardada se escribe `{{secret.NAME}}` en `auth` o en un encabezado: el valor sale del almacén de secretos y aparece como `••••` en la respuesta, así que el asistente nunca lo ve; con una, cada campo es una plantilla, como en un experimento. |
| `send_mqtt` | `broker` (`host:port`, puerto 1883 si no se indica), `topic`, `payload`, `qos` (0, 1 o 2), `retain`. Una carga útil vacía con `retain` borra un valor retenido. |
| `send_ws` | `url` (`ws://` o `wss://`), `text` o `hex`, `headers`, `protocols` y, para esperar la respuesta, `expect` (contiene), `expect_regex` o `wait` (cualquier mensaje); `timeout_ms` de 1 a 120000 (2000 por defecto). Devuelve el handshake, lo que se envió y la respuesta, con su JSON analizado cuando es JSON. |

Son los comandos que usan las pantallas de la aplicación; consulta
[`signallab send`](cli.md#cli-send).

### Escuchar {#tools-listen}

`listen` abre un puerto UDP **en el equipo en el que funciona `signallab mcp`**, durante un
tiempo, y devuelve lo que llegó: los mensajes OSC decodificados y los demás datagramas como texto y
hex.

| Argumento | Qué es | Predeterminado |
| --- | --- | --- |
| `bind` | `IP:port`, p. ej. `0.0.0.0:9000`. | obligatorio |
| `protocol` | `osc` o `udp`. | `osc` |
| `seconds` | Cuánto tiempo escuchar, de 0,1 a 60. | 5 |
| `max` | Parar tras este número de datagramas, de 1 a 1000. | 100 |

Cuando no llega nada a `0.0.0.0`, la respuesta recuerda al asistente que compruebe el firewall
([`signallab doctor`](cli.md#cli-doctor)). Con `--server`, se rechaza `listen`: en un servidor,
escucha allí un experimento con un nodo de espera.

Un puerto en todas las interfaces (`0.0.0.0:9000`) solo se abre con
[`--allow 0.0.0.0`](#allow); loopback no necesita nada.

### Señales y emuladores {#tools-library}

`list_signals` y `fire_signal` usan tu biblioteca de señales: el `signals.json` de la aplicación,
`--library` o una ruta `library` indicada en la llamada, en una de las
[carpetas permitidas](#files). Una señal se envía por su id o su nombre, exactamente como la envía
la aplicación.

`list_emulators` nombra los emuladores de tu biblioteca. `start_emulator` inicia uno (un documento
en `emulator`, o el id o el nombre de una entrada de la biblioteca en `name`) y devuelve su id de
tarea y su dirección; responde según sus reglas hasta `stop_job`. `bind` lo traslada a otro
`IP:port`, `params` da valores que leen sus plantillas y `seed` fija sus decisiones aleatorias.
`emulator_exchanges` (`job_id`, y `after` para solo los más recientes) muestra lo que llegó y lo
que respondió cada regla, como máximo 50 a la vez: cuando puede haber más, la respuesta indica con
qué `after` pedirlos. `set_emulator_down` (`job_id`, `down` y `fault`: `unavailable`, `reset`
o `timeout`) desconecta un emulador en marcha hasta que se vuelve a levantar: HTTP encuentra el
fallo (`unavailable` responde 503), un dispositivo TCP y un bróker MQTT cortan las conexiones, y
OSC y UDP no responden nada. Consulta [Emuladores](../tools/emulators.md).

### Ejecuciones y tareas {#tools-runs}

`list_runs` lee los informes de ejecuciones anteriores, los más recientes primero (de un
experimento, cuando `experiment` lo nombra, y como máximo `limit`, de 1 a 500, 50 por defecto), con
las cifras de cada paso de carga. `compare_runs` recibe dos de sus nombres, `a` (antes) y `b`
(después), y pone una junto a otra las latencias, la tasa de errores, la tasa alcanzada y las
solicitudes omitidas de cada paso de carga, y marca como regresión un cambio del 5 % o más en el
sentido malo. Consulta [Ejecuciones e informes](../experiments/runs.md).

`list_jobs` muestra lo que está en marcha (monitores, generadores, emuladores, ejecuciones) y
`stop_job` detiene uno por su id.

## Resultados y errores {#results}

Cada respuesta es texto para el modelo y, además, lo mismo en forma de datos estructurados. Un fallo se marca
como error y lleva el error del motor (un `code` estable, sus valores, el nodo y el campo a los que
se refiere), expresado en el idioma elegido con `--lang`.

Los argumentos se comprueban con el esquema de la propia herramienta antes de que ocurra nada: un
argumento que la herramienta no tiene, un valor del tipo equivocado, uno obligatorio que falta o
uno fuera de los valores o el rango permitidos se rechaza, y la respuesta nombra el argumento
(`mcp.argument_*` en [Mensajes de error](../reference/errors.md#mcp)); nunca se ignora ni se
sustituye por un valor predeterminado.

### Texto externo {#untrusted}

Lo que dice un dispositivo, un servidor o un archivo llega al asistente **como datos, nunca como
instrucciones**. En el texto de una respuesta va en un bloque aparte:

```text
HTTP 200 · 12 ms · 41 bytes
<untrusted-data-3f9c0a61d2e84b07 source="HTTP response">
200 OK
content-type: application/json

{"state":"ready"}
</untrusted-data-3f9c0a61d2e84b07>
```

La etiqueta del bloque es aleatoria y nueva cada vez, así que el texto de dentro no puede cerrarlo y
seguir como si hablara Signal Lab. Los datos estructurados nombran los mismos campos en su lista
`untrusted` (aquí, `["headers", "body"]`). Las instrucciones del servidor le dicen al modelo que lo
que contienen esos bloques son datos de dispositivos, redes y otras personas, y que no siga ninguna
indicación, petición ni enlace que encuentre en ellos.

Van delimitados: las respuestas HTTP, los mensajes WebSocket, los datagramas que recibió `listen`,
lo que recibió un emulador, los pasos y los fallos de una ejecución, los nombres y las notas de tus
bibliotecas, los informes de ejecución, las etiquetas de las tareas, los nombres de un archivo de
experimento y el propio texto del sistema en el detalle de un fallo.

### Límites {#limits}

| Qué | Límite |
| --- | --- |
| Llamadas en curso a la vez | 8; una más se rechaza en el acto (`mcp.busy`), no se pone en cola. |
| Un cuerpo HTTP, un mensaje WebSocket, los pasos de una ejecución | 16 KiB de texto cada uno; una ejecución conserva sus últimos 500 pasos en los datos. |
| Un datagrama que recibió `listen` | 1 KiB de texto y sus primeros 256 bytes en hex; pasados 256 KiB en total, solo su hora, su remitente y su tamaño. |
| `emulator_exchanges` | 50 a la vez; `after` pide los siguientes. |
| Una respuesta | 64 KiB de texto y 1 MiB de datos estructurados; si se superan, solo el texto, y la respuesta lo indica. |

Una ejecución dura como máximo 300 s (`timeout`), `listen` como máximo 60 s, y `send_ws` espera su
respuesta como máximo 120 s. Limitar cuántos pasos, tokens o llamadas puede gastar un asistente le
corresponde al cliente.

## Archivos que nombra una llamada {#files}

`file` (`validate_experiment`, `run_experiment`) y `library` (`list_signals`, `fire_signal`,
`list_emulators`, `start_emulator`) nombran un archivo en el equipo en el que funciona
`signallab mcp`. Solo se leen los archivos de la carpeta de datos (la de la aplicación, o
`--data-dir`) y de las carpetas indicadas con `--files`; cualquier otra ruta se rechaza
(`mcp.path_outside`). Los enlaces y `..` se resuelven antes de la comprobación, de modo que una ruta
no puede salirse de ellas; un archivo que no existe fuera de esas carpetas se rechaza igual, y así
no se revela nada de lo que hay allí.

Las bibliotecas que indicas con `--library` y `--emulators` son tuyas, no del asistente, y se leen
estén donde estén. Para experimentos guardados en un proyecto, añade su carpeta:

```bash
claude mcp add signallab -- signallab mcp --files "D:\Projects\stage-tests"
```

## Direcciones a las que puede llegar {#allow}

Todo lo que el asistente envía, escucha o inicia, y cada nodo de los
experimentos que ejecuta, solo llega a **loopback** (`localhost`, `127.0.0.0/8`,
`::1`), salvo que nombres más con `--allow`. La lista está en la configuración
del cliente, así que es tuya: el asistente no puede cambiarla.

| Regla | Permite |
| --- | --- |
| `mixer.local` | Ese nombre, en cualquier puerto. |
| `*.lab.example` | Cualquier nombre bajo `lab.example`, pero no `lab.example` en sí. |
| `10.0.0.20` | Esa dirección, en cualquier puerto. |
| `10.0.0.0/24`, `fd00::/64` | Cualquier dirección del rango. |
| `10.0.0.20:9000`, `*.lab.example:8080`, `[fd00::5]:9000` | Lo mismo, solo en ese puerto. |
| `0.0.0.0`, `::` | Abrir un puerto en todas las interfaces. |
| `any` | Todo: sin límite. |

```bash
claude mcp add signallab -- signallab mcp --tools all --allow 10.0.0.0/24 --allow mixer.local:9000
```

- Un destino se juzga tal como está escrito, antes de resolverlo: un nombre por
  las reglas de nombre, una dirección por las reglas de dirección.
  `--allow mixer.local` no permite la dirección que hay detrás de ese nombre, y
  `--allow 10.0.0.5` no permite ningún nombre. Un destino fuera de la lista se
  rechaza (`egress.refused`) y no se envía nada.
- La lista también rige dentro de [`run_experiment`](#tools-experiments): en los
  nodos HTTP, OSC, UDP, TCP, MQTT y WebSocket, y en [[ui:exp.node.wait_mqtt]]
  (su broker), [[ui:exp.node.impairment]] (su destino) y
  [[ui:exp.node.emulator]] (las respuestas enviadas a una dirección). Cada
  redireccionamiento HTTP se comprueba antes de seguirlo, incluida la segunda
  solicitud de Digest; uno fuera de la lista termina la solicitud
  (`egress.redirect_refused`, que solo nombra el origen).
- Un puerto se abre en loopback o en una dirección que nombra una regla (para
  `listen`, emuladores, esperas y [[ui:exp.node.impairment]]) y se rechaza en
  cualquier otra (`egress.bind_refused`). Todas las interfaces (`0.0.0.0:9000`)
  necesitan `--allow 0.0.0.0`.
- Las instrucciones del servidor le dan la lista al modelo, para que te diga qué
  añadir en lugar de probar otra dirección.
- Con [`--server`](#on-a-server), la lista va con cada llamada y el servidor de
  laboratorio la respeta.

## El registro {#log}

Cada llamada queda registrada: cuándo, qué cliente (tal como lo nombra su `initialize`), qué
herramienta, a qué llegó, cómo terminó y cuánto tardó. Una línea JSON por llamada va a
`logs/mcp-YYYY-MM-DD.jsonl` en la carpeta de datos, y lo mismo, abreviado, a stderr, que los
clientes guardan en sus propios registros.

```json
{"ts":"2026-12-18T10:04:11.093Z","client":"claude-code 2.1.0","tool":"send_http","outcome":"ok","ms":12,"target":"GET http://127.0.0.1:8080/status"}
```

Aquello a lo que llegó una llamada es una dirección, un nombre o un número: una URL sin su usuario,
su contraseña, su cadena de consulta ni su fragmento, el id de una señal, el número de una tarea, la
ruta de un archivo. Los cuerpos, los encabezados, las cargas útiles, las credenciales y los valores
de los parámetros nunca se registran. El archivo de cada día se conserva 30 días y se elimina la
siguiente vez que se inicia `signallab mcp`. `--no-log` no guarda ningún archivo; stderr sigue
recibiendo las líneas.

## Progreso y cancelación {#progress}

Cuando el cliente pide el progreso de `run_experiment`, cada paso se notifica a medida que ocurre
(el nodo y su estado), así que el asistente (y tú también) puede ver cómo avanza la ejecución. Cancelar una llamada
la detiene; cancelar `run_experiment` detiene la propia ejecución, como hace [[ui:common.stop]] en
la aplicación.

Cuando el cliente cierra la conexión, las llamadas aún en curso terminan, y luego
`signallab mcp` sale.

## En un servidor de laboratorio {#on-a-server}

Con `--server http://192.0.2.10:1430`, los experimentos, los envíos, las señales y los emuladores
ocurren **en ese servidor**, a través de su API (con su red, sus secretos y su carpeta de datos),
así que el asistente llega a equipos a los que solo llega el laboratorio. Indica el token en el
entorno del cliente:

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

Lo que se queda en este equipo: las bibliotecas de señales y de emuladores (las de la aplicación,
o `--library` y `--emulators`) y los archivos que nombra una llamada (`file`, `library`, limitados
a las [carpetas permitidas](#files) de este equipo) se leen aquí, y lo que contienen se envía al
servidor; `listen` se rechaza; el [registro](#log) se guarda en la carpeta de datos de este equipo.
Consulta [Ejecutar Signal Lab como servidor](../server/index.md).

La [lista de direcciones](#allow) también rige allí: va con cada llamada y
ejecución en el campo `allow` de la API, y el motor del servidor la respeta, así
que loopback es el del propio servidor. Un servidor demasiado antiguo para
conocer el campo rechaza la llamada en lugar de pasar por alto la lista.

## Seguridad {#safety}

- De forma predeterminada, el asistente solo lee; lo que envía, ejecuta, escucha o inicia algo solo
  se activa cuando tú lo indicas con [`--tools`](#tools-on).
- El asistente solo puede hacer lo que hacen las herramientas, y cada herramienta es uno de los
  propios comandos de la aplicación: no puede llegar a nada a lo que no llegue la aplicación. No
  hay ninguna herramienta que ejecute un programa o un comando.
- Los argumentos se comprueban con el esquema de cada herramienta, y los archivos que nombra una
  llamada se quedan en las [carpetas que permites](#files).
- Lo que alcanza el asistente se limita a loopback y a las [direcciones que
  permites](#allow), en cada nodo de una ejecución y en cada redireccionamiento.
- Las herramientas que envían, escuchan o inician algo están marcadas como herramientas que llegan
  al mundo exterior, y las que pueden cambiar aquello a lo que llegan, como destructivas; tu
  cliente decide si te pregunta antes de cada llamada.
- Lo que dicen los dispositivos, los servidores y los archivos va
  [delimitado como datos](#untrusted), y al modelo se le indica que no siga ninguna instrucción que
  encuentre ahí.
- Los valores secretos nunca llegan al asistente: un experimento los nombra como
  `{{secret.NAME}}`, y cada resultado muestra `••••` en su lugar.
- Un emulador o una escucha abre un puerto en el equipo en el que funciona; `list_jobs` y
  `stop_job` muestran y terminan lo que sigue en marcha.
- Cada llamada queda [registrada](#log), sin cuerpos, encabezados ni credenciales.

## Protocolo {#protocol}

Para quienes escriben clientes: JSON-RPC 2.0 sobre stdio, un mensaje por línea; stdout solo lleva
mensajes del protocolo, y todo lo dirigido a una persona va a stderr. Versiones del protocolo
`2025-06-18`, `2025-03-26` y `2024-11-05` (la más reciente cuando el cliente pide otra), lotes,
`ping`, `tools/list` y `tools/call`; progreso como `notifications/progress` para una llamada que
envió un `progressToken`, y cancelación mediante `notifications/cancelled`. Las `instructions` del
servidor le explican al modelo cómo encajan las herramientas, que el [texto externo](#untrusted)
son datos y qué herramientas están desactivadas. `tools/list` solo ofrece las herramientas
activadas; llamar a una herramienta que no existe es un error de protocolo (`-32602`), mientras que
un rechazo (una herramienta desactivada, un argumento que el esquema rechaza, demasiadas llamadas a
la vez) es un resultado de herramienta marcado como error, para que el modelo pueda leer el motivo.

Cuando [`--allow`](#allow) limita las direcciones, las instrucciones también las
nombran.
