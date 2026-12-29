---
title: Instalação e atualização
description: Instale o aplicativo de desktop Signal Lab no Windows ou no Linux, confira um download, mantenha-o atualizado e remova-o de novo.
---

# Instalação e atualização

O Signal Lab é publicado no GitHub: cada versão traz o aplicativo de desktop para Windows e Linux,
a linha de comando `signallab` avulsa e uma lista de somas de verificação. Para executá-lo em um
servidor e usá-lo pelo navegador, veja [O servidor](../server/index.md).

## O que baixar {#downloads}

Abra a [versão mais recente](https://github.com/ProAnima/SignalLab/releases/latest) e escolha o
arquivo do seu sistema. `<version>` é a versão publicada, como `[[version]]`.

| Arquivo | Para |
| --- | --- |
| `Signal-Lab-Setup-<version>.exe` | Windows 10 e 11, x64: o instalador |
| `Signal.Lab_<version>_amd64.deb` | Linux x86_64: Debian, Ubuntu e derivados |
| `Signal.Lab-<version>-1.x86_64.rpm` | Linux x86_64: Fedora, RHEL, openSUSE e derivados |
| `Signal.Lab_<version>_amd64.AppImage` | Linux x86_64, qualquer distribuição, sem instalar |
| `signallab-<version>-windows-x64.zip` | só a linha de comando, para Windows |
| `signallab-<version>-linux-x64.tar.gz` | só a linha de comando, para Linux |
| `SHA256SUMS.txt` | a soma de verificação SHA-256 de cada arquivo acima |

Os arquivos `.sig` e o `latest.json` ao lado deles são para o atualizador do próprio aplicativo;
você não precisa deles.

## Windows {#windows}

O Signal Lab roda no Windows 10 e 11, x64. Ele usa o runtime WebView2, que faz parte de ambos
(um Windows 10 atualizado o tem). Quando ele falta, o instalador avisa e se oferece para
instalá-lo a partir da Microsoft, depois de verificar a assinatura dele.

### Instalação com o instalador {#windows-setup}

1. Execute `Signal-Lab-Setup-<version>.exe`.
2. Se o Windows SmartScreen disser que protegeu o seu computador, escolha **Mais informações** e
   depois **Executar assim mesmo** (veja [SmartScreen](#smartscreen) abaixo).
3. O instalador abre no idioma do seu Windows quando ele é um dos 11 do aplicativo; caso
   contrário, em inglês. O botão de idioma na barra de título dele troca o idioma. Um idioma
   escolhido ali passa a ser também o idioma do aplicativo, uma vez: daí em diante, ele muda nas
   configurações do aplicativo.
4. Escolha para quem é. **Só para mim**, o padrão, instala em
   `%LOCALAPPDATA%\Programs\Signal Lab` e não pede direitos de administrador. **Para todos neste
   computador** instala em `C:\Program Files\Signal Lab`; o Windows pede direitos de
   administrador uma vez, quando você clica em **Instalar**.
5. Mude a pasta se quiser outra, escolha as opções — um atalho na área de trabalho,
   **Adicionar ao PATH** e, para todos, as regras de firewall — e depois **Instalar**.
6. Quando ele termina, **Abrir Signal Lab** (ligado, a menos que você o desligue) inicia o
   aplicativo.

Executar o instalador de uma versão mais nova sobre uma já instalada atualiza a instalação no
lugar: o instalador diz **Atualizar**, mantém a pasta, para quem ela está instalada, as
configurações e os seus dados, e antes fecha o Signal Lab se ele estiver em execução.

### O que o instalador acrescenta {#windows-setup-adds}

Além do aplicativo, o instalador coloca no lugar a **linha de comando**: o `signallab.exe` vai
para junto do aplicativo e, com **Adicionar ao PATH** (ligado, a menos que você o desligue), a
pasta dele vai para o `PATH` — o seu quando é só para você, o do computador quando é para
todos —, de modo que `signallab` funciona em todo terminal que você abrir depois. Veja
[A linha de comando](../automation/cli.md). O desinstalador tira exatamente essa pasta do `PATH`
de novo.

O Firewall do Windows Defender só deixa outras máquinas alcançarem um programa quando uma regra
permite, e pergunta a quem está diante da tela na primeira vez que o programa escuta; um
*Cancelar* ali descarta em silêncio tudo o que outras máquinas enviarem.

- **Para todos neste computador**, o instalador acrescenta uma regra de entrada para o
  `signal-lab.exe` e outra para o `signallab.exe`, *Signal Lab* e *Signal Lab (command line)*, em
  redes privadas e de domínio — as redes públicas continuam fechadas. É uma opção, ligada a menos
  que você a desligue; o desinstalador remove as regras.
- **Só para mim**, ele não acrescenta regra nenhuma: um instalador sem direitos de administrador
  não pode alterar o firewall. O aplicativo se oferece para acrescentar as regras, com o próprio
  aviso de administrador do Windows, na primeira vez que algo escuta — veja
  [o aviso do firewall](interface.md#firewall-notice) —, e `signallab firewall allow` faz o mesmo
  em um terminal.

O tráfego dentro deste computador (`127.0.0.1`) nunca é filtrado, então tudo o que você faz em
loopback funciona sem regra nenhuma.

### Instalações autônomas {#windows-unattended}

O instalador aceita estas opções na linha de comando:

| Opção | O que faz |
| --- | --- |
| `/S` ou `--silent` | Instala ou atualiza sem janela, sem perguntar nada. Uma falha vai para a saída de erros e para o log, `%TEMP%\signal-lab-setup.log`. |
| `--scope user` ou `--scope machine` | Só para quem o executa (o padrão), ou para todos neste computador, o que exige direitos de administrador. Uma atualização fica onde está a cópia que encontra. |
| `--dir "C:\Tools\Signal Lab"` | Instala nesta pasta (uma atualização mantém a pasta que encontrou). `/D=C:\Tools\Signal Lab`, por último e sem aspas, também funciona. |
| `--set desktop=off` | Liga ou desliga uma opção: `desktop` (o atalho), `path` (`signallab` no `PATH`), `firewall` (as regras, para todos). Repita-a para várias. |
| `--no-firewall` ou `/NOFIREWALL` | Nenhuma regra de firewall, o mesmo que `--set firewall=off`. |
| `--lang ru` | O idioma do instalador, um dos códigos de idioma do aplicativo. |

Ele sai com um destes códigos:

| Código | Significado |
| --- | --- |
| `0` | Instalado, atualizado ou removido. |
| `1` | Algo falhou; o log diz o quê. |
| `2` | A linha de comando está errada: uma opção ou um valor desconhecido, ou um escopo que o instalador não oferece. |
| `4` | Falta o runtime WebView2. Um instalador silencioso nunca baixa nada: instale o runtime antes. |
| `5` | Direitos de administrador eram necessários e foram recusados. |

Por exemplo, uma instalação silenciosa em outra pasta, só para você:

```powershell
.\Signal-Lab-Setup-[[version]].exe /S --dir "D:\Tools\Signal Lab"
```

Para implantar o Signal Lab em muitos computadores, execute o mesmo arquivo para todos em cada
computador, como administrador ou por uma ferramenta de implantação. Não há MSI:

```powershell
.\Signal-Lab-Setup-[[version]].exe --silent --scope machine --dir "C:\Program Files\Signal Lab"
```

### Vindo do Signal Lab 1.3 ou anterior {#windows-older}

O Signal Lab 1.3 e anteriores tinham outro instalador e um MSI. A atualização do aplicativo, ou a
execução do novo instalador, assume o que encontrar: remove a cópia antiga em silêncio com o
próprio desinstalador dela, mantendo as suas configurações e os seus dados, e instala a nova
versão na mesma pasta para as mesmas pessoas:

- **Instalado só para você.** A cópia é atualizada onde está, `%LOCALAPPDATA%\Signal Lab`, com
  os seus atalhos e a sua entrada no `PATH`.
- **Instalado para todos, ou pelo MSI.** A cópia é atualizada em `C:\Program Files\Signal Lab`,
  ainda para todos: o Windows pede direitos de administrador uma vez. As regras de firewall que
  ela tinha continuam; uma cópia do MSI, que não tinha nenhuma, não recebe nenhuma.

### SmartScreen {#smartscreen}

O instalador ainda não tem assinatura de código, então o Windows SmartScreen não conhece o
editor dele e pode interromper a instalação com um aviso. Escolha **Mais informações**, confira se
o arquivo é o que você baixou da página de versões e depois escolha **Executar assim mesmo**. Para
ter certeza de que o arquivo não foi alterado, [confira-o com o `SHA256SUMS.txt`](#checksums)
antes.

As atualizações do próprio aplicativo são assinadas e verificadas à parte; veja
[Atualizações](#updates).

## Conferir um download {#checksums}

O `SHA256SUMS.txt` lista a soma de verificação SHA-256 de cada arquivo da versão, uma por linha,
seguida do nome do arquivo. Baixe-o ao lado do arquivo e compare.

No Windows, no PowerShell:

```powershell
Get-FileHash .\Signal-Lab-Setup-[[version]].exe -Algorithm SHA256
Select-String "Signal-Lab-Setup-[[version]].exe" .\SHA256SUMS.txt
```

Os dois hashes precisam ser iguais (o `Get-FileHash` o imprime em maiúsculas; maiúsculas e
minúsculas não importam).

No Linux, na pasta que contém os dois arquivos:

```bash
sha256sum --check --ignore-missing SHA256SUMS.txt
```

Ele imprime `OK` depois de cada arquivo que encontrou. Qualquer outra coisa significa que o
download não é o arquivo publicado: baixe-o de novo.

## Linux {#linux}

O aplicativo para Linux é compilado para x86_64 (no Ubuntu 22.04) e precisa do WebKitGTK 4.1, a
web view com que ele desenha a janela. Não há build para processadores Arm; em uma máquina Arm,
execute o [servidor](../server/index.md).

### O pacote .deb {#linux-deb}

```bash
sudo apt install ./Signal.Lab_[[version]]_amd64.deb
```

O `apt` instala junto o que o pacote precisa. O pacote também coloca a linha de comando em
`/usr/bin/signallab`.

### O pacote .rpm {#linux-rpm}

```bash
sudo dnf install ./Signal.Lab-[[version]]-1.x86_64.rpm
```

No openSUSE, use `sudo zypper install` com o mesmo arquivo. Como o `.deb`, o pacote coloca a linha
de comando em `/usr/bin/signallab`.

### O AppImage {#linux-appimage}

O AppImage roda sem instalar:

```bash
chmod +x Signal.Lab_[[version]]_amd64.AppImage
./Signal.Lab_[[version]]_amd64.AppImage
```

Ele não inclui a linha de comando `signallab`; pegue-a no
[arquivo da linha de comando](#cli-archives) se precisar dela.

### O firewall no Linux {#linux-firewall}

No Linux, o aplicativo não mostra aviso de firewall: o `ufw` e o `firewalld` funcionam por porta,
não por programa. Se um deles estiver ativo e outras máquinas precisarem alcançar um monitor, um
ouvinte, um emulador ou um retransmissor, abra a porta dele ali, por exemplo:

```bash
sudo ufw allow 9000/udp
```

O tráfego de loopback não é afetado.

## A linha de comando avulsa {#cli-archives}

Os instaladores de desktop trazem o `signallab` com eles. Para uma máquina sem o aplicativo — um
agente de build, um servidor, um PC do laboratório —, cada versão também traz a linha de comando
avulsa:

- `signallab-<version>-windows-x64.zip` contém o `signallab.exe` e a licença.
- `signallab-<version>-linux-x64.tar.gz` contém o `signallab` e a licença.

Descompacte-o em uma pasta que esteja no seu `PATH`. No Linux:

```bash
tar -xzf signallab-[[version]]-linux-x64.tar.gz signallab
sudo install signallab /usr/local/bin/
signallab version
```

A imagem Docker do servidor também a contém. Como usá-la: [A linha de comando](../automation/cli.md).

## Atualizações {#updates}

### O aplicativo de desktop {#updates-desktop}

O aplicativo de desktop se atualiza apenas a partir de versões publicadas, e apenas quando você
mandar.

- **Ele verifica uma vez por dia.** Com a opção [[ui:settings.updates.auto.label]] ativada (ela vem ativada) o
  aplicativo procura uma versão mais nova logo depois de iniciar, quando a última verificação foi
  há um dia ou mais, e de novo sempre que mais um dia passa com ele aberto. Desative-a nas
  configurações, em [[ui:settings.section.updates]], para que ele pare de verificar por conta
  própria.
- **Você pode verificar agora.** Abra as configurações (a engrenagem no cabeçalho, ou
  <kbd>Ctrl</kbd>+<kbd>,</kbd>) e pressione [[ui:settings.updates.check]] em
  [[ui:settings.section.updates]].
- **O que a verificação envia.** Ela pergunta ao serviço de atualizações do estúdio
  (`hub.proanima.net`) qual versão esta instalação deve receber, e só recorre à versão mais recente
  do GitHub quando esse serviço não pode ser alcançado. A requisição leva a versão do aplicativo, o
  sistema e o tipo de processador, e um número aleatório criado para esta instalação, o que permite
  que uma versão nova chegue primeiro a uma parte das instalações. Nada que identifique você ou
  este computador é enviado.
- **Quando uma versão é encontrada**, o console avisa e o cabeçalho mostra um botão de atualização
  que abre as configurações em [[ui:settings.section.updates]]. Ali, [[ui:update.whats_new]] mostra as notas da versão.
- **Nada é instalado até você clicar.** Pressione [[ui:update.install]] (quando há tarefas em
  execução, o botão avisa que vai pará-las). O Signal Lab salva tudo o que ainda estiver pendente,
  para todas as tarefas em execução, baixa a atualização e verifica a assinatura dela com a chave
  embutida no aplicativo — uma atualização que não foi assinada pelo processo de publicação é
  recusada —, depois a instala e reinicia já na versão nova.

No Windows, a atualização executa o instalador sem janela: mantém a sua pasta, as configurações,
o `PATH` e as regras de firewall, e inicia a versão nova. No Linux, ela substitui o AppImage ou instala o novo pacote `.deb` ou `.rpm` —
no caso de um pacote, o sistema pede antes a sua senha.

Versões prévias e rascunhos nunca são oferecidos. Para impedir que todas as instalações de uma
máquina verifiquem por conta própria — quando a TI implanta as atualizações ela mesma, por exemplo
—, defina a variável de ambiente `SIGNALLAB_NO_UPDATE_CHECK` com qualquer valor;
[[ui:settings.updates.check]] continua funcionando quando pressionado. Builds de desenvolvimento nunca
verificam por conta própria.

O aplicativo só envia estatísticas de uso anônimas se você concordar. O último passo da
primeira execução pergunta isso, com [[ui:consent.yes]] e [[ui:consent.no]], e nada é
enviado antes da sua resposta. Mude a resposta com [[ui:settings.statistics.enabled.label]]
em [[ui:settings.section.privacy]], na janela [[ui:settings.title]]; o que as estatísticas
contêm está
em [O que o Signal Lab envia para o mundo exterior](../server/security.md#stats).
`SIGNALLAB_NO_UPDATE_CHECK` também as desativa.

No Windows, o instalador pergunta primeiro, com uma caixa acima de *Instalar* que fica
marcada até você desmarcá-la. Se ficar marcada, é o seu sim, e o aplicativo não pergunta
de novo. Se você a desmarcar, nada é enviado e o aplicativo pergunta uma vez. Um não que
você já deu no aplicativo é mantido.

### Um servidor {#updates-server}

Um servidor, e a página que um navegador mostra a partir dele, se atualiza com a sua imagem
Docker, nunca por conta própria: as configurações informam isso em
[[ui:settings.section.updates]]. Como atualizar um servidor:
[O servidor](../server/index.md).

## Desinstalação {#uninstall}

**Windows.** Abra *Configurações → Aplicativos → Aplicativos instalados*, encontre o Signal Lab e
escolha *Desinstalar*. A janela do instalador se abre: ela tira o `signallab.exe` do `PATH` e
remove tudo o que instalou, inclusive as regras de firewall de uma cópia para todos. Uma caixa,
desmarcada a menos que você a marque, remove também as configurações do próprio aplicativo — o
idioma, os tamanhos dos painéis, a tela em que você estava, os últimos valores digitados nas
telas —, não os seus arquivos. Numa cópia só para você, as regras de firewall que o aviso do
aplicativo acrescentou ficam, porque removê-las exige direitos de administrador; elas apontam
para um programa que não existe mais, e *Segurança do Windows → Firewall e proteção de rede →
Configurações avançadas → Regras de Entrada* as remove (*Signal Lab* e
*Signal Lab (command line)*). Sem janela:

```powershell
& "$env:LOCALAPPDATA\Programs\Signal Lab\uninstall.exe" --uninstall /S
```

Para todos, o desinstalador é `C:\Program Files\Signal Lab\uninstall.exe`, executado como
administrador.

`--remove-data` remove também as configurações.

**Linux.** Remova o pacote com o gerenciador de pacotes com que você o instalou, ou exclua o
arquivo AppImage.

Nenhum dos dois mexe na sua **pasta de dados**: experimentos, as bibliotecas de sinais e de
emuladores, relatórios de execução e exportações ficam em `Documents/SignalLab`, na sua pasta
pessoal. Exclua essa pasta você mesmo se quiser apagá-los.

## Onde ficam os seus dados {#data}

Tudo o que você cria é guardado como arquivos simples em uma única pasta, `Documents/SignalLab`
na sua pasta pessoal, tanto no Windows quanto no Linux: o experimento atual, a biblioteca de
sinais, a biblioteca de emuladores, os relatórios de execução, as exportações e as capturas do
Inspetor. Cada arquivo e seu formato estão descritos em [Arquivos e pastas](../reference/files.md).

## Executar como servidor {#server}

Para usar o Signal Lab pelo navegador — em um PC do laboratório ao lado dos equipamentos, em um
computador Linux, no Docker —, veja [O servidor](../server/index.md). Em uma máquina Linux com
Docker, um único comando o instala e inicia.
