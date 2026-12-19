---
title: Vérifications de sécurité des API
description: Vérifiez qu'une API que vous avez le droit de tester fait ce qu'elle doit — accès par rôle, ce qu'une réponse expose, limites de débit, falsification de requête côté serveur et en-têtes de sécurité — avec des nœuds d'expérience et trois modèles de départ.
---

# Vérifications de sécurité des API

Une expérience peut vérifier la sécurité d'une API comme n'importe quoi d'autre :
envoyer les requêtes, puis juger ce qui revient. Signal Lab ne part pas à la
recherche de failles — ce n'est pas un scanner. Vous dites ce que l'API doit faire
pour qui, et une exécution prouve que c'est bien le cas, à chaque fois, dans
l'éditeur, en ligne de commande ou en CI.

::: warning
Ne vérifiez que des API qui vous appartiennent ou que vous avez le droit de tester.
Les modèles de départ pointent vers la boucle locale ; changez leurs paramètres pour
votre propre environnement de test, jamais pour l'hôte de quelqu'un d'autre.
:::

## Ce que chaque vérification détecte {#map}

| À détecter | Utiliser | OWASP API Security Top 10 (2023) |
| --- | --- | --- |
| Un utilisateur qui atteint les objets d'un autre, ou une fonction réservée à un autre rôle | [[ui:exp.templateAccess]], exécuté avec une matrice | API1 Broken Object Level Authorization, API5 Broken Function Level Authorization |
| Une réponse qui porte des champs qu'elle ne devrait pas, ou qui renvoie des champs que le client ne devrait pas fixer | [[ui:exp.node.assert_schema]] avec `"additionalProperties": false` | API3 Broken Object Property Level Authorization |
| Aucune limite à la vitesse à laquelle un client peut appeler | [[ui:exp.templateRateLimit]] — une charge, puis une vérification de 429 et de `Retry-After` | API4 Unrestricted Resource Consumption |
| Le serveur qui récupère une URL qu'on lui a remise | [[ui:exp.templateSsrf]] — une attente qui ne doit rien entendre | API7 Server Side Request Forgery |
| HSTS, nosniff ou CSP absents, CORS qui fait confiance à n'importe quelle origine avec identifiants, cookies sans leurs indicateurs | [[ui:exp.node.assert_security]] | API8 Security Misconfiguration |

Ouvrez les modèles sous [[ui:exp.templates]], ou exécutez-les par leur nom :
`signallab run ssrf-canary`.

## Accès par rôle {#access}

[[ui:exp.templateAccess]] envoie trois fois la même requête en même temps — en tant
qu'administrateur, en tant qu'utilisateur ordinaire et sans identifiants — et compare
chaque statut à ce que ce rôle devrait obtenir. Les jetons sont des secrets,
`{{secret.ADMIN_TOKEN}}` et `{{secret.USER_TOKEN}}`, si bien qu'ils n'apparaissent
jamais dans une étape, un rapport ou l'Inspecteur ([Données et modèles](data.md#secrets)).

| Paramètre | Quoi | Défaut |
| --- | --- | --- |
| `api` | L'URL de base de l'API | `http://127.0.0.1:8080` |
| `path` | Le chemin de la requête | `/users/1/orders` |
| `admin`, `user`, `guest` | Le statut que chaque rôle devrait obtenir | `200`, `200`, `401` |

Une exécution vérifie un chemin. Une matrice en vérifie beaucoup : une ligne par objet
ou par fonction, avec le statut que chaque rôle devrait obtenir. L'objet d'un autre
utilisateur doit être refusé à l'utilisateur (niveau objet) ; la fonction d'un
administrateur doit être refusée à tous les autres (niveau fonction).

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

Chaque ligne est une exécution à part, nommée par ses valeurs dans le résumé et dans
le rapport JUnit. Voir [Une matrice d'exécutions](../automation/cli.md#matrix).

## Ce qu'une réponse expose {#schema}

Un nœud [[ui:exp.node.assert_schema]] placé après une requête [[ui:exp.node.http]]
vérifie le JSON de la réponse par rapport à un schéma de ce que l'API devrait
renvoyer. Écrivez les champs qu'elle peut renvoyer, et `"additionalProperties": false`
sur chaque objet :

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

Une réponse avec `password_hash` ou `is_admin` échoue, et les verdicts nomment chaque
champ par son pointeur JSON : `/password_hash`, `/owner/email`. Pour chercher une
affectation en masse, envoyez un champ que le client ne devrait pas fixer —
`"is_admin": true` dans le corps d'une requête — et vérifiez que la réponse ne le
prend pas. Voir [Schéma JSON](nodes.md#node-assert_schema).

## Limites de débit {#rate-limit}

[[ui:exp.templateRateLimit]] envoie une rafale sous [charge](load.md) — 20 requêtes
par seconde pendant une seconde, 4 à la fois — contre une API émulée qui en accepte
cinq, avec le seuil `error_rate > 0` : la rafale doit rencontrer des refus. Une
requête de plus doit alors recevoir 429, avec un `Retry-After` d'au moins une seconde.

Pointez `api` vers votre propre service et retirez l'émulateur pour vérifier la vraie
limite ; augmentez le débit et la durée jusqu'à ce que la limite doive s'appliquer.
Les seuils d'une charge décident si l'étape réussit ; voir
[Tests de charge](load.md#thresholds).

## Falsification de requête côté serveur {#canary}

[[ui:exp.templateSsrf]] demande à une API de récupérer une URL — `POST {{api}}/fetch`
avec `{"url": "{{canary}}/latest/meta-data/"}` — où l'URL est un service interne
émulé sur la boucle locale, qui tient lieu de métadonnées d'un cloud. Un
[[ui:exp.node.wait_http]] sur la même adresse n'attend aucune requête : si l'API
récupère jamais l'URL, l'attente capte la requête et l'exécution échoue, en nommant
la méthode, le chemin et qui l'a envoyée.

| Paramètre | Quoi | Défaut |
| --- | --- | --- |
| `api` | L'API qui prend une URL | `http://127.0.0.1:8080` |
| `canary` | L'adresse sur laquelle l'attente et l'émulateur écoutent | `http://127.0.0.1:18199` |

Changez la requête pour celle où votre API prend une URL — un avatar à télécharger,
un webhook à appeler, un document à importer. Le même canari capte un rappel injecté :
donnez au système sous test l'adresse du canari partout où il ne devrait jamais
appeler. Voir [Un canari](nodes.md#canary).

## En-têtes de sécurité {#headers}

Un nœud [[ui:exp.node.assert_security]] placé après une requête juge HSTS, nosniff,
CSP, CORS et les indicateurs de cookies, chaque règle donnant un verdict à part. Pour
éprouver CORS, mettez une origine étrangère sur la requête qui précède :

1. Sur le nœud [[ui:exp.node.http]], ajoutez l'en-tête `Origin` avec
   `https://attacker.example`.
2. Après lui, ajoutez [[ui:exp.node.assert_security]].
3. Exécutez. Une API qui répond à cette origine par
   `Access-Control-Allow-Origin: https://attacker.example` et
   `Access-Control-Allow-Credentials: true` échoue à la règle.

Une règle qui ne s'applique pas — HSTS en http simple, CORS sans `Origin`, cookies
quand il n'y en a aucun — est sans objet, et ne fait pas échouer l'étape. Voir
[En-têtes de sécurité](nodes.md#node-assert_security).

## Résultats {#results}

Chaque vérification est une étape comme une autre : elle réussit ou fait échouer
l'exécution, la chronologie la montre, et le rapport de l'exécution la conserve. Une
vérification de schéma ou de sécurité conserve aussi ses verdicts — règle, état,
raison et valeurs lues — sur son étape, dans le rapport et dans le JSON de
`signallab run --json` ; la ligne de commande et le rapport JUnit listent une ligne
par verdict, tout comme la réponse de [`run_experiment`](../automation/mcp.md#tools-experiments) à un assistant. Après une exécution, sélectionnez le nœud pour les voir sous
[[ui:exp.verdicts]].
