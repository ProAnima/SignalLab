---
title: The window
description: Find your way around Signal Lab's window — the sidebar's screens, the header, the console and the Inspector, the signal palette, panes, tooltips and languages.
---

# The window

Signal Lab's window has four parts: the **sidebar** on the left lists the screens, the
**header** along the top holds what applies everywhere, the **screen** you chose fills
the middle, and the **bottom panel** shows the console, the running jobs and the
Inspector. The desktop app and a server's page in a browser look the same; the few
differences are in [In a browser](#browser).

## The sidebar {#sidebar}

Each screen is a tool of its own. Click one to open it:

| Screen | What it is for |
| --- | --- |
| [[ui:nav.experiment]] | Build test flows on a canvas, run them and read each run step by step. [Experiments](../experiments/index.md) |
| [[ui:nav.signals]] | The signal library: named messages in folders, to edit and send again. [Signals](../tools/signals.md) |
| [[ui:nav.emulators]] | Mock HTTP APIs, OSC, UDP and TCP devices and MQTT brokers that answer by rules. [Emulators](../tools/emulators.md) |
| [[ui:nav.osc]] | Send OSC messages, monitor a port, drive a waveform into an endpoint. [OSC](../protocols/osc.md) |
| [[ui:nav.mqtt]] | Connect to a broker, see every topic it holds, publish and clear retained values. [MQTT](../protocols/mqtt.md) |
| [[ui:nav.broadcast]] | Send to many hosts at once — a list, broadcast, multicast, a subnet sweep — and listen for who answers. [Broadcast and discovery](../protocols/broadcast.md) |
| [[ui:nav.http]] | One request and its whole response, then a load burst against the same endpoint. [HTTP](../protocols/http.md) |
| [[ui:nav.ws]] | Connect to a WebSocket service, send text or bytes, read every message. [WebSocket](../protocols/websocket.md) |
| [[ui:nav.netsim]] | A relay that degrades UDP or TCP traffic between a client and its target. [Impairment](../tools/impairment.md) |
| [[ui:nav.storm]] | Raw UDP or TCP load against your own servers and links. [Storm](../tools/storm.md) |
| [[ui:nav.scan]] | Which TCP ports of a host are open, with what the service says first. [Scanner](../tools/scanner.md) |

The sidebar starts as a narrow rail with each screen's symbol and a short name; hover one
to see its full name. The **☰** at the left of the header ([[ui:app.expandNav]] /
[[ui:app.collapseNav]]) switches between the rail and the full list, and Signal Lab
remembers which you chose.

A number on a screen's entry counts the jobs running from it, such as a monitor or an
emulator, so you can see what is still going without opening it. At the bottom of the
sidebar, the version opens About in the settings, and the line under it counts every
running job.

Signal Lab opens on the screen you used last.

## The header {#header}

From left to right:

| Item | What it does |
| --- | --- |
| **☰** | Shows the sidebar as a rail or as a full list. |
| The host | [[ui:app.host]], then the name and network address of the computer the engine runs on: this one in the desktop app, the server in a browser. In a browser it also says [[ui:app.server]] — hover it to see where the server keeps its files — and the dot beside it changes when the page loses its connection. |
| The update button | Appears in the desktop app when a newer release has been found, and opens the settings at [[ui:settings.section.updates]] to install it. See [Updates](install.md#updates). |
| The book | [[ui:app.docs]]: this documentation, at the page of the screen you are on. <kbd>F1</kbd> does the same from anywhere. |
| **✉** | [[ui:feedback.title]]: a message to the developers. See [Writing to the developers](#feedback). |
| The gear | [[ui:settings.title]]: the language, updates, privacy and more. See [Settings](#settings). <kbd>Ctrl</kbd>+<kbd>,</kbd> opens them from anywhere. |
| **?** | [[ui:about.open]]: the settings at [[ui:settings.section.about]]. See [About](#about). |
| The flag | [[ui:settings.language.label]]: the language of the interface. See [Languages](#languages). |
| [[ui:app.signOut]] | In a browser, when the server asks for an access token: ends this browser's session. |
| [[ui:app.stopAll]] | Stops every running job at once: monitors, generators, beacons, emulators, relays, storms, scans, runs. It is greyed out while nothing runs. |

### The documentation {#docs}

The documentation is built into the app and into the server, so it is there without an
internet connection, in the interface's language. The desktop app shows it in a window
of its own — pressing the button again from another screen turns that window to the
other screen's page — and sends links that leave the documentation to your browser. In
a browser it opens in a tab of its own. About, in the settings, has an [[ui:app.docs]]
link too, which opens [What is Signal Lab](index.md).

### Settings {#settings}

The settings are one window, the same in every ProAnima product: the gear in the
header or <kbd>Ctrl</kbd>+<kbd>,</kbd> opens it. Its sections are listed on the left in
the studio's order, and a change applies at once; there is nothing to save.

| Section | What is in it |
| --- | --- |
| [[ui:settings.section.general]] | [[ui:settings.language.label]] ([[ui:settings.language.system]], or one of the languages; the flag in the header changes the same setting) and [[ui:tour.start]], which closes the settings and starts [the introduction tour](#tour) again. [[ui:settings.sound.signals.label]]: when a run ends while Signal Lab is not in front, a short sound says whether it passed, and its mark shows on the taskbar button. |
| [[ui:settings.section.hotkeys]] | The keys that work anywhere, and [[ui:prefs.allShortcuts]]: [Keyboard shortcuts](../reference/shortcuts.md). |
| [[ui:settings.section.updates]] | In the desktop app: the version, [[ui:settings.updates.check]], a release found and installing it, and [[ui:settings.updates.auto.label]]. See [Updates](install.md#updates). In a browser it says [[ui:update.server]]. [[ui:settings.updates.channel.label]]: [[ui:settings.updates.stable]] or [[ui:settings.updates.beta]], where the studio offers a release to try first; About names the channel beside the version when it is not the stable one. |
| [[ui:settings.section.privacy]] | In the desktop app: [[ui:settings.statistics.enabled.label]]. It is off until you agree to send anonymous usage statistics, at the end of the first launch or here. A change takes effect at once, and turning it off gives this install a new random number; see [What Signal Lab sends to the outside world](../server/security.md#stats). Below it, [[ui:settings.install_id.label]] is that number, with a button to copy it: the studio finds this install's data by it if you ask for it to be deleted. |
| [[ui:settings.section.advanced]] | [[ui:settings.data.reset]]: the language follows the system again and updates are looked for on their own again. Your signals, experiments and emulators, and your answer about statistics, stay as they are. |
| [[ui:settings.section.about]] | See [About](#about). |

### About {#about}

About, the last section of the settings, shows Signal Lab's tile, its name, "by
ProAnima", the version and the build it was made from, and the copyright. Its links open
[[ui:about.site]] (the product's page on the studio's site), [[ui:update.whats_new]]
(this version's release notes), [[ui:feedback.title]] (the form below),
[[ui:about.licences]], [[ui:about.privacy]] (what Signal Lab sends anywhere), [[ui:about.legal]] (the studio's terms), the
source code and this documentation. [[ui:about.copy]] puts the version, the build,
the system and the language on the clipboard, to paste into a message.

### Writing to the developers {#feedback}

The **✉** in the header opens a form that goes straight to the developers:

| Field | What to put there |
| --- | --- |
| [[ui:feedback.message]] | What happened, and what you expected instead. Required; at most 20 000 characters. |
| [[ui:feedback.email]] | Optional: where the developers can answer you. Only they see it. |
| [[ui:feedback.screenshots]] | Up to 6 images (PNG, JPEG, WebP or GIF), 8 MB each and 15 MB together. Paste one with <kbd>Ctrl</kbd>+<kbd>V</kbd>, drop files on the window, or press [[ui:feedback.screenshot]]. |
| [[ui:feedback.logs]] | The console's lines and [[ui:feedback.systemInfo]], each attached as a file of its own. [[ui:feedback.show]] shows exactly what is sent; untick either to leave it out. |

The attached logs leave out this computer's name, its network address and the names in
your folders' paths. <kbd>Ctrl</kbd>+<kbd>Enter</kbd> sends the form; when it has gone
you get a reference number, which the console keeps too. The message travels through
the studio's own service, which mails it on; the app holds no password for that.

When the form cannot be sent, it says [[ui:feedback.failed]] and keeps your text for another try; the studio's address is shown beside it, with [[ui:feedback.copyContact]], for when the form cannot reach the studio at all.

## The bottom panel {#bottom-panel}

The panel under every screen has two tabs, [[ui:console.title]] and
[[ui:dock.inspector]], and between them and the panel's buttons, the strip of running
jobs.

- The **chevron** at its left ([[ui:console.collapse]] / [[ui:console.expand]]) folds the
  panel down to its bar or opens it again. Folded, the bar still shows the latest
  console line; click that line to open the panel.
- Drag the panel's top edge to make it taller or shorter (see [Resizing panes](#panes)).
- The button at its right makes it [[ui:dock.maximise]] and back
  ([[ui:dock.restore]]).

Whether the panel is open, which tab it shows and how tall it is are kept for the next
time.

### The console {#console}

The console says what every tool did and what went wrong, newest last: a message sent
and its size, a monitor started, a response's status and time, a job that ended and
why. Each line has the time (to the millisecond), a tag naming the tool, and the message,
coloured by what it is — done, information, a warning or an error.

- [[ui:console.autoscroll]] keeps the newest line in view as lines arrive; untick it to
  read back while more come in.
- [[ui:common.clear]] empties it.
- It keeps the last 500 lines.
- Switching the language rewrites the whole console in the new one.

### Jobs {#jobs-strip}

Each running job — a monitor, a generator, a beacon, a broker connection, an emulator,
a relay, a storm, a scan, an experiment run — has a pill in the strip with its number
and what it is, and its own button to stop it. With nothing running the strip says
[[ui:console.empty]]. See [Jobs](concepts.md#jobs).

### The Inspector tab {#inspector-tab}

The [[ui:dock.inspector]] tab shows every frame the tools send and receive while
capture is on, beside whichever screen you are working in. Its dot lights up while
capture is on, and a number counts the frames captured. The panel opens tall enough
for the Inspector's list and a frame's detail; a link to a frame elsewhere — in a run's
timeline or an emulator's list — opens this tab on that frame. Once opened, the
Inspector keeps its list and selection while the panel is closed. How to use it:
[Inspector](../tools/inspector.md).

## Sending a signal from anywhere {#palette}

Press <kbd>Ctrl</kbd>+<kbd>K</kbd> on any screen to open [[ui:sig.paletteTitle]]: type a
few letters of a signal's name, folder or target, choose with <kbd>↑</kbd> and
<kbd>↓</kbd>, and press <kbd>Enter</kbd> to send it. It lists up to 12 signals at a
time. <kbd>Esc</kbd>, a click outside it or <kbd>Ctrl</kbd>+<kbd>K</kbd> again closes
it. The console says what was sent and where. See [Signals](../tools/signals.md).

## Resizing panes {#panes}

A thin handle sits between panes that you can resize: the bottom panel's top edge
([[ui:layout.console]]) and, on the experiment screen, the edge of the properties
([[ui:layout.properties]]) and the top of the run timeline ([[ui:layout.timeline]]).

- Drag the handle.
- Or focus it with <kbd>Tab</kbd> and use the arrow keys: each press moves it 16 pixels,
  four times as far with <kbd>Shift</kbd>; <kbd>Home</kbd> and <kbd>End</kbd> go to the
  smallest and largest size.
- Double-click it, or press <kbd>Enter</kbd> on it, to give the pane its default size
  back.

The sizes are kept for the next time.

## Tooltips {#tooltips}

Screens show labels, values and states, and keep their explanations in tooltips: what
a field expects, what `0` means there, which key does the same. A tooltip appears when
you rest the pointer on something for about half a second, and at once when you reach
it with the keyboard; a field shows the tooltip of its label. <kbd>Esc</kbd>, typing,
a click or scrolling hides it. Screen readers read the same text.

Error messages say where and what went wrong, and why; the system's own wording is
folded under [[ui:err.details]].

## Screens keep their state {#state}

A screen opens the first time you visit it and then stays as it is while you work on
another: what you typed, the last response, a monitor's list of messages and the job
behind it, even the scroll position are all there when you come back. A running job
carries on whichever screen you look at.

Some values are also kept across restarts: the OSC message you were sending, the HTTP
request, the WebSocket address, the pane sizes, the screen you were on.

## The firewall notice {#firewall-notice}

Windows Defender Firewall decides, program by program, whether other machines may reach
it. The first time a program listens, Windows asks the person at the screen — and a
*Cancel* there, or a network Windows considers public, silently drops whatever other
machines send. A monitor that shows nothing is the usual sign.

So in the desktop app on Windows, the first time something starts listening — an OSC
monitor, the discovery listener, an impairment relay, an emulator or an experiment run —
Signal Lab looks at the firewall once. When the firewall is in the way, a notice under
the header says so:

- [[ui:fw.allow]] asks for administrator rights with Windows' own prompt, then lets
  other machines reach Signal Lab on private and domain networks.
- On a network Windows calls public — a venue's Wi-Fi, often — the button is
  [[ui:fw.allowPublic]] instead.
- [[ui:action.not_now]] hides the notice for this session.

Allowing replaces Signal Lab's inbound firewall rules with a single allow rule. Traffic
on this computer itself (`127.0.0.1`) is never affected, so you can ignore the notice
while you work on loopback. Installed for everyone, the setup adds the rules itself;
just for you it cannot — see [What the setup adds](install.md#windows-setup-adds). `signallab doctor` reports the same
from a terminal and `signallab firewall allow` fixes it there — see
[The command line](../automation/cli.md). There is no notice on Linux or in a browser: a
server's firewall belongs to its administrator.

## In a browser {#browser}

A [server](../server/index.md)'s page is the same interface, with a few differences:

- The host in the header names the server, with [[ui:app.server]] beside it.
- If the server asks for an access token, you sign in once, and [[ui:app.signOut]] in
  the header ends the session.
- If the page loses its connection to the server, a bar says
  [[ui:app.connectionLost]] until it is back; the console notes both.
- Run reports, exports and Inspector captures are downloaded by the browser instead of
  shown as a path.
- The settings have no Privacy, and [[ui:settings.section.updates]] says the server is
  updated with its image.

Everything a server's page does happens on the server: traffic starts from it, monitors
listen on its ports, files land in its data folder. See
[Concepts](concepts.md#desktop-and-server).

## Languages {#languages}

The flag in the header shows the current language and its two letters. Click it to
open the list of every language, each by its flag and its own name, and choose one. In
the list, <kbd>↑</kbd>, <kbd>↓</kbd>, <kbd>Home</kbd> and <kbd>End</kbd> move, a letter
jumps to the next language starting with it — in its own name or in English, so
<kbd>g</kbd> finds Deutsch — <kbd>Enter</kbd> chooses and <kbd>Esc</kbd> closes it.

The interface switches at once, without a restart: every screen, tooltip and error, and
the console's earlier lines too. The first entry of the list, [[ui:settings.language.system]],
is where Signal Lab starts: it takes the first of your system's languages it has (any
Portuguese reads as Portuguese of Brazil, any Chinese as Simplified Chinese), or English,
and follows the system when that changes. A language you choose is kept from then on; in
a browser, for that browser.

Arabic turns the whole window right to left. What is data stays left to right as it is
written: addresses, hex dumps, code and the experiment canvas.

## The introduction tour {#tour}

The first time Signal Lab starts — the desktop app, or a server's page in a browser — it
offers a short tour of the window in the interface's language. The window dims, one part
of it at a time shows through, and a card beside it says what that part is for: the
sidebar's screens, [[ui:nav.experiment]], [[ui:nav.signals]] with
<kbd>Ctrl</kbd>+<kbd>K</kbd>, [[ui:nav.emulators]], the bottom panel, the running jobs and
[[ui:app.stopAll]], the language, the documentation and About.

- [[ui:tour.start]] begins it. [[ui:tour.skip]], on any card, ends it.
- [[ui:tour.next]] and [[ui:tour.back]] move between the cards, and so do
  <kbd>Enter</kbd>, <kbd>→</kbd> and <kbd>←</kbd> (the arrows the other way round in
  Arabic); <kbd>Esc</kbd> skips the rest.
- The last card offers [[ui:onboarding.firstSteps]], the page that walks you through a
  first session; [[ui:tour.done]] closes the tour.
- A part of the window that is not shown — in a very narrow window, say — is passed over.

While the tour is open, the window behind it takes no clicks or keys. Once you have
finished or skipped it, it does not come back by itself — in a browser, for that browser.
To see it again, open the settings (the gear in the header, or <kbd>Ctrl</kbd>+<kbd>,</kbd>)
and press [[ui:tour.start]] under [[ui:settings.section.general]].

In the desktop app the first launch ends with one more card, finished or skipped tour
alike: whether Signal Lab may send anonymous usage statistics. It says what would be
sent and that update checks are separate, and offers [[ui:consent.yes]] and
[[ui:consent.no]] side by side. Nothing is sent before you answer, and the card has no
other way out. An install updated from an earlier version asks once too; if you had
turned the statistics off there, that answer is kept and nothing is asked.

On Windows the setup asks first, with a tick above *Install* that is on until you take
it off. Left on, it is your yes, and the app does not ask again. Taken off, nothing is
sent, and the app asks once. A no you gave in the app before stays.
