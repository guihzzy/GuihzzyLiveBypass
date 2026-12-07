<!--
  GuihzzyLiveBypass — README do repositório.
  Ao publicar uma nova release, atualize: versão nos badges, link de download,
  nome do asset e SHA-256. A release recebe SOMENTE o setup NSIS
  (GuihzzyLiveBypass_<versao>_x64-setup.exe). O .exe portátil não é anexado.
-->

<p align="center">
  <img src="src/assets/logo.png" width="120" alt="GuihzzyLiveBypass" />
</p>

<h1 align="center">GuihzzyLiveBypass</h1>

<p align="center">
  Bypass do Go Live no Discord para Windows, com túnel WireGuard isolado<br />
  apenas para os processos do Discord.
</p>

<p align="center">
  <a href="https://github.com/guihzzy/GuihzzyLiveBypass/releases/latest">
    <img src="https://img.shields.io/badge/vers%C3%A3o-1.0.0-7C3AED?style=for-the-badge" alt="Versão 1.0.0" />
  </a>
  <img src="https://img.shields.io/badge/Windows-10%2F11-0078D4?style=for-the-badge&logo=windows&logoColor=white" alt="Windows 10/11" />
  <img src="https://img.shields.io/badge/Tauri-2-24C8DB?style=for-the-badge&logo=tauri&logoColor=white" alt="Tauri 2" />
  <img src="https://img.shields.io/badge/WireGuard-WireSock-88171A?style=for-the-badge&logo=wireguard&logoColor=white" alt="WireGuard/WireSock" />
</p>

<p align="center">
  <a href="https://github.com/guihzzy/GuihzzyLiveBypass/releases/latest">
    <img src="https://img.shields.io/badge/Baixar%20o%20setup-1.0.0-22C55E?style=for-the-badge&logo=github&logoColor=white" alt="Baixar o setup" />
  </a>
</p>

---

## O que é

O **GuihzzyLiveBypass** devolve o **Go Live** e a **câmera** no Discord para
usuários brasileiros, sem transformar a conexão inteira do computador em VPN.

O app cria um túnel **WireGuard** com o **WireSock** e aplica esse túnel
**somente aos processos do Discord** (`Discord.exe`, `DiscordPTB.exe`,
`DiscordCanary.exe`, `DiscordDevelopment.exe` e o `Update.exe`). Navegador,
jogos e o restante do Windows continuam usando a rede normal.

O Discord permanece **vanilla**: nada de substituir `app.asar`, instalar
Vencord/Equicord ou modificar a instalação do Discord.

## Recursos

- **Túnel por aplicativo** — apenas o Discord entra no WireGuard; o PC continua
  na conexão normal.
- **ProtonVPN** — login nativo (SRP-6a), suporte a 2FA e verificação humana,
  plano gratuito ou pago.
- **Otimização de rota** — mede latência dos servidores Proton e ranqueia por
  ping, carga e saturação.
- **Troca automática de rota** — se o servidor parar de responder ao handshake,
  o app testa rotas alternativas, confirma a nova rota e mantém o Discord
  aberto. Se nenhuma responder, volta para a anterior e tenta de novo depois.
- **Arquivo `.conf` próprio** — importe qualquer configuração WireGuard; o app
  injeta o split tunnel do Discord e garante o `PersistentKeepalive`.
- **WireSock assistido** — se o WireSock não estiver instalado, o app tenta
  instalar pelo `winget` (`NTKERNEL.WireSockVPNClientCLI`).
- **Reinício do Discord ao ativar** — o Discord é fechado e reaberto já dentro
  do túnel, garantindo que o processo entre no filtro do WireSock.
- **Restaurar internet** — encerra o túnel, limpa a trava de rede e o cache DNS.
- **Bandeja, janela compacta, logs e diagnóstico** — controle rápido e
  informações técnicas quando precisar.
- **Sessão Proton protegida** — tokens salvos com DPAPI no Windows; a senha não
  é armazenada.

## Download

A versão atual é a **1.0.0**.

👉 **[Baixar o setup 1.0.0](https://github.com/guihzzy/GuihzzyLiveBypass/releases/latest)**

A release publica **somente o instalador NSIS**:

```text
GuihzzyLiveBypass_1.0.0_x64-setup.exe
```

O `.exe` portátil **não** é distribuído na release. O instalador cria o app,
o atalho e a entrada de desinstalação.

### SHA-256 do setup 1.0.0

```text
5706476CA1F68B42D51197081327CC23126A835D2F8EE2B536A154C1C6A28F39
```

Para conferir no PowerShell:

```powershell
Get-FileHash .\GuihzzyLiveBypass_1.0.0_x64-setup.exe -Algorithm SHA256
```

## Requisitos

- **Windows 10 ou 11 x64**
- **WireSock VPN Client** — o app tenta instalar automaticamente; também é
  possível apontar um `wiresock-client.exe` personalizado nos ajustes.
- **Conta ProtonVPN** (o plano gratuito funciona) **ou** um arquivo `.conf`
  WireGuard válido.
- Permissão de administrador/UAC para criar o túnel WireGuard.

O app **não é assinado digitalmente**. Na primeira execução o SmartScreen pode
avisar. Use **Mais informações → Executar assim mesmo**.

## Como usar

1. Baixe e execute o setup da release.
2. Abra o **GuihzzyLiveBypass**.
3. Se o WireSock não estiver instalado, aceite a instalação automática ou
   instale manualmente e clique em **Reverificar** no diagnóstico.
4. Escolha a rota:
   - **Proton Auto** — o app mede e escolhe a melhor rota.
   - **Proton Manual** — escolha um servidor da lista.
   - **Arquivo .conf** — importe sua configuração WireGuard.
5. Clique em **Otimizar rotas** (Proton) para medir os servidores.
6. Clique em **Iniciar Bypass**. O Discord será reiniciado dentro do túnel.
7. Entre na call e inicie o Go Live.

Para parar, clique no orbe (**Parando...**) ou use **Desativar bypass** na
bandeja. Para uma limpeza completa, use **Restaurar internet**.

### Troca automática de rota

A opção **Troca automática de rota** vem ligada por padrão. O monitor:

- lê o log do `wiresock-client` a cada 3 segundos;
- considera falha quando o processo morre, o log para ou o servidor deixa de
  responder aos handshakes;
- exige falhas consecutivas e um período de carência antes de trocar;
- testa até 3 rotas alternativas e só aceita a nova depois de confirmar o
  handshake;
- mantém o Discord aberto durante toda a troca;
- volta para a rota anterior se nenhuma candidata responder.

Sem o app elevado, o Windows pede **UAC** para aplicar cada nova rota. Com o
app iniciado como administrador, a troca é silenciosa.

## Configurações

| Ajuste | Descrição |
|---|---|
| Iniciar com o Windows | Abre direto na bandeja, sem janela. |
| Janela compacta | Layout menor, em coluna. |
| Animações de fundo | Desligue para economizar CPU. |
| Modo desenvolvedor | Exibe logs e o último evento do túnel. |
| Troca automática de rota | Failover Proton sem fechar o Discord. |
| Processos isolados | Lista de executáveis que entram no túnel. |
| DNS (opcional) | DNS customizado para o perfil. |
| Keepalive (s) | `PersistentKeepalive` do WireGuard (10–120 s). |
| Caminho do WireSock | Força um `wiresock-client.exe` específico. |
| Trava de rede | Ativa o `-network-lock` do WireSock. |

Os dados ficam em:

```text
%APPDATA%\GuihzzyLiveBypass
```

## Como funciona

| Camada | O que faz |
|---|---|
| **UI (React + Vite)** | Login Proton, seleção de rota, status, ajustes e logs. |
| **Tauri/Rust** | Comandos, estado do túnel, otimização, failover e integração com o Windows. |
| **Proton API** | Lista de servidores, certificado WireGuard e sessão. |
| **WireSock** | Aplica o WireGuard via WFP somente aos processos permitidos. |
| **WireGuard** | Transporta o tráfego do Discord até a saída Proton. |

O app gera um perfil WireGuard por sessão com `AllowedApps` do Discord. O
WireSock filtra os processos; o restante do sistema não passa pelo túnel.

### Estrutura do projeto

```text
.
├─ src/                     # Interface React
│  ├─ components/
│  └─ App.tsx
├─ src-tauri/               # Backend Rust/Tauri
│  ├─ src/
│  │  ├─ auto_route.rs      # Monitor e troca automática de rota
│  │  ├─ commands.rs        # Comandos Tauri e estado
│  │  ├─ proton/            # Auth, servidores e WireGuard
│  │  └─ wiresock/          # WireSock, config, log e saúde
│  ├─ Cargo.toml
│  └─ tauri.conf.json
├─ package.json
└─ vite.config.ts
```

## Compilar do zero

Pré-requisitos:

- **Node.js 20+**
- **Rust stable** (toolchain MSVC)
- **Visual Studio Build Tools** com C++ e Windows SDK
- **WebView2 Runtime** (já vem no Windows 10/11 atualizado)

```powershell
npm install
npm run tauri build
```

Saídas:

```text
src-tauri\target\release\guihzzylivebypass.exe
src-tauri\target\release\bundle\nsis\GuihzzyLiveBypass_1.0.0_x64-setup.exe
```

Para desenvolvimento:

```powershell
npm run tauri dev
```

## Releases

Cada versão publicada usa uma tag `v<versão>` e recebe **apenas** o setup NSIS:

```text
v1.0.0
└─ GuihzzyLiveBypass_1.0.0_x64-setup.exe
```

O `.exe` portátil e arquivos intermediários não são anexados. Ao publicar uma
nova versão, o README deve ser atualizado com a nova versão, o nome do asset e
o SHA-256 correspondente.

## Limitações

- **Somente Windows x64.** O túnel usa WireSock/WFP, `taskkill` e PowerShell.
- **Sem assinatura de código.** SmartScreen/antivírus podem alertar por
  heurística; confira o SHA-256 publicado.
- **UAC por troca de rota** quando o app não está elevado.
- O failover automático cobre rotas **Proton**. Arquivos `.conf` próprios não
  têm outra rota para onde trocar.
- O servidor Proton gratuito pode ficar sobrecarregado; a troca automática
  reduz o impacto, mas não elimina a limitação do plano.

## Aviso

Este projeto não é afiliado ao Discord nem à Proton AG. O uso de bypass de
região pode contrariar os termos das plataformas envolvidas; use por sua conta
e risco. O software é fornecido sem garantias.

## Créditos

- [Tauri](https://tauri.app/) e [Rust](https://www.rust-lang.org/)
- [React](https://react.dev/) e [Vite](https://vitejs.dev/)
- [WireSock](https://wiresock.net/) e [WireGuard](https://www.wireguard.com/)
- [Proton VPN](https://protonvpn.com/)

<p align="center">
  Feito por <a href="https://github.com/guihzzy">Guihzzy</a>.
</p>
