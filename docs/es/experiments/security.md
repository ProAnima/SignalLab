---
title: Comprobaciones de seguridad de API
description: Comprueba que una API que puedes probar hace lo que debe — acceso por rol, qué expone una respuesta, límites de frecuencia, falsificación de solicitudes del lado del servidor y encabezados de seguridad — con nodos de experimento y tres plantillas de inicio.
---

# Comprobaciones de seguridad de API

Un experimento puede comprobar la seguridad de una API como comprueba cualquier otra
cosa: enviar las solicitudes y juzgar después lo que vuelve. Signal Lab no sale a
buscar debilidades — no es un escáner. Tú dices qué debe hacer la API y para quién, y
una ejecución demuestra que lo hace, cada vez, en el editor, en la línea de comandos o
en CI.

::: warning
Comprueba solo API que sean tuyas o que tengas permiso para probar. Las plantillas de
inicio apuntan a loopback; cambia sus parámetros a tu propio entorno de pruebas, nunca
al host de otra persona.
:::

## Qué detecta cada comprobación {#map}

| Para detectar | Usa | OWASP API Security Top 10 (2023) |
| --- | --- | --- |
| Un usuario que alcanza los objetos de otro, o una función pensada para otro rol | [[ui:exp.templateAccess]], ejecutada con una matriz | API1 Broken Object Level Authorization, API5 Broken Function Level Authorization |
| Una respuesta que lleva campos que no debería, o que devuelve campos que el cliente no debería fijar | [[ui:exp.node.assert_schema]] con `"additionalProperties": false` | API3 Broken Object Property Level Authorization |
| Ningún límite a la rapidez con que un cliente puede llamar | [[ui:exp.templateRateLimit]] — una carga, y luego una comprobación de 429 y `Retry-After` | API4 Unrestricted Resource Consumption |
| El servidor que descarga una URL que se le entregó | [[ui:exp.templateSsrf]] — una espera que no debe oír nada | API7 Server Side Request Forgery |
| Falta de HSTS, nosniff o CSP, CORS que confía en cualquier origen con credenciales, cookies sin sus atributos | [[ui:exp.node.assert_security]] | API8 Security Misconfiguration |

Abre las plantillas en [[ui:exp.templates]], o ejecútalas por su nombre:
`signallab run ssrf-canary`.

## Acceso por rol {#access}

[[ui:exp.templateAccess]] envía la misma solicitud tres veces a la vez — como
administrador, como usuario normal y sin credenciales — y compara cada estado con lo
que ese rol debería recibir. Los tokens son secretos, `{{secret.ADMIN_TOKEN}}` y
`{{secret.USER_TOKEN}}`, así que nunca aparecen en un paso, un informe ni el Inspector
([Datos y plantillas](data.md#secrets)).

| Parámetro | Qué | Predeterminado |
| --- | --- | --- |
| `api` | La URL base de la API | `http://127.0.0.1:8080` |
| `path` | La ruta de la solicitud | `/users/1/orders` |
| `admin`, `user`, `guest` | El estado que debería recibir cada rol | `200`, `200`, `401` |

Una ejecución comprueba una ruta. Una matriz comprueba muchas: una fila por objeto o
función, con el estado que debería recibir cada rol. El objeto de otro usuario debería
negarse al usuario (nivel de objeto); la función de un administrador debería negarse a
todos los demás (nivel de función).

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

Cada fila es una ejecución propia, nombrada por sus valores en el resumen y en el
informe JUnit. Consulta [Una matriz de ejecuciones](../automation/cli.md#matrix).

## Qué expone una respuesta {#schema}

Un nodo [[ui:exp.node.assert_schema]] tras una solicitud [[ui:exp.node.http]]
comprueba el JSON de la respuesta con un esquema de lo que la API debería devolver.
Escribe los campos que puede devolver, y `"additionalProperties": false` en cada
objeto:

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

Una respuesta con `password_hash` o `is_admin` falla, y los veredictos nombran cada
campo por su puntero JSON: `/password_hash`, `/owner/email`. Para buscar una
asignación masiva, envía un campo que el cliente no debería fijar — `"is_admin": true`
en el cuerpo de una solicitud — y comprueba que la respuesta no lo acepta. Consulta
[Esquema JSON](nodes.md#node-assert_schema).

## Límites de frecuencia {#rate-limit}

[[ui:exp.templateRateLimit]] envía una ráfaga bajo [carga](load.md) — 20 solicitudes
por segundo durante un segundo, 4 a la vez — contra una API emulada que admite cinco,
con el umbral `error_rate > 0`: la ráfaga debe encontrar rechazos. Una solicitud más
debe recibir entonces 429, con un `Retry-After` de al menos un segundo.

Apunta `api` a tu propio servicio y quita el emulador para comprobar el límite real;
sube la frecuencia y la duración hasta que el límite deba aplicarse. Los umbrales de
una carga deciden si el paso se supera; consulta [Pruebas de carga](load.md#thresholds).

## Falsificación de solicitudes del lado del servidor {#canary}

[[ui:exp.templateSsrf]] pide a una API que descargue una URL — `POST {{api}}/fetch`
con `{"url": "{{canary}}/latest/meta-data/"}` — donde la URL es un servicio interno
emulado en loopback, que hace las veces de los metadatos de una nube. Un
[[ui:exp.node.wait_http]] en la misma dirección no espera ninguna solicitud: si la API
llega a descargar la URL, la espera capta la solicitud y la ejecución falla, con el
método, la ruta y quién la envió.

| Parámetro | Qué | Predeterminado |
| --- | --- | --- |
| `api` | La API que recibe una URL | `http://127.0.0.1:8080` |
| `canary` | La dirección en la que escuchan la espera y el emulador | `http://127.0.0.1:18199` |

Cambia la solicitud por aquella en la que tu API recibe una URL — un avatar que
descargar, un webhook al que llamar, un documento que importar. El mismo canario capta
una retrollamada inyectada: da al sistema bajo prueba la dirección del canario en
cualquier lugar al que nunca debería llamar. Consulta [Un canario](nodes.md#canary).

## Encabezados de seguridad {#headers}

Un nodo [[ui:exp.node.assert_security]] tras una solicitud juzga HSTS, nosniff, CSP,
CORS y los atributos de las cookies, y cada regla da un veredicto propio. Para probar
CORS, pon un origen ajeno en la solicitud anterior:

1. En el nodo [[ui:exp.node.http]], añade el encabezado `Origin` con
   `https://attacker.example`.
2. Después de él, añade [[ui:exp.node.assert_security]].
3. Ejecuta. Una API que responde a ese origen con
   `Access-Control-Allow-Origin: https://attacker.example` y
   `Access-Control-Allow-Credentials: true` incumple la regla.

Una regla que no se aplica — HSTS sobre http simple, CORS sin `Origin`, cookies cuando
no se establece ninguna — es no aplicable, y no hace fallar el paso. Consulta
[Encabezados de seguridad](nodes.md#node-assert_security).

## Resultados {#results}

Cada comprobación es un paso como cualquier otro: supera o hace fallar la ejecución, la
línea de tiempo la muestra y el informe de la ejecución la conserva. Una comprobación
de esquema o de seguridad conserva además sus veredictos — regla, estado, motivo y los
valores que leyó — en su paso, en el informe y en el JSON de `signallab run --json`; la
línea de comandos y el informe JUnit listan una línea por veredicto, igual que la respuesta de [`run_experiment`](../automation/mcp.md#tools-experiments) a un asistente. Tras una
ejecución, selecciona el nodo para verlos en [[ui:exp.verdicts]].
