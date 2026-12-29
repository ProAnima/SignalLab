---
title: "Installation et mises à jour"
description: "Installer l’application de bureau Signal Lab sous Windows ou Linux, vérifier un téléchargement, la tenir à jour et la désinstaller."
---

# Installation et mises à jour

Signal Lab est publié sur GitHub : chaque version publiée contient l’application de bureau pour Windows et
Linux, la ligne de commande `signallab` seule et une liste de sommes de contrôle. Pour l’exécuter sur un
serveur et l’utiliser plutôt depuis un navigateur, voir [Le serveur](../server/index.md).

## Que télécharger {#downloads}

Ouvrez la [dernière version publiée](https://github.com/ProAnima/SignalLab/releases/latest) et choisissez
le fichier de votre système. `<version>` est le numéro de la version, par exemple `[[version]]`.

| Fichier | Pour |
| --- | --- |
| `Signal-Lab-Setup-<version>.exe` | Windows 10 et 11, x64 : le programme d’installation |
| `Signal.Lab_<version>_amd64.deb` | Linux x86_64 : Debian, Ubuntu et leurs dérivées |
| `Signal.Lab-<version>-1.x86_64.rpm` | Linux x86_64 : Fedora, RHEL, openSUSE et leurs dérivées |
| `Signal.Lab_<version>_amd64.AppImage` | Linux x86_64, toute distribution, sans installation |
| `signallab-<version>-windows-x64.zip` | la ligne de commande seule, pour Windows |
| `signallab-<version>-linux-x64.tar.gz` | la ligne de commande seule, pour Linux |
| `SHA256SUMS.txt` | la somme de contrôle SHA-256 de chacun des fichiers ci-dessus |

Les fichiers `.sig` et `latest.json` qui les accompagnent servent au système de mise à jour de l’application ; vous
n’en avez pas besoin.

## Windows {#windows}

Signal Lab fonctionne sous Windows 10 et 11, x64. Il utilise le runtime WebView2, inclus dans
les deux (un Windows 10 à jour l’a). S’il manque, le programme d’installation le signale et propose
de l’installer depuis Microsoft, après en avoir vérifié la signature.

### Installer avec le programme d’installation {#windows-setup}

1. Lancez `Signal-Lab-Setup-<version>.exe`.
2. Si Windows SmartScreen indique qu’il a protégé votre ordinateur, choisissez **Informations complémentaires**, puis
   **Exécuter quand même** (voir [SmartScreen](#smartscreen) plus bas).
3. Le programme d’installation s’ouvre dans la langue de Windows quand c’est l’une des 11 langues de l’application,
   sinon en anglais ; le bouton de langue de sa barre de titre en change. Une langue choisie là devient aussi
   celle de l’application, une fois : ensuite, elle se change dans les paramètres de l’application.
4. Choisissez pour qui installer. **Pour moi seulement**, le choix par défaut, installe dans
   `%LOCALAPPDATA%\Programs\Signal Lab` et ne demande aucun droit d’administrateur. **Pour tous sur cet
   ordinateur** installe dans `C:\Program Files\Signal Lab` ; Windows demande une fois des droits
   d’administrateur, quand vous appuyez sur **Installer**.
5. Changez le dossier si vous en voulez un autre, choisissez les options — un raccourci sur le bureau,
   **Ajouter au PATH** et, pour tous, les règles de pare-feu —, puis **Installer**.
6. Une fois terminé, **Lancer Signal Lab** (activé sauf si vous le désactivez) démarre Signal Lab.

Lancer le programme d’installation d’une version plus récente par-dessus une version installée la met à jour sur
place : le programme d’installation affiche **Mettre à jour**, conserve le dossier, les personnes pour qui elle est
installée, les réglages et vos données, et ferme d’abord un Signal Lab en cours d’exécution.

### Ce que le programme d’installation ajoute {#windows-setup-adds}

En plus de l’application, le programme d’installation met en place la **ligne de commande** : `signallab.exe` est
placé à côté de l’application et, avec **Ajouter au PATH** (activé sauf si vous le désactivez), son dossier est
ajouté au `PATH` — le vôtre pour une installation pour vous seul, celui de l’ordinateur pour une installation pour
tous —, pour que `signallab` fonctionne dans chaque terminal que vous ouvrez ensuite. Voir
[La ligne de commande](../automation/cli.md). Le programme de désinstallation retire exactement ce dossier du
`PATH`.

Le Pare-feu Windows Defender ne laisse d’autres machines atteindre un programme que si une règle l’autorise, et
interroge la personne devant l’écran la première fois que le programme écoute ; un *Annuler* à ce moment-là
rejette sans bruit tout ce que les autres machines envoient.

- **Pour tous sur cet ordinateur**, le programme d’installation ajoute une règle de trafic entrant pour
  `signal-lab.exe` et une pour `signallab.exe`, *Signal Lab* et *Signal Lab (command line)*, sur les réseaux
  privés et de domaine — les réseaux publics restent fermés. C’est une option, activée sauf si vous la
  désactivez ; le programme de désinstallation supprime les règles.
- **Pour moi seulement**, il n’ajoute aucune règle : un programme d’installation sans droits d’administrateur ne
  peut pas modifier le pare-feu. L’application propose d’ajouter les règles, avec l’invite d’administrateur de
  Windows, la première fois que quelque chose écoute — voir
  [l’avertissement du pare-feu](interface.md#firewall-notice) —, et `signallab firewall allow` fait de même
  depuis un terminal.

Le trafic sur cet ordinateur lui-même (`127.0.0.1`) n’est jamais filtré : tout ce que vous faites en
boucle locale fonctionne sans aucune règle.

### Installations sans surveillance {#windows-unattended}

Le programme d’installation accepte ces options sur sa ligne de commande :

| Option | Effet |
| --- | --- |
| `/S` ou `--silent` | Installe ou met à jour sans fenêtre, sans rien demander. Un échec va sur la sortie d’erreur et dans le journal, `%TEMP%\signal-lab-setup.log`. |
| `--scope user` ou `--scope machine` | Pour la seule personne qui le lance (par défaut), ou pour tous sur cet ordinateur, ce qui demande des droits d’administrateur. Une mise à jour reste là où se trouve la copie qu’elle trouve. |
| `--dir "C:\Tools\Signal Lab"` | Installe dans ce dossier (une mise à jour conserve le dossier qu’elle trouve). `/D=C:\Tools\Signal Lab`, en dernier et sans guillemets, fonctionne aussi. |
| `--set desktop=off` | Active ou désactive une option : `desktop` (le raccourci), `path` (`signallab` dans le `PATH`), `firewall` (les règles, pour tous). Répétez-la pour en régler plusieurs. |
| `--no-firewall` ou `/NOFIREWALL` | Aucune règle de pare-feu, comme `--set firewall=off`. |
| `--lang ru` | La langue du programme d’installation, l’un des codes de langue de l’application. |

Il se termine avec l’un de ces codes :

| Code | Signification |
| --- | --- |
| `0` | Installé, mis à jour ou supprimé. |
| `1` | Quelque chose a échoué ; le journal dit quoi. |
| `2` | La ligne de commande est incorrecte : une option ou une valeur inconnue, ou une portée que le programme d’installation ne propose pas. |
| `4` | Le runtime WebView2 manque. Un programme d’installation silencieux ne télécharge jamais rien : installez d’abord le runtime. |
| `5` | Des droits d’administrateur étaient nécessaires et ont été refusés. |

Par exemple, une installation silencieuse dans un autre dossier, pour vous seul :

```powershell
.\Signal-Lab-Setup-[[version]].exe /S --dir "D:\Tools\Signal Lab"
```

Pour déployer Signal Lab sur un parc, lancez le même fichier pour tous sur chaque ordinateur, en tant
qu’administrateur ou depuis un outil de déploiement. Il n’y a pas de MSI :

```powershell
.\Signal-Lab-Setup-[[version]].exe --silent --scope machine --dir "C:\Program Files\Signal Lab"
```

### Venir de Signal Lab 1.3 ou antérieur {#windows-older}

Signal Lab 1.3 et les versions antérieures avaient un autre programme d’installation et un MSI. La mise à jour de
l’application, ou le lancement du nouveau programme d’installation, reprend ce qu’il trouve : il supprime
l’ancienne copie sans bruit avec son propre programme de désinstallation, en conservant vos réglages et vos
données, et installe la nouvelle version dans le même dossier pour les mêmes personnes :

- **Installé pour vous seul.** La copie est mise à jour là où elle est, `%LOCALAPPDATA%\Signal Lab`, avec ses
  raccourcis et son entrée du `PATH`.
- **Installé pour tous, ou depuis le MSI.** La copie est mise à jour dans `C:\Program Files\Signal Lab`,
  toujours pour tous : Windows demande une fois des droits d’administrateur. Les règles de pare-feu qu’elle avait
  sont gardées ; une copie installée depuis le MSI, qui n’en avait pas, n’en reçoit pas.

### SmartScreen {#smartscreen}

Le programme d’installation n’est pas encore signé numériquement : Windows SmartScreen ne connaît donc pas son
éditeur et peut arrêter l’installation avec un avertissement. Choisissez **Informations complémentaires**, vérifiez que le
fichier est bien celui que vous avez téléchargé depuis la page des versions publiées, puis choisissez **Exécuter quand même**. Pour être
sûr que le fichier n’a pas été modifié, [comparez-le d’abord à `SHA256SUMS.txt`](#checksums).

Les mises à jour de l’application elle-même sont signées et vérifiées séparément ; voir [Mises à jour](#updates).

## Vérifier un téléchargement {#checksums}

`SHA256SUMS.txt` liste la somme de contrôle SHA-256 de chaque fichier de la version, une par ligne,
suivie du nom du fichier. Téléchargez-le à côté du fichier et comparez.

Sous Windows, dans PowerShell :

```powershell
Get-FileHash .\Signal-Lab-Setup-[[version]].exe -Algorithm SHA256
Select-String "Signal-Lab-Setup-[[version]].exe" .\SHA256SUMS.txt
```

Les deux empreintes doivent être identiques (`Get-FileHash` l’affiche en majuscules ; la casse n’a pas
d’importance).

Sous Linux, dans le dossier qui contient les deux fichiers :

```bash
sha256sum --check --ignore-missing SHA256SUMS.txt
```

La commande affiche `OK` après chaque fichier trouvé. Tout autre résultat signifie que le téléchargement n’est pas le
fichier publié : téléchargez-le à nouveau.

## Linux {#linux}

L’application Linux est compilée pour x86_64 (sous Ubuntu 22.04) et nécessite WebKitGTK 4.1, le moteur
web avec lequel elle dessine sa fenêtre. Il n’existe pas de version pour processeurs Arm ; sur une machine Arm,
exécutez plutôt le [serveur](../server/index.md).

### Le paquet .deb {#linux-deb}

```bash
sudo apt install ./Signal.Lab_[[version]]_amd64.deb
```

`apt` installe en même temps ce dont le paquet a besoin. Le paquet place aussi la ligne de
commande dans `/usr/bin/signallab`.

### Le paquet .rpm {#linux-rpm}

```bash
sudo dnf install ./Signal.Lab-[[version]]-1.x86_64.rpm
```

Sous openSUSE, utilisez `sudo zypper install` avec le même fichier. Comme le `.deb`, le paquet
place la ligne de commande dans `/usr/bin/signallab`.

### L’AppImage {#linux-appimage}

L’AppImage s’exécute sans installation :

```bash
chmod +x Signal.Lab_[[version]]_amd64.AppImage
./Signal.Lab_[[version]]_amd64.AppImage
```

Elle n’inclut pas la ligne de commande `signallab` ; prenez-la dans
l’[archive de la ligne de commande](#cli-archives) si vous en avez besoin.

### Le pare-feu sous Linux {#linux-firewall}

Sous Linux, l’application n’affiche aucun avertissement de pare-feu : `ufw` et `firewalld` fonctionnent par port, pas par
programme. Si l’un d’eux est actif et que d’autres machines doivent atteindre un moniteur, un écouteur, un
émulateur ou un relais, ouvrez-y son port, par exemple :

```bash
sudo ufw allow 9000/udp
```

Le trafic en boucle locale n’est pas concerné.

## La ligne de commande seule {#cli-archives}

Les programmes d’installation de bureau apportent `signallab` avec eux. Pour une machine sans l’application — un
agent de build, un serveur, un PC de laboratoire —, chaque version publiée contient aussi la ligne de commande seule :

- `signallab-<version>-windows-x64.zip` contient `signallab.exe` et la licence.
- `signallab-<version>-linux-x64.tar.gz` contient `signallab` et la licence.

Décompressez-la dans un dossier de votre `PATH`. Sous Linux :

```bash
tar -xzf signallab-[[version]]-linux-x64.tar.gz signallab
sudo install signallab /usr/local/bin/
signallab version
```

L’image Docker du serveur la contient aussi. Pour l’utiliser : [La ligne de commande](../automation/cli.md).

## Mises à jour {#updates}

### L’application de bureau {#updates-desktop}

L’application de bureau se met à jour à partir des versions publiées uniquement, et seulement quand vous le décidez.

- **Elle vérifie une fois par jour.** Avec l’option [[ui:settings.updates.auto.label]] activée (elle l’est par défaut), l’application
  cherche une version plus récente peu après son démarrage si la dernière recherche date d’un jour ou
  plus, puis à nouveau chaque fois qu’un jour s’est écoulé pendant qu’elle tourne. Désactivez-la dans les
  paramètres, sous [[ui:settings.section.updates]], pour que l’application cesse de chercher
  d’elle-même.
- **Vous pouvez vérifier tout de suite.** Ouvrez les paramètres (l’engrenage de l’en-tête, ou
  <kbd>Ctrl</kbd>+<kbd>,</kbd>) et appuyez sur [[ui:settings.updates.check]] sous
  [[ui:settings.section.updates]].
- **Ce qu’envoie la vérification.** Elle demande au service de mise à jour du studio (`hub.proanima.net`)
  quelle version cette installation doit recevoir, et ne va voir la dernière version publiée sur GitHub que lorsque
  ce service est injoignable. La requête contient la version de l’application, le système
  et le type de processeur, ainsi qu’un nombre aléatoire créé pour cette installation, qui permet à une nouvelle
  version d’atteindre d’abord une partie des installations. Rien qui vous désigne, vous ou cet ordinateur, n’est
  envoyé.
- **Quand une version est trouvée**, la console le signale et l’en-tête affiche un bouton de mise à jour
  qui ouvre les paramètres à [[ui:settings.section.updates]]. Là, [[ui:update.whats_new]] affiche les notes de version.
- **Rien ne s’installe tant que vous ne cliquez pas.** Appuyez sur [[ui:update.install]] (quand des tâches sont
  en cours, le bouton indique qu’il va les arrêter). Signal Lab enregistre tout ce qui est encore
  en attente, arrête toutes les tâches en cours, télécharge la mise à jour et vérifie sa signature
  avec la clé intégrée à l’application — une mise à jour qui n’est pas signée par le processus de publication
  est refusée —, puis l’installe et redémarre dans la nouvelle version.

Sous Windows, la mise à jour lance le programme d’installation sans fenêtre : il conserve votre dossier, vos réglages,
votre `PATH` et vos règles de pare-feu, et démarre la nouvelle version. Sous Linux, elle remplace l’AppImage, ou installe le nouveau paquet `.deb` ou
`.rpm` — pour un paquet, le système vous demande d’abord votre mot de passe.

Les préversions et les brouillons ne sont jamais proposés. Pour qu’aucune installation d’une machine ne
cherche d’elle-même — quand le service informatique déploie lui-même les mises à jour, par exemple —, définissez la variable d’environnement
`SIGNALLAB_NO_UPDATE_CHECK` avec n’importe quelle valeur ; [[ui:settings.updates.check]] fonctionne toujours quand on appuie dessus.
Les versions de développement ne cherchent jamais d’elles-mêmes.

L’application n’envoie des statistiques d’utilisation anonymes que si vous l’acceptez. La
dernière étape du premier lancement vous le demande, avec [[ui:consent.yes]] et
[[ui:consent.no]], et rien n’est envoyé avant votre réponse. Changez votre réponse avec
[[ui:settings.statistics.enabled.label]] sous [[ui:settings.section.privacy]] dans
[[ui:settings.title]] ; leur contenu
est décrit dans [Ce que Signal Lab envoie vers l’extérieur](../server/security.md#stats).
`SIGNALLAB_NO_UPDATE_CHECK` les désactive aussi.

Sous Windows, l’installateur pose la question en premier, avec une case au-dessus
d’*Installer*, cochée tant que vous ne la décochez pas. Laissée cochée, elle vaut votre
accord et l’application ne redemande pas. Décochée, rien n’est envoyé et l’application
demande une fois. Un refus déjà donné dans l’application est conservé.

### Un serveur {#updates-server}

Un serveur, et la page qu’un navigateur affiche depuis celui-ci, se mettent à jour avec leur image Docker, jamais
d’eux-mêmes : les paramètres l’indiquent sous [[ui:settings.section.updates]]. Pour en mettre
un à jour : [Le serveur](../server/index.md).

## Désinstallation {#uninstall}

**Windows.** Ouvrez *Paramètres → Applications → Applications installées*, trouvez Signal Lab et choisissez
*Désinstaller*. La fenêtre du programme d’installation s’ouvre : elle retire `signallab.exe` du `PATH` et supprime
tout ce qu’il a installé, y compris les règles de pare-feu d’une copie pour tous. Une case, décochée sauf si vous
la cochez, supprime aussi les réglages propres à l’application — la langue, la taille des volets, l’écran où vous
étiez, les dernières valeurs saisies dans les écrans —, pas vos fichiers. Dans une copie pour vous seul, les
règles de pare-feu ajoutées par l’avertissement de l’application restent, car les supprimer demande des droits
d’administrateur ; elles désignent un programme qui n’existe plus, et *Sécurité Windows → Pare-feu et protection
du réseau → Paramètres avancés → Règles de trafic entrant* les supprime (*Signal Lab* et
*Signal Lab (command line)*). Sans fenêtre :

```powershell
& "$env:LOCALAPPDATA\Programs\Signal Lab\uninstall.exe" --uninstall /S
```

Pour tous, le programme de désinstallation est `C:\Program Files\Signal Lab\uninstall.exe`, lancé en tant
qu’administrateur.

`--remove-data` supprime aussi les réglages.

**Linux.** Supprimez le paquet avec le gestionnaire de paquets qui l’a installé, ou supprimez
le fichier AppImage.

Ni l’un ni l’autre ne touche à votre **dossier de données** : les expériences, les bibliothèques de signaux et d’émulateurs, les
rapports d’exécution et les exports restent dans `Documents/SignalLab`, dans votre dossier personnel. Supprimez ce dossier
vous-même si vous voulez qu’ils disparaissent.

## Où sont vos données {#data}

Tout ce que vous créez est conservé sous forme de fichiers ordinaires dans un seul dossier, `Documents/SignalLab`, dans votre
dossier personnel, sous Windows comme sous Linux : l’expérience en cours, la bibliothèque de signaux, la
bibliothèque d’émulateurs, les rapports d’exécution, les exports et les captures de l’Inspecteur. Chaque fichier et son format
sont décrits dans [Fichiers et dossiers](../reference/files.md).

## L’exécuter comme serveur {#server}

Pour utiliser Signal Lab depuis un navigateur — sur un PC de laboratoire à côté des équipements, sur un boîtier Linux, dans
Docker —, voir [Le serveur](../server/index.md). Sur une machine Linux avec Docker, une seule
commande l’installe et le démarre.
