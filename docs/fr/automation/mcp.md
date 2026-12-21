---
title: "Assistants d’IA (MCP)"
description: "signallab mcp permet à un assistant d’IA de construire, vérifier et exécuter des expériences, d’envoyer des messages, d’écouter et de jouer des émulateurs, via le Model Context Protocol."
---

# Signal Lab pour un assistant : `signallab mcp`

`signallab mcp` est un serveur [Model Context Protocol](https://modelcontextprotocol.io).
Un assistant dans Claude Code, Claude Desktop, Cursor, VS Code ou tout
autre client MCP le démarre et peut alors :

- apprendre de quoi est faite une expérience, en écrire une, la vérifier, l’exécuter et lire,
  étape par étape, pourquoi elle a échoué ;
- envoyer un message OSC, un datagramme, une requête HTTP, un message WebSocket ou une publication
  MQTT, et écouter sur un port ce qu’envoie un appareil ;
- envoyer un signal de votre bibliothèque ;
- jouer une dépendance — une API HTTP, un appareil OSC, UDP ou TCP, un broker MQTT —
  et lire ce que votre système lui a envoyé ;
- relire des exécutions précédentes et en comparer deux.

Chaque action passe par les mêmes commandes du moteur que celles qu’utilise l’application : une
expérience que l’assistant exécute est l’exécution que ferait l’application, avec le même
rapport, et chaque échec est formulé comme l’interface le formule.

Par défaut, l’assistant ne fait que **lire** : il apprend de quoi est faite une expérience, en écrit
et en vérifie, et lit vos bibliothèques, les exécutions précédentes et ce qui tourne. Les
exécutions, les envois, l’écoute et les émulateurs, c’est vous qui les activez, avec
[`--tools all`](#tools-on).

Ce que vous activez n’atteint que la boucle locale (`localhost`, `127.0.0.1`),
jusqu’à ce que vous nommiez avec [`--allow`](#allow) les appareils qu’il peut
atteindre.

::: warning
Les envois, les exécutions et les émulateurs mettent du vrai trafic sur le réseau. Ne les activez
que pour un assistant à qui vous confiez votre matériel, et indiquez-lui les appareils auxquels il
peut s’adresser ; les modèles intégrés visent la boucle locale
(`127.0.0.1`).
:::

## Mise en place {#setup}

`signallab` est fourni avec l’application de bureau et se trouve dans votre `PATH` après l’installation
(voir [Installation](cli.md#install)). Le client démarre lui-même `signallab mcp` et
lui parle par stdin et stdout ; vous ne le lancez pas à la main.

### Afficher la configuration {#print-config}

`--print-config` affiche ce dont un client a besoin, avec le chemin complet de ce
`signallab` :

| Commande | Ce qu’elle affiche |
| --- | --- |
| `signallab mcp --print-config claude-code` | La ligne de commande `claude mcp add`. |
| `signallab mcp --print-config claude-desktop` | L’entrée `mcpServers` pour le fichier de configuration de Claude Desktop. |
| `signallab mcp --print-config cursor` | La même entrée `mcpServers`, pour le `mcp.json` de Cursor. |
| `signallab mcp --print-config vscode` | L’entrée `servers` pour le `.vscode/mcp.json` de VS Code. |

Pour un assistant qui travaille sur un [serveur de laboratoire](#on-a-server), ajoutez
`--server URL` : la configuration affichée le reprend alors, avec un emplacement réservé
pour le jeton. `--tools` et `--files` donnés avec `--print-config` sont repris de la même façon :
`signallab mcp --print-config claude-code --tools all` affiche ainsi la configuration d’un
assistant qui peut aussi exécuter et envoyer.

Les adresses données avec `--allow` sont reprises de la même façon.

### Claude Code {#claude-code}

Exécutez la ligne qu’affiche `--print-config claude-code`, par exemple :

```bash
claude mcp add signallab -- "C:\Program Files\Signal Lab\signallab.exe" mcp
```

et, pour un assistant qui peut aussi exécuter, envoyer, écouter et émuler :

```bash
claude mcp add signallab -- "C:\Program Files\Signal Lab\signallab.exe" mcp --tools all
```

### Claude Desktop et Cursor {#claude-desktop}

Placez l’entrée dans la configuration du client — pour Claude Desktop,
`claude_desktop_config.json` ; pour Cursor, `mcp.json` — et redémarrez le client :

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

### Autres clients {#other-clients}

Tout client qui démarre un serveur stdio fonctionne de la même façon : la commande est
`signallab` (ou son chemin complet), les arguments `mcp` et, au besoin, les
[options](#options). Sous Linux, l’image du serveur peut aussi servir de commande :

```bash
docker run -i --rm --network host --entrypoint signallab ghcr.io/proanima/signallab:[[version]] mcp
```

## Options {#options}

| Option | Effet | Par défaut |
| --- | --- | --- |
| `--tools LIST` | Les outils proposés : `read` (ceux qui ne font que lire), `all`, ou des noms d’outils séparés par des virgules — voir [Activer des outils](#tools-on). | `read` |
| `--files DIR` | Un dossier dont un appel peut nommer les fichiers (`file`, `library`) ; à répéter pour en ajouter d’autres — voir [Fichiers nommés par un appel](#files). | le dossier de données seulement |
| `--allow RULE` | Une adresse que les outils et les exécutions peuvent atteindre, ou sur laquelle ils peuvent ouvrir un port, en plus de la boucle locale : un nom, `*.domain`, une adresse IP ou une plage, chacun avec un `:port` facultatif, ou `any` ; à répéter pour en ajouter d’autres — voir [Adresses qu’il peut atteindre](#allow). | la boucle locale seulement |
| `--no-log` | Ne tient aucun fichier journal des appels ; stderr les reçoit toujours — voir [Le journal](#log). | un fichier journal dans le dossier de données |
| `--server URL` | Exécute les expériences, les envois et les émulateurs sur ce serveur Signal Lab (voir [Sur un serveur de laboratoire](#on-a-server)). | `SIGNALLAB_SERVER` |
| `--token-file PATH` | Un fichier qui contient le jeton du serveur. | `SIGNALLAB_TOKEN_FILE`, sinon `SIGNALLAB_TOKEN` |
| `--data-dir PATH` | Où sont conservés les exécutions, leurs rapports et le journal. Pas avec `--server`. | le dossier de données de l’application (`Documents/SignalLab`) |
| `--library PATH` | La bibliothèque de signaux pour `list_signals` et `fire_signal`. | le `signals.json` de l’application |
| `--emulators PATH` | La bibliothèque d’émulateurs pour `list_emulators` et `start_emulator`. | le `emulators.json` de l’application |
| `--secrets files\|system` | D’où viennent les valeurs des secrets pour les exécutions sur cette machine, comme pour [`run`](cli.md#secrets). Pas avec `--server`. | `files` |
| `--secrets-dir PATH` | Un dossier de fichiers de secrets, un par nom. Pas avec `--server`. | `/run/secrets/signallab` s’il existe |
| `--lang <code>` | La langue des résultats et des échecs. | `SIGNALLAB_LANG`, sinon les paramètres régionaux, sinon `en` |
| `--print-config CLIENT` | Affiche la configuration d’un client et quitte : `claude-code`, `claude-desktop`, `cursor` ou `vscode`. | |

Les exécutions conservent leurs rapports dans le dossier de données de l’application, là où l’application conserve les siens :
ils restent donc après la session.

## Outils {#tools}

Chaque outil indique son effet sur le monde extérieur, et c’est d’après lui qu’un client décide
s’il vous demande votre accord avant un appel :

- **lit** — marqué en lecture seule : il n’envoie rien et n’ouvre rien, un client peut donc le
  laisser s’exécuter sans demander ;
- **ouvre** — il ouvre un port sur cette machine ou ne modifie que ce que ce serveur a démarré :
  marqué comme atteignant le monde extérieur ;
- **modifie** — il envoie à vos appareils ou arrête une tâche : marqué comme atteignant le monde
  extérieur et comme destructif, car ce qu’il atteint peut changer, sans retour en arrière possible.

| Outil | Rôle | Nature |
| --- | --- | --- |
| `describe_nodes` | Le document d’expérience, chaque type de nœud avec ses champs, ses sorties et un exemple, le langage `{{template}}`, les profils de charge et le document d’émulateur. | lit |
| `list_templates` | Les expériences intégrées, avec leurs paramètres. | lit |
| `get_template` | Une expérience intégrée, sous forme de document. | lit |
| `validate_experiment` | Vérifie une expérience comme l’éditeur le fait avant une exécution ; n’envoie rien. | lit |
| `run_experiment` | Exécute une expérience jusqu’au bout et rend compte de chaque étape. | modifie |
| `send_osc` | Un message OSC. | modifie |
| `send_udp` | Un datagramme UDP. | modifie |
| `send_http` | Une requête HTTP. | modifie |
| `send_mqtt` | Une publication MQTT 3.1.1. | modifie |
| `send_ws` | Un échange WebSocket. | modifie |
| `listen` | Ce qui arrive sur un port UDP pendant un moment. | ouvre |
| `list_signals` | Les signaux de votre bibliothèque. | lit |
| `fire_signal` | Envoie un signal de la bibliothèque. | modifie |
| `list_emulators` | Les émulateurs de votre bibliothèque. | lit |
| `start_emulator` | Démarre un émulateur. | ouvre |
| `emulator_exchanges` | Ce qu’un émulateur en cours a reçu et répondu. | lit |
| `set_emulator_down` | Met en panne un émulateur en cours, ou le remet en service. | ouvre |
| `list_runs` | Les rapports des exécutions précédentes. | lit |
| `compare_runs` | Deux exécutions côte à côte. | lit |
| `list_jobs` | Ce qui tourne. | lit |
| `stop_job` | Arrête une tâche en cours. | modifie |

### Activer des outils {#tools-on}

Par défaut, `signallab mcp` ne propose que les dix outils qui lisent. `--tools` choisit :

| `--tools` | Outils proposés |
| --- | --- |
| `read` | Les dix qui lisent. Par défaut. |
| `all` | Les 21. |
| `read,send_osc,fire_signal` | Les dix qui lisent, plus ceux qui sont nommés. |
| `send_osc` | Uniquement ceux qui sont nommés. |

Un outil désactivé n’est pas proposé du tout, et les instructions du serveur nomment ce qui est
désactivé : l’assistant peut ainsi vous dire quoi ajouter. Un appel à l’un d’eux malgré tout est
refusé et indique comment l’activer. Un nom inconnu dans `--tools` arrête `signallab mcp` dès le
démarrage (code de sortie 2).

### Expériences {#tools-experiments}

`describe_nodes` est ce que l’assistant lit avant d’écrire une expérience ; c’est
la même chose que [`signallab nodes`](cli.md#cli-nodes). `list_templates` et
`get_template` donnent des exemples fonctionnels à exécuter ou à adapter.

`validate_experiment` et `run_experiment` reçoivent l’expérience de l’une de trois
façons — exactement une :

| Argument | Ce que c’est |
| --- | --- |
| `document` | Un document d’expérience, tel que l’application l’enregistre. |
| `file` | Le chemin d’un fichier d’expérience sur la machine où tourne `signallab`, dans l’un des [dossiers autorisés](#files). |
| `template` | Le nom d’un modèle intégré (jamais un fichier de ce nom). |
| `params` | Les valeurs des paramètres pour cette exécution : `{"name": "value"}` ; les nombres et les booléens sont pris comme du texte. |
| `profile` | Exécuter avec ce profil du document ; `""` pour les valeurs par défaut. |
| `seed` | `run_experiment` : la graine des valeurs aléatoires. |
| `timeout` | `run_experiment` : le nombre de secondes que peut durer l’exécution, de 1 à 300 (300 par défaut). |

`run_experiment` répond quand l’exécution est terminée : réussie, échouée ou arrêtée, sa
durée et sa graine, chaque étape avec ce qu’elle a fait ou la raison de son échec, ce qui a été demandé à chaque
émulateur, ce qu’a fait chaque relais de dégradation, et le chemin du rapport. Une
exécution qui échoue est une réponse normale — les étapes disent pourquoi —, pas un appel en échec.
Ce que l’exécution a rencontré — les noms de l’expérience, ce qu’ont répondu les appareils, la
raison de l’échec — est [encadré comme des données](#untrusted) ; la réponse d’une longue exécution
garde ses dernières étapes.

### Messages uniques {#tools-send}

| Outil | Arguments |
| --- | --- |
| `send_osc` | `target` (`host:port`), `address`, `args` : des nombres (entiers → int32, ou int64 au-delà de sa plage ; sinon float32), des chaînes, des booléens, `null`, ou `{"type": "int"\|"float"\|"str"\|"long"\|"double"\|"bool"\|"blob"\|"nil", "value": …}`. |
| `send_udp` | `target`, et `text` ou `hex` (`"de ad be ef"`). |
| `send_http` | `method`, `url`, `headers` (`{"Name": "value"}`), `body`, `timeout_ms` (10 000 par défaut), `auth` : `{"scheme": "basic"\|"digest", "username", "password"}` ou `{"scheme": "bearer", "token"}`. Renvoie le statut, la durée, les en-têtes et le corps — ses 16 premiers Kio. Un identifiant enregistré s'écrit `{{secret.NAME}}` dans `auth` ou un en-tête : la valeur vient du magasin de secrets et s'affiche `••••` dans la réponse, l'assistant ne la voit jamais ; avec un tel renvoi, chaque champ est un modèle, comme dans une expérience. |
| `send_mqtt` | `broker` (`host:port`, port 1883 s’il n’est pas indiqué), `topic`, `payload`, `qos` (0, 1 ou 2), `retain`. Une charge utile vide avec `retain` efface une valeur retenue. |
| `send_ws` | `url` (`ws://` ou `wss://`), `text` ou `hex`, `headers`, `protocols`, et pour attendre la réponse `expect` (contient), `expect_regex` ou `wait` (n’importe quel message) ; `timeout_ms` de 1 à 120 000 (2000 par défaut). Renvoie la poignée de main, ce qui a été envoyé et la réponse, avec son JSON analysé quand c’en est. |

Ce sont les commandes qu’utilisent les écrans de l’application ; voir [`signallab send`](cli.md#cli-send).

### Écoute {#tools-listen}

`listen` ouvre un port UDP **sur la machine où tourne `signallab mcp`**, pendant
un moment, et renvoie ce qui est arrivé : les messages OSC décodés, les autres datagrammes en texte
et en hex.

| Argument | Ce que c’est | Par défaut |
| --- | --- | --- |
| `bind` | `IP:port`, p. ex. `0.0.0.0:9000`. | obligatoire |
| `protocol` | `osc` ou `udp`. | `osc` |
| `seconds` | Combien de temps écouter, de 0,1 à 60. | 5 |
| `max` | S’arrêter après ce nombre de datagrammes, de 1 à 1000. | 100 |

Quand rien n’arrive sur `0.0.0.0`, la réponse rappelle à l’assistant de vérifier
le pare-feu ([`signallab doctor`](cli.md#cli-doctor)). Avec `--server`,
`listen` est refusé : sur un serveur, c’est une expérience avec un nœud d’attente qui y écoute.

Un port sur toutes les interfaces (`0.0.0.0:9000`) ne s’ouvre qu’avec
[`--allow 0.0.0.0`](#allow) ; la boucle locale n’a besoin de rien.

### Signaux et émulateurs {#tools-library}

`list_signals` et `fire_signal` utilisent votre bibliothèque de signaux — le
`signals.json` de l’application, `--library`, ou un chemin `library` donné à l’appel, dans l’un des
[dossiers autorisés](#files). Un signal est envoyé par son identifiant ou son nom, exactement comme
l’application l’envoie.

`list_emulators` nomme les émulateurs de votre bibliothèque. `start_emulator` en démarre
un — un document dans `emulator`, ou l’identifiant ou le nom d’une entrée de la bibliothèque dans `name` — et
renvoie son identifiant de tâche et son adresse ; il répond selon ses règles jusqu’à `stop_job`.
`bind` le déplace vers un autre `IP:port`, `params` donne des valeurs que lisent ses modèles,
`seed` fixe ses choix aléatoires. `emulator_exchanges` (`job_id`, et `after` pour
n’avoir que les plus récents) liste ce qui est arrivé et ce que chaque règle a répondu, au plus 50
à la fois : quand il peut y en avoir d’autres, la réponse indique avec quel `after` les demander.
`set_emulator_down` (`job_id`, `down`, et `fault` : `unavailable`, `reset` ou
`timeout`) débranche un émulateur en cours jusqu’à ce qu’il soit remis en service :
HTTP rencontre la défaillance (`unavailable` répond 503), un appareil TCP et un broker MQTT
coupent les connexions, OSC et UDP ne répondent rien. Voir [Émulateurs](../tools/emulators.md).

### Exécutions et tâches {#tools-runs}

`list_runs` lit les rapports des exécutions précédentes, la plus récente en premier — d’une seule expérience
quand `experiment` la nomme, au plus `limit` (de 1 à 500, 50 par défaut) — avec les chiffres de chaque
étape de charge. `compare_runs` prend deux de leurs noms, `a` (avant) et
`b` (après), et met côte à côte les latences, le taux d’erreurs, le débit atteint et les
requêtes manquées de chaque étape de charge, en marquant comme régression un écart de 5 % ou plus
dans le mauvais sens. Voir [Exécutions et rapports](../experiments/runs.md).

`list_jobs` liste ce qui tourne — moniteurs, générateurs, émulateurs, exécutions —
et `stop_job` en arrête un par son identifiant.

## Résultats et erreurs {#results}

Chaque réponse est du texte pour le modèle et la même chose sous forme de données structurées. Un échec
est marqué comme erreur et porte l’erreur du moteur — un `code` stable, ses
valeurs, le nœud et le champ qu’elle concerne —, formulée dans la langue choisie avec
`--lang`.

Les arguments sont vérifiés par rapport au schéma propre à l’outil avant que quoi que ce soit ne se
passe : un argument que l’outil n’a pas, une valeur du mauvais type, un argument obligatoire
manquant, ou une valeur hors des valeurs ou de la plage autorisées est refusé, avec le nom de
l’argument (`mcp.argument_*` dans [Messages d’erreur](../reference/errors.md#mcp)) — jamais ignoré,
jamais remplacé par une valeur par défaut.

### Texte venu de l’extérieur {#untrusted}

Ce que dit un appareil, un serveur ou un fichier parvient à l’assistant **comme des données, jamais
comme des instructions**. Dans le texte d’une réponse, il figure dans un bloc à part :

```text
HTTP 200 · 12 ms · 41 bytes
<untrusted-data-3f9c0a61d2e84b07 source="HTTP response">
200 OK
content-type: application/json

{"state":"ready"}
</untrusted-data-3f9c0a61d2e84b07>
```

La balise du bloc est aléatoire et nouvelle à chaque fois : le texte qu’il contient ne peut donc pas
le fermer et continuer comme si c’était Signal Lab qui parlait. Les données structurées nomment les
mêmes champs dans leur liste `untrusted` (ici `["headers", "body"]`). Les instructions du serveur
indiquent au modèle que ces blocs contiennent des données venues d’appareils, de réseaux et d’autres
personnes, et qu’il ne suit aucune consigne, demande ou lien qui s’y trouve.

Sont encadrés : les réponses HTTP, les messages WebSocket, les datagrammes reçus par `listen`, ce
qu’a reçu un émulateur, les étapes et les échecs d’une exécution, les noms et les notes de vos
bibliothèques, les rapports d’exécution, les libellés des tâches, les noms d’un fichier
d’expérience, et le texte du système lui-même dans le détail d’un échec.

### Limites {#limits}

| Quoi | Limite |
| --- | --- |
| Appels en cours en même temps | 8 ; un de plus est refusé aussitôt (`mcp.busy`), sans être mis en file d’attente. |
| Un corps HTTP, un message WebSocket, les étapes d’une exécution | 16 Kio de texte chacun ; une exécution garde ses 500 dernières étapes dans les données. |
| Un datagramme reçu par `listen` | 1 Kio de texte et ses 256 premiers octets en hex ; au-delà de 256 Kio au total, seulement son heure, son expéditeur et sa taille. |
| `emulator_exchanges` | 50 à la fois ; `after` demande les suivants. |
| Une réponse | 64 Kio de texte et 1 Mio de données structurées ; au-delà, le texte seul, en le signalant. |

Une exécution dure au plus 300 s (`timeout`), `listen` au plus 60 s, et `send_ws` attend sa réponse
au plus 120 s. Combien d’étapes, de jetons ou d’appels un assistant peut dépenser, c’est au client
de le limiter.

## Fichiers nommés par un appel {#files}

`file` (`validate_experiment`, `run_experiment`) et `library` (`list_signals`, `fire_signal`,
`list_emulators`, `start_emulator`) nomment un fichier sur la machine où tourne `signallab mcp`.
Seuls sont lus les fichiers du dossier de données — celui de l’application, ou `--data-dir` — et
des dossiers donnés avec `--files` ; tout autre chemin est refusé (`mcp.path_outside`). Les liens
et `..` sont suivis avant la vérification : un chemin ne peut donc pas en sortir. Un fichier absent
hors de ces dossiers est refusé de la même façon : rien n’est révélé de ce qui s’y trouve.

Les bibliothèques que vous indiquez avec `--library` et `--emulators` sont les vôtres, pas celles de
l’assistant, et sont lues où qu’elles se trouvent. Pour des expériences conservées dans un projet,
ajoutez son dossier :

```bash
claude mcp add signallab -- signallab mcp --files "D:\Projects\stage-tests"
```

## Adresses qu’il peut atteindre {#allow}

Tout ce que l’assistant envoie, écoute ou démarre — et chaque nœud des
expériences qu’il exécute — n’atteint que la **boucle locale** (`localhost`,
`127.0.0.0/8`, `::1`), sauf si vous en nommez davantage avec `--allow`. La liste
se trouve dans la configuration du client, elle est donc à vous : l’assistant ne
peut pas la modifier.

| Règle | Autorise |
| --- | --- |
| `mixer.local` | Ce nom, sur n’importe quel port. |
| `*.lab.example` | Tout nom sous `lab.example`, mais pas `lab.example` lui-même. |
| `10.0.0.20` | Cette adresse, sur n’importe quel port. |
| `10.0.0.0/24`, `fd00::/64` | Toute adresse de la plage. |
| `10.0.0.20:9000`, `*.lab.example:8080`, `[fd00::5]:9000` | La même chose, sur ce port seulement. |
| `0.0.0.0`, `::` | L’ouverture d’un port sur toutes les interfaces. |
| `any` | Tout : aucune limite. |

```bash
claude mcp add signallab -- signallab mcp --tools all --allow 10.0.0.0/24 --allow mixer.local:9000
```

- Une cible est jugée telle qu’elle est écrite, avant toute résolution : un nom
  par les règles de nom, une adresse par les règles d’adresse.
  `--allow mixer.local` n’autorise pas l’adresse derrière ce nom, et
  `--allow 10.0.0.5` n’autorise aucun nom. Une cible hors de la liste est
  refusée (`egress.refused`) et rien n’est envoyé.
- La liste s’applique aussi dans [`run_experiment`](#tools-experiments) : aux
  nœuds HTTP, OSC, UDP, TCP, MQTT et WebSocket, ainsi qu’à
  [[ui:exp.node.wait_mqtt]] (son broker), [[ui:exp.node.impairment]] (sa cible)
  et [[ui:exp.node.emulator]] (les réponses envoyées à une adresse). Chaque
  redirection HTTP est vérifiée avant d’être suivie, y compris la seconde
  requête de Digest ; une redirection hors de la liste met fin à la requête
  (`egress.redirect_refused`, qui ne nomme que l’origine).
- Un port s’ouvre sur la boucle locale ou sur une adresse qu’une règle nomme —
  pour `listen`, les émulateurs, les attentes et [[ui:exp.node.impairment]] — et
  il est refusé ailleurs (`egress.bind_refused`). Toutes les interfaces
  (`0.0.0.0:9000`) demandent `--allow 0.0.0.0`.
- Les instructions du serveur donnent la liste au modèle, pour qu’il vous dise
  quoi ajouter au lieu d’essayer une autre adresse.
- Avec [`--server`](#on-a-server), la liste accompagne chaque appel et le
  serveur de laboratoire la respecte.

## Le journal {#log}

Chaque appel est journalisé : quand, par quel client (tel que son `initialize` le nomme), quel
outil, ce qu’il a atteint, comment il s’est terminé et combien de temps il a pris. Une ligne JSON
par appel va dans `logs/mcp-YYYY-MM-DD.jsonl`, dans le dossier de données, et la même chose en bref
sur stderr, que les clients conservent dans leurs propres journaux.

```json
{"ts":"2026-12-18T10:04:11.093Z","client":"claude-code 2.1.0","tool":"send_http","outcome":"ok","ms":12,"target":"GET http://127.0.0.1:8080/status"}
```

Ce qu’un appel a atteint est une adresse, un nom ou un numéro : une URL sans son utilisateur, son
mot de passe, sa chaîne de requête ni son fragment, l’identifiant d’un signal, le numéro d’une
tâche, le chemin d’un fichier. Les corps, les en-têtes, les charges utiles, les informations
d’authentification et les valeurs des paramètres ne sont jamais journalisés. Le fichier d’une
journée est conservé 30 jours, puis supprimé au démarrage suivant de `signallab mcp`. `--no-log` ne
conserve aucun fichier ; stderr reçoit toujours les lignes.

## Progression et annulation {#progress}

Quand le client demande la progression de `run_experiment`, chaque étape est signalée
au moment où elle se produit (le nœud et son état) : l’assistant — et vous — voyez l’exécution
avancer. Annuler un appel l’arrête ; annuler `run_experiment` arrête l’exécution
elle-même, comme le fait le bouton [[ui:common.stop]] dans l’application.

Quand le client ferme la connexion, les appels encore en cours se terminent, puis
`signallab mcp` quitte.

## Sur un serveur de laboratoire {#on-a-server}

Avec `--server http://192.0.2.10:1430`, les expériences, les envois, les signaux et les
émulateurs se passent **sur ce serveur**, via son API — avec son réseau, ses
secrets et son dossier de données — : l’assistant atteint ainsi des équipements que seul le laboratoire peut
atteindre. Donnez le jeton dans l’environnement du client :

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

Ce qui reste sur cette machine : les bibliothèques de signaux et d’émulateurs (celles de l’application, ou
`--library` et `--emulators`) et les fichiers qu’un appel nomme (`file`, `library`, limités aux
[dossiers autorisés](#files) de cette machine) sont lus ici, et leur contenu est envoyé au
serveur ; `listen` est refusé ; le [journal](#log) est tenu dans le dossier de données de
cette machine.
Voir [Exécuter Signal Lab comme serveur](../server/index.md).

La [liste d’adresses](#allow) s’applique là aussi : elle accompagne chaque appel
et chaque exécution dans le champ `allow` de l’API, et le moteur du serveur la
respecte — la boucle locale est alors celle du serveur. Un serveur trop ancien
pour connaître ce champ refuse l’appel au lieu d’ignorer la liste.

## Sécurité {#safety}

- Par défaut, l’assistant ne fait que lire ; ce qui envoie, exécute, écoute ou démarre quelque
  chose n’est activé que si vous le demandez avec [`--tools`](#tools-on).
- L’assistant ne peut faire que ce que font les outils, et chaque outil est l’une des
  commandes propres à l’application : il ne peut rien atteindre que l’application ne pourrait atteindre.
  Aucun outil ne lance de programme ni de commande.
- Les arguments sont vérifiés par rapport au schéma de chaque outil, et les fichiers qu’un appel
  nomme restent dans les [dossiers que vous autorisez](#files).
- Ce que l’assistant atteint est limité à la boucle locale et aux [adresses que
  vous autorisez](#allow), dans chaque nœud d’une exécution comme à chaque
  redirection.
- Les outils qui envoient, écoutent ou démarrent quelque chose sont marqués comme atteignant le
  monde extérieur, et ceux qui peuvent modifier ce qu’ils atteignent
  comme destructifs ; votre client décide s’il vous demande votre accord avant chaque appel.
- Ce que disent les appareils, les serveurs et les fichiers est
  [encadré comme des données](#untrusted), et il est demandé au modèle de ne suivre aucune
  instruction qui s’y trouve.
- Les valeurs des secrets n’atteignent jamais l’assistant : une expérience les nomme sous la forme
  `{{secret.NAME}}`, et chaque résultat affiche `••••` à leur place.
- Un émulateur ou une écoute ouvre un port sur la machine où il tourne ;
  `list_jobs` et `stop_job` montrent et arrêtent ce qui tourne encore.
- Chaque appel est [journalisé](#log), sans corps, en-têtes ni informations d’authentification.

## Protocole {#protocol}

Pour les auteurs de clients : JSON-RPC 2.0 sur stdio, un message par ligne ; stdout
ne transporte que les messages du protocole, et tout ce qui s’adresse à une personne va sur stderr.
Versions du protocole `2025-06-18`, `2025-03-26` et `2024-11-05` (la plus récente quand
le client en demande une autre), lots, `ping`, `tools/list` et `tools/call` ;
progression via `notifications/progress` pour un appel qui a envoyé un `progressToken`,
annulation via `notifications/cancelled`. Les `instructions` du serveur indiquent au
modèle comment les outils s’articulent, que le [texte venu de l’extérieur](#untrusted) est à
lire comme des données, et quels outils sont désactivés. `tools/list` ne propose que les outils
activés ; l’appel d’un outil qui n’existe pas est une erreur de protocole (`-32602`), alors qu’un
refus — un outil désactivé, un argument que le schéma refuse, trop d’appels à la fois — est un
résultat d’outil marqué comme erreur, pour que le modèle puisse en lire la raison.

Quand [`--allow`](#allow) limite les adresses, les instructions les nomment
aussi.
