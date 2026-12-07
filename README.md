<!--
  GuihzzyLiveBypass — README do repositório.
  Regras de publicação:
  - a release recebe SOMENTE o setup NSIS;
  - a tag usa apenas números (1.0.0), nunca "v1.0.0";
  - a cada versão, atualize badge, link, nome do asset e SHA-256.
-->

<p align="center">
  <img src="app-icon.png" width="120" alt="GuihzzyLiveBypass" />
</p>

<h1 align="center">GuihzzyLiveBypass</h1>

<p align="center">
  Go Live e câmera no Discord para Windows, com túnel WireGuard isolado<br />
  apenas nos processos do Discord.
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
  <a href="https://github.com/guihzzy/GuihzzyLiveBypass/releases/tag/1.0.0">
    <img src="https://img.shields.io/badge/Baixar%20o%20setup-1.0.0-22C55E?style=for-the-badge&logo=github&logoColor=white" alt="Baixar o setup 1.0.0" />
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

## Novidades da 1.0.0

- Túnel WireGuard por aplicativo com WireSock/WFP.
- Login Proton com SRP-6a, 2FA e verificação humana.
- Otimização de rotas Proton e troca automática em caso de queda.
- Saúde do túnel lida do log do `wiresock-client`: handshake sem resposta, log
  parado ou processo morto disparam o failover.
- Até 3 rotas alternativas testadas; a nova só é aceita depois do handshake.
- Rollback para a rota anterior quando nenhuma candidata responde.
- Botão **Parar** com estado imediato e encerramento limitado, sem ficar preso
  esperando UAC.
- `.conf` próprio com split tunnel e keepalive garantido.
- Indicador simples **“Bypass Conectado”** fora do card de status.

## Download

A versão atual é a **1.0.0**.

**[Baixar o setup 1.0.0](https://github.com/guihzzy/GuihzzyLiveBypass/releases/download/1.0.0/GuihzzyLiveBypass_1.0.0_x64-setup.exe)**

A release publica **somente o instalador NSIS**:

```text
GuihzzyLiveBypass_1.0.0_x64-setup.exe
```

O `.exe` portátil **não** é distribuído. O instalador cria o app, o atalho e a
entrada de desinstalação.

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

Quando o túnel está ativo, o app mostra **“Bypass Conectado”** fora do card de
status. Para parar, clique no orbe (**Parando...**) ou use **Desativar bypass**
na bandeja. Para uma limpeza completa, use **Restaurar internet**.

## Troca automática de rota

A opção **Troca automática de rota** vem ligada por padrão. O monitor:

- lê o log do `wiresock-client` a cada 3 segundos;
- considera falha quando o processo morre, o log para ou o servidor deixa de
  responder aos handshakes;
- exige falhas consecutivas e um período de carência antes de trocar;
- testa até 3 rotas alternativas e só aceita a nova depois de confirmar o
  handshake;
- mantém o Discord aberto durante toda a troca;
- volta para a rota anterior se nenhuma candidata responder;
- pausa por 2 minutos antes de uma nova rodada quando todas falham.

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

As credenciais Proton são protegidas com DPAPI; a senha não é gravada. O app
guarda apenas a sessão necessária para renovar o acesso.

## Como funciona

| Camada | O que faz |
|---|---|
| **Interface (React + Vite)** | Login Proton, seleção de rota, status, ajustes e logs. |
| **Tauri/Rust** | Comandos, estado do túnel, otimização, failover e integração com o Windows. |
| **API Proton** | Lista de servidores, certificado WireGuard e sessão. |
| **WireSock** | Aplica o WireGuard via WFP somente aos processos permitidos. |
| **WireGuard** | Transporta o tráfego do Discord até a saída Proton. |

O app gera um perfil WireGuard por sessão com `AllowedApps` do Discord. O
WireSock filtra os processos; o restante do sistema não passa pelo túnel.

## Releases

Cada versão publicada usa uma **tag apenas com números**, por exemplo `1.0.0`
— nunca `v1.0.0`. A release recebe **um único asset**:

```text
1.0.0
└── GuihzzyLiveBypass_1.0.0_x64-setup.exe
```

O `.exe` portátil, arquivos intermediários e o código-fonte **não** são
anexados à release.

A cada nova versão, o README é atualizado com:

- a versão nos badges e no texto;
- o link direto do novo setup;
- o nome exato do asset;
- o SHA-256 publicado.

## Limitações

- **Somente Windows x64.** O túnel usa WireSock/WFP, `taskkill` e PowerShell.
- **Sem assinatura de código.** SmartScreen/antivírus podem alertar por
  heurística; confira o SHA-256 publicado.
- **UAC por troca de rota** quando o app não está elevado.
- O failover automático cobre rotas **Proton**. Arquivos `.conf` próprios não
  têm outra rota para onde trocar.
- O servidor Proton gratuito pode ficar sobrecarregado; a troca automática
  reduz o impacto, mas não elimina a limitação do plano.

## Problemas comuns

**O SmartScreen bloqueou o instalador.**
Clique em **Mais informações → Executar assim mesmo**. Confira antes o SHA-256
com o valor publicado acima.

**O WireSock não foi encontrado.**
Aceite a instalação automática via `winget`. Se ela falhar, instale o WireSock
manualmente e use **Reverificar** no diagnóstico; também é possível informar o
caminho do `wiresock-client.exe` nos ajustes.

**O Go Live continua indisponível.**
Confirme que o túnel está ativo, que o Discord foi reaberto pelo app e que a
região de saída é diferente da sua. Rode **Otimizar rotas** e tente outra rota.

**O app pediu UAC durante a troca de rota.**
É esperado quando o app não está elevado. Confirme o prompt para aplicar a nova
rota; o Discord continua aberto.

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
