<div align="center">

<img src="app-icon.png" alt="GuihzzyLiveBypass" width="140">

<br>

# ⚡ GuihzzyLiveBypass
### Go Live e câmera liberados no Discord, sem virar a sua internet inteira.

<br>

[![Versão](https://img.shields.io/badge/VERS%C3%83O-1.0.1-blue?style=for-the-badge&color=5865F2)](https://github.com/guihzzy/GuihzzyLiveBypass/releases/latest)
&nbsp;
[![Download](https://img.shields.io/badge/DOWNLOAD-DISPON%C3%8DVEL-green?style=for-the-badge&color=57F287)](https://github.com/guihzzy/GuihzzyLiveBypass/releases/latest)
&nbsp;
[![OS](https://img.shields.io/badge/PLATAFORMA-WINDOWS-lightgrey?style=for-the-badge&logo=windows)](https://github.com/guihzzy/GuihzzyLiveBypass/releases/latest)
&nbsp;
[![WireGuard](https://img.shields.io/badge/T%C3%9ANEL-WIREGUARD-88171A?style=for-the-badge&logo=wireguard)](https://www.wireguard.com/)

<br>

**Um túnel isolado só para os processos do Discord. O resto do PC continua na sua rede normal.**

---

### [🚀 BAIXAR ÚLTIMA VERSÃO](https://github.com/guihzzy/GuihzzyLiveBypass/releases/latest)

<sub>Instalador NSIS • Windows 10/11 x64 • ProtonVPN ou .conf próprio</sub>

</div>

<br>

## 💎 Por que o GuihzzyLiveBypass?

O **GuihzzyLiveBypass** resolve bloqueio de **Go Live** e **câmera** no Discord sem aquela VPN que engessa o PC inteiro. O WireSock aplica o WireGuard via WFP **somente nos executáveis do Discord** — navegador, jogos e o resto do Windows seguem na conexão de sempre.

- 🛡️ **Discord vanilla:** nada de substituir `app.asar`, Vencord ou Equicord. O client continua original.
- 🎯 **Isolamento por aplicativo:** `Discord.exe`, `DiscordPTB`, `DiscordCanary`, `DiscordDevelopment` e `Update.exe` entram no túnel. Só eles.
- ⚡ **Rust + Tauri 2:** app leve, sem Chromium inteiro empacotado, abre rápido e fica na bandeja.
- 🔄 **Troca automática de rota:** se o servidor cair, ele testa outra rota, confirma o handshake e mantém o Discord aberto.

<br>

## 🛠️ O que tem dentro

### 🌐 Conexão
- **ProtonVPN nativo:** login com SRP-6a, 2FA e verificação humana. Plano free ou pago.
- **Otimização de rotas:** mede latência dos servidores e ranqueia por ping, carga e saturação.
- **Failover automático:** saúde lida do log do `wiresock-client` — handshake sem resposta, log parado ou processo morto disparam a troca.
- **Até 3 rotas candidatas:** a nova só é aceita depois do handshake. Se nenhuma responder, volta para a anterior.
- **`.conf` próprio:** importe qualquer configuração WireGuard; o app injeta o split tunnel do Discord e garante o `PersistentKeepalive`.
- **WireSock assistido:** instalação pelo `winget` quando o cliente não está presente.

### 🖥️ Aplicativo
- **Atualização automática:** checa ao abrir e a cada 5 minutos; a seta no canto superior expande para **Atualizar**, baixa, aplica e reinicia.
- **Reinício do Discord ao ativar:** o client é fechado e reaberto já dentro do túnel.
- **Restaurar internet:** encerra o túnel, limpa a trava de rede e o cache DNS.
- **Bandeja, janela compacta e animações configuráveis.**
- **Logs e modo desenvolvedor** para acompanhar o último evento do túnel.
- **Sessão Proton protegida com DPAPI:** a senha nunca é gravada.

<br>

## 🚀 Como começar

1. **Download:** baixe o setup na [página de releases](https://github.com/guihzzy/GuihzzyLiveBypass/releases/latest).
2. **Instalação:** execute o instalador. Se o SmartScreen avisar, use **Mais informações → Executar assim mesmo**.
3. **Conexão:** entre na ProtonVPN (ou carregue seu `.conf`). A rota é medida automaticamente ao abrir.
4. **Pronto:** clique em **Iniciar Bypass**, entre na call e abra o Go Live.

<br>

## ❓ Perguntas Frequentes

<details>
<summary><b>Preciso de VPN paga?</b></summary>
Não. O plano gratuito da ProtonVPN funciona. Servidores gratuitos podem ficar sobrecarregados — por isso existe a troca automática de rota.
</details>

<details>
<summary><b>Minha internet inteira fica na VPN?</b></summary>
Não. O WireSock aplica o túnel apenas nos processos do Discord. Navegador, jogos, downloads e o restante do sistema continuam na sua rede normal.
</details>

<details>
<summary><b>Por que o Discord reinicia quando ativo?</b></summary>
Para que o processo nasca dentro do filtro do WireSock. Sem isso, o client já aberto não entra no túnel.
</details>

<details>
<summary><b>Por que aparece UAC na troca de rota?</b></summary>
Criar e alterar o túnel exige administrador. Com o app iniciado como administrador, a troca de rota é silenciosa.
</details>

<details>
<summary><b>O failover funciona com `.conf` próprio?</b></summary>
Não. A troca automática cobre rotas Proton. Um `.conf` seu não tem outra rota gerenciada pelo app.
</details>

<details>
<summary><b>Posso tomar ban?</b></summary>
O app não modifica o Discord nem usa tokens. Ainda assim, bypass de região pode contrariar os termos das plataformas envolvidas. O uso é de sua responsabilidade.
</details>

<br>

## 📋 Requisitos

- **Windows 10 ou 11 x64**
- **WireSock VPN Client** (o app tenta instalar automaticamente)
- **Conta ProtonVPN** (free ou paga) **ou** um arquivo `.conf` WireGuard
- Permissão de administrador para criar o túnel

<br>

## ⚠️ Aviso

Este projeto não é afiliado ao Discord nem à Proton AG. O software é fornecido sem garantias. Confira sempre o SHA-256 publicado na release antes de executar o instalador.

<br>

---

<div align="center">

🔒 **Repositório Oficial Mantido por [Guihzzy](https://github.com/guihzzy)**

<sub>Feito com 💜 para quem só quer abrir a live em paz. Se ajudou, deixa uma ⭐ no repositório!</sub>

</div>
