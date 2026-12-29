---
title: Instalación y actualizaciones
description: Instala la aplicación de escritorio Signal Lab en Windows o Linux, comprueba una descarga, mantenla al día y vuelve a quitarla.
---

# Instalación y actualizaciones

Signal Lab se publica en GitHub: cada versión incluye la aplicación de escritorio para Windows y
Linux, la línea de comandos `signallab` por separado y una lista de sumas de comprobación. Para
ejecutarlo en un servidor y usarlo desde un navegador, consulta [El servidor](../server/index.md).

## Qué descargar {#downloads}

Abre la [última versión](https://github.com/ProAnima/SignalLab/releases/latest) y elige el
archivo para tu sistema. `<version>` es el número de la versión, por ejemplo `[[version]]`.

| Archivo | Para |
| --- | --- |
| `Signal-Lab-Setup-<version>.exe` | Windows 10 y 11, x64: el instalador |
| `Signal.Lab_<version>_amd64.deb` | Linux x86_64: Debian, Ubuntu y sus derivadas |
| `Signal.Lab-<version>-1.x86_64.rpm` | Linux x86_64: Fedora, RHEL, openSUSE y sus derivadas |
| `Signal.Lab_<version>_amd64.AppImage` | Linux x86_64, cualquier distribución, sin instalar |
| `signallab-<version>-windows-x64.zip` | solo la línea de comandos, para Windows |
| `signallab-<version>-linux-x64.tar.gz` | solo la línea de comandos, para Linux |
| `SHA256SUMS.txt` | la suma de comprobación SHA-256 de cada archivo anterior |

Los archivos `.sig` y `latest.json` que los acompañan son para el actualizador de la propia
aplicación; no los necesitas.

## Windows {#windows}

Signal Lab funciona en Windows 10 y 11, x64. Usa el entorno de ejecución WebView2, que forma parte
de ambos (un Windows 10 actualizado lo tiene). Si falta, el instalador lo dice y se ofrece a
instalarlo desde Microsoft, después de comprobar su firma.

### Instalar con el instalador {#windows-setup}

1. Ejecuta `Signal-Lab-Setup-<version>.exe`.
2. Si Windows SmartScreen dice que ha protegido tu equipo, elige **Más información** y luego
   **Ejecutar de todas formas** (consulta [SmartScreen](#smartscreen) más abajo).
3. El instalador se abre en el idioma de tu Windows cuando es uno de los 11 de la aplicación y,
   si no, en inglés; el botón de idioma de su barra de título lo cambia. Un idioma que elijas ahí
   pasa a ser también el idioma de la aplicación, una vez: a partir de entonces se cambia en los
   ajustes de la aplicación.
4. Elige para quién es. **Solo para mí**, la opción predeterminada, instala en
   `%LOCALAPPDATA%\Programs\Signal Lab` y no pide derechos de administrador. **Para todos en este
   equipo** instala en `C:\Program Files\Signal Lab`; Windows pide derechos de administrador una
   vez, cuando pulsas **Instalar**.
5. Cambia la carpeta si quieres otra, elige las opciones (un acceso directo en el escritorio,
   **Añadir a PATH** y, para todos, las reglas de firewall) y luego **Instalar**.
6. Cuando termina, **Abrir Signal Lab** (activado salvo que lo desactives) inicia la aplicación.

Ejecutar el instalador de una versión más reciente sobre una ya instalada la actualiza en el mismo
lugar: el instalador dice **Actualizar**, conserva la carpeta, para quién está instalada, los
ajustes y tus datos, y antes cierra Signal Lab si está en marcha.

### Qué añade el instalador {#windows-setup-adds}

Además de la aplicación, el instalador coloca la **línea de comandos**: `signallab.exe` se coloca
junto a la aplicación y, con **Añadir a PATH** (activado salvo que lo desactives), su carpeta se
añade al `PATH` (el tuyo si es solo para ti, el del equipo si es para todos), así que `signallab`
funciona en cada terminal que abras después. Consulta [La línea de comandos](../automation/cli.md).
El desinstalador vuelve a quitar del `PATH` exactamente esa carpeta.

El Firewall de Windows Defender deja que otros equipos lleguen a un programa solo cuando una regla
lo permite, y pregunta a la persona que está frente a la pantalla la primera vez que el programa
escucha; un *Cancelar* ahí descarta en silencio todo lo que envíen otros equipos.

- **Para todos en este equipo**, el instalador añade una regla de entrada para `signal-lab.exe` y
  otra para `signallab.exe`, *Signal Lab* y *Signal Lab (command line)*, en redes privadas y de
  dominio; las redes públicas siguen cerradas. Es una opción, activada salvo que la desactives; el
  desinstalador elimina las reglas.
- **Solo para mí**, no añade ninguna regla: un instalador sin derechos de administrador no puede
  cambiar el firewall. La aplicación se ofrece a añadir las reglas, con el propio aviso de
  administrador de Windows, la primera vez que algo escucha (consulta
  [el aviso del firewall](interface.md#firewall-notice)), y `signallab firewall allow` hace lo
  mismo desde un terminal.

El tráfico dentro de este mismo equipo (`127.0.0.1`) nunca se filtra, así que todo lo que haces en
loopback funciona sin ninguna regla.

### Instalaciones desatendidas {#windows-unattended}

El instalador acepta estos modificadores en su línea de comandos:

| Modificador | Qué hace |
| --- | --- |
| `/S` o `--silent` | Instala o actualiza sin ventana, sin preguntar nada. Un fallo va a la salida de errores y al registro, `%TEMP%\signal-lab-setup.log`. |
| `--scope user` o `--scope machine` | Solo para quien lo ejecuta (predeterminado), o para todos en este equipo, lo que necesita derechos de administrador. Una actualización se queda donde está la copia que encuentra. |
| `--dir "C:\Tools\Signal Lab"` | Instala en esta carpeta (una actualización conserva la carpeta que encontró). `/D=C:\Tools\Signal Lab`, al final y sin comillas, también funciona. |
| `--set desktop=off` | Activa o desactiva una opción: `desktop` (el acceso directo), `path` (`signallab` en el `PATH`), `firewall` (las reglas, para todos). Repítelo para varias. |
| `--no-firewall` o `/NOFIREWALL` | Sin reglas de firewall, lo mismo que `--set firewall=off`. |
| `--lang ru` | El idioma del instalador, uno de los códigos de idioma de la aplicación. |

Termina con uno de estos códigos:

| Código | Significado |
| --- | --- |
| `0` | Instalado, actualizado o eliminado. |
| `1` | Algo ha fallado; el registro dice qué. |
| `2` | La línea de comandos es incorrecta: un modificador u opción desconocidos, o un ámbito que el instalador no ofrece. |
| `4` | Falta el entorno de ejecución WebView2. Un instalador silencioso nunca descarga nada: instala primero el entorno de ejecución. |
| `5` | Hacían falta derechos de administrador y se denegaron. |

Por ejemplo, una instalación silenciosa en otra carpeta, solo para ti:

```powershell
.\Signal-Lab-Setup-[[version]].exe /S --dir "D:\Tools\Signal Lab"
```

Para desplegar Signal Lab en muchos equipos, ejecuta el mismo archivo para todos en cada equipo,
como administrador o desde una herramienta de despliegue. No hay MSI:

```powershell
.\Signal-Lab-Setup-[[version]].exe --silent --scope machine --dir "C:\Program Files\Signal Lab"
```

### Si vienes de Signal Lab 1.3 o anterior {#windows-older}

Signal Lab 1.3 y anteriores tenían otro instalador y un MSI. La actualización de la aplicación, o
ejecutar el nuevo instalador, se hace cargo de lo que encuentra: quita la copia antigua en silencio
con su propio desinstalador, conservando tus ajustes y datos, e instala la nueva versión en la
misma carpeta para las mismas personas:

- **Instalado solo para ti.** La copia se actualiza donde está, `%LOCALAPPDATA%\Signal Lab`, con
  sus accesos directos y su entrada del `PATH`.
- **Instalado para todos, o desde el MSI.** La copia se actualiza en `C:\Program Files\Signal Lab`,
  todavía para todos: Windows pide derechos de administrador una vez. Las reglas de firewall que
  tenía se conservan; una copia del MSI, que no tenía ninguna, no recibe ninguna.

### SmartScreen {#smartscreen}

El instalador aún no tiene firma de código, así que Windows SmartScreen no conoce a su editor
y puede detener la instalación con una advertencia. Elige **Más información**, comprueba que el
archivo es el que descargaste de la página de versiones y luego elige **Ejecutar de todas formas**.
Para asegurarte de que el archivo no ha cambiado, [compáralo antes con `SHA256SUMS.txt`](#checksums).

Las actualizaciones de la propia aplicación están firmadas y se comprueban por separado; consulta
[Actualizaciones](#updates).

## Comprobar una descarga {#checksums}

`SHA256SUMS.txt` enumera la suma de comprobación SHA-256 de cada archivo de la versión, una por
línea, seguida del nombre del archivo. Descárgalo junto al archivo y compara.

En Windows, en PowerShell:

```powershell
Get-FileHash .\Signal-Lab-Setup-[[version]].exe -Algorithm SHA256
Select-String "Signal-Lab-Setup-[[version]].exe" .\SHA256SUMS.txt
```

Los dos hashes deben coincidir (`Get-FileHash` lo muestra en mayúsculas; las mayúsculas y
minúsculas no importan).

En Linux, en la carpeta que contiene ambos archivos:

```bash
sha256sum --check --ignore-missing SHA256SUMS.txt
```

Muestra `OK` tras cada archivo que encontró. Cualquier otra cosa significa que la descarga no es
el archivo publicado: vuelve a descargarlo.

## Linux {#linux}

La aplicación para Linux está compilada para x86_64 (en Ubuntu 22.04) y necesita WebKitGTK 4.1, la
vista web con la que dibuja su ventana. No hay compilación para procesadores Arm; en un equipo Arm,
ejecuta el [servidor](../server/index.md).

### El paquete .deb {#linux-deb}

```bash
sudo apt install ./Signal.Lab_[[version]]_amd64.deb
```

`apt` instala junto con él lo que el paquete necesita. El paquete también coloca la línea de
comandos en `/usr/bin/signallab`.

### El paquete .rpm {#linux-rpm}

```bash
sudo dnf install ./Signal.Lab-[[version]]-1.x86_64.rpm
```

En openSUSE, usa `sudo zypper install` con el mismo archivo. Como el `.deb`, el paquete coloca la
línea de comandos en `/usr/bin/signallab`.

### El AppImage {#linux-appimage}

El AppImage se ejecuta sin instalar:

```bash
chmod +x Signal.Lab_[[version]]_amd64.AppImage
./Signal.Lab_[[version]]_amd64.AppImage
```

No incluye la línea de comandos `signallab`; tómala del
[archivo de la línea de comandos](#cli-archives) si la necesitas.

### El firewall en Linux {#linux-firewall}

En Linux la aplicación no muestra ningún aviso del firewall: `ufw` y `firewalld` funcionan por
puerto, no por programa. Si uno de ellos está activo y otros equipos deben llegar a un monitor, una
escucha, un emulador o un relé, abre allí su puerto, por ejemplo:

```bash
sudo ufw allow 9000/udp
```

El tráfico de loopback no se ve afectado.

## La línea de comandos por separado {#cli-archives}

Los instaladores de escritorio traen `signallab` consigo. Para un equipo sin la aplicación (un
agente de compilación, un servidor, un PC del laboratorio), cada versión incluye también la línea
de comandos por separado:

- `signallab-<version>-windows-x64.zip` contiene `signallab.exe` y la licencia.
- `signallab-<version>-linux-x64.tar.gz` contiene `signallab` y la licencia.

Descomprímelo en una carpeta de tu `PATH`. En Linux:

```bash
tar -xzf signallab-[[version]]-linux-x64.tar.gz signallab
sudo install signallab /usr/local/bin/
signallab version
```

La imagen de Docker del servidor también la contiene. Cómo usarla: [La línea de comandos](../automation/cli.md).

## Actualizaciones {#updates}

### La aplicación de escritorio {#updates-desktop}

La aplicación de escritorio se actualiza solo a partir de versiones publicadas, y solo cuando tú
lo indicas.

- **Busca una vez al día.** Con la opción [[ui:settings.updates.auto.label]] activada (lo está por defecto), la
  aplicación busca una versión más reciente poco después de iniciarse, si la última búsqueda fue
  hace un día o más, y otra vez cada vez que pasa otro día mientras está abierta. Desactívala en
  los ajustes, en [[ui:settings.section.updates]], para que deje de buscar por su cuenta.
- **Puedes buscar ahora.** Abre los ajustes (el engranaje de la cabecera, o
  <kbd>Ctrl</kbd>+<kbd>,</kbd>) y pulsa [[ui:settings.updates.check]] en la sección
  [[ui:settings.section.updates]].
- **Qué envía la búsqueda.** Pregunta al servicio de actualizaciones del estudio
  (`hub.proanima.net`) qué versión debe recibir esta instalación, y solo acude a la última versión
  de GitHub cuando no puede llegar a ese servicio. La solicitud lleva la versión de la aplicación,
  el sistema y el tipo de procesador, y un número aleatorio creado para esta instalación, que
  permite que una nueva versión llegue primero a una parte de las instalaciones. No se envía nada
  que te identifique a ti ni a este equipo.
- **Cuando se encuentra una versión**, la consola lo indica y la cabecera muestra un botón de
  actualización que abre los ajustes en [[ui:settings.section.updates]]. Allí, [[ui:update.whats_new]] muestra las notas de la versión.
- **No se instala nada hasta que haces clic.** Pulsa [[ui:update.install]] (si hay tareas en
  curso, el botón avisa de que las detendrá). Signal Lab guarda todo lo que aún está pendiente,
  detiene todas las tareas en curso, descarga la actualización y comprueba su firma con la clave
  integrada en la aplicación (se rechaza una actualización que no haya firmado el proceso de
  publicación), y luego la instala y se reinicia en la nueva versión.

En Windows la actualización ejecuta el instalador sin ventana: conserva tu carpeta, los ajustes,
el `PATH` y las reglas de firewall, e inicia la nueva versión. En Linux sustituye el AppImage o instala el nuevo paquete `.deb` o
`.rpm`; con un paquete, el sistema pide antes tu contraseña.

Nunca se ofrecen versiones preliminares ni borradores. Para que ninguna instalación de un equipo
busque por su cuenta (cuando TI despliega las actualizaciones por sí mismo, por ejemplo), define la
variable de entorno `SIGNALLAB_NO_UPDATE_CHECK` con cualquier valor; [[ui:settings.updates.check]] sigue
funcionando al pulsarlo. Las compilaciones de desarrollo nunca buscan por su cuenta.

La aplicación envía estadísticas de uso anónimas solo si estás de acuerdo. El último paso
del primer inicio lo pregunta, con [[ui:consent.yes]] y [[ui:consent.no]], y no se envía
nada antes de que respondas. Cambia tu respuesta con [[ui:settings.statistics.enabled.label]]
en [[ui:settings.section.privacy]], dentro de [[ui:settings.title]]; lo que contienen las
estadísticas está en
[Qué envía Signal Lab al exterior](../server/security.md#stats).
`SIGNALLAB_NO_UPDATE_CHECK` también las desactiva.

En Windows pregunta primero el instalador, con una casilla encima de *Instalar* que está
marcada hasta que la desmarques. Si la dejas marcada, es tu sí, y la aplicación no
vuelve a preguntar. Si la desmarcas, no se envía nada y la aplicación pregunta una vez.
Un no que hayas dado antes en la aplicación se conserva.

### Un servidor {#updates-server}

Un servidor, y la página que un navegador muestra desde él, se actualiza con su imagen de Docker,
nunca por su cuenta: los ajustes lo indican en [[ui:settings.section.updates]]. Cómo actualizar
uno: [El servidor](../server/index.md).

## Desinstalar {#uninstall}

**Windows.** Abre *Configuración → Aplicaciones → Aplicaciones instaladas*, busca Signal Lab y
elige *Desinstalar*. Se abre la ventana del instalador: quita `signallab.exe` del `PATH` y elimina
todo lo que instaló, incluidas las reglas de firewall de una copia para todos. Una casilla,
desactivada salvo que la marques, elimina también los ajustes propios de la aplicación (el idioma,
el tamaño de los paneles, la pantalla en la que estabas, los últimos valores escritos en las
pantallas), no tus archivos. En una copia solo para ti, las reglas de firewall que añadió el aviso
de la aplicación se quedan, porque quitarlas necesita derechos de administrador; nombran un
programa que ya no existe, y *Seguridad de Windows → Firewall y protección de red → Configuración
avanzada → Reglas de entrada* las elimina (*Signal Lab* y *Signal Lab (command line)*). Sin
ventana:

```powershell
& "$env:LOCALAPPDATA\Programs\Signal Lab\uninstall.exe" --uninstall /S
```

Para todos, el desinstalador es `C:\Program Files\Signal Lab\uninstall.exe`, ejecutado como
administrador.

`--remove-data` elimina también los ajustes.

**Linux.** Quita el paquete con el gestor de paquetes con el que lo instalaste, o borra el archivo
AppImage.

Ninguno de los dos toca tu **carpeta de datos**: los experimentos, las bibliotecas de señales y de
emuladores, los informes de ejecución y las exportaciones se quedan en `Documents/SignalLab`, en tu
carpeta personal. Borra tú esa carpeta si quieres eliminarlos.

## Dónde se guardan tus datos {#data}

Todo lo que creas se guarda como archivos normales en una sola carpeta, `Documents/SignalLab`, en
tu carpeta personal, tanto en Windows como en Linux: el experimento actual, la biblioteca de
señales, la biblioteca de emuladores, los informes de ejecución, las exportaciones y las capturas
del Inspector. Cada archivo y su formato se describen en [Archivos y carpetas](../reference/files.md).

## Ejecutarlo como servidor {#server}

Para usar Signal Lab desde un navegador (en un PC del laboratorio junto a los equipos, en un
equipo Linux, en Docker), consulta [El servidor](../server/index.md). En un equipo Linux con
Docker, un solo comando lo instala y lo inicia.
