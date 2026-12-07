# GuihzzyLiveBypass 1.0.0

Primeira versão pública do GuihzzyLiveBypass: túnel WireGuard isolado apenas
para o Discord no Windows, com ProtonVPN, otimização de rota e troca automática
quando o servidor cai.

## Download

Anexo desta release:

```text
GuihzzyLiveBypass_1.0.0_x64-setup.exe
```

SHA-256:

```text
5706476CA1F68B42D51197081327CC23126A835D2F8EE2B536A154C1C6A28F39
```

O `.exe` portátil **não** é publicado. Baixe apenas o setup.

## Destaques

- Túnel WireGuard por aplicativo: somente Discord, DiscordPTB, DiscordCanary,
  DiscordDevelopment e Update entram na VPN.
- Discord vanilla, sem substituir `app.asar` e sem Vencord/Equicord.
- Login Proton com SRP-6a, 2FA e verificação humana.
- Otimização de rotas Proton por latência, carga e saturação.
- Troca automática de rota com saúde lida do log do WireSock:
  handshake sem resposta, log parado ou processo morto disparam o failover.
- Até 3 rotas alternativas testadas; a nova só é aceita depois do handshake.
- Discord permanece aberto durante a troca; rollback para a rota anterior se
  nenhuma candidata responder.
- Suporte a `.conf` próprio com split tunnel e `PersistentKeepalive` garantido.
- Instalação assistida do WireSock via `winget`.
- Reinício automático do Discord dentro do túnel ao ativar.
- Restaurar internet, bandeja, janela compacta, modo desenvolvedor e logs.
- Sessão Proton protegida com DPAPI; a senha não é armazenada.

## Requisitos

- Windows 10/11 x64
- WireSock VPN Client
- Conta ProtonVPN (free ou paga) ou um `.conf` WireGuard
- UAC/administrador para criar o túnel

## Instalação

1. Baixe `GuihzzyLiveBypass_1.0.0_x64-setup.exe`.
2. Execute o instalador.
3. Se o SmartScreen avisar, use **Mais informações → Executar assim mesmo**.
4. Abra o app, conecte a Proton ou carregue o `.conf` e clique em
   **Iniciar Bypass**.

## Limitações conhecidas

- Somente Windows x64.
- Instalador sem assinatura digital; confira o SHA-256.
- Sem o app elevado, cada troca automática de rota pede confirmação do UAC.
- O failover automático vale para rotas Proton; `.conf` próprio não tem rota
  alternativa gerenciada pelo app.
- Servidores gratuitos da Proton podem ficar sobrecarregados.

## Aviso

Projeto não afiliado ao Discord ou à Proton AG. O uso de bypass de região pode
contrariar os termos das plataformas; use por sua conta e risco.
