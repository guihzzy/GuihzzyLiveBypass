# Changelog

Todas as versões publicadas têm uma release no GitHub. A release recebe apenas
o setup NSIS; o `.exe` portátil não é anexado.

## [1.0.1] — 2026-12-07

### Adicionado

- Atualização automática: checagem ao abrir e a cada 5 minutos, com seta no
  canto superior que expande para **Atualizar**, baixa, aplica e reinicia.

### Corrigido

- A rota Proton é medida automaticamente ao abrir o app; não é mais necessário
  clicar em **Otimizar rota**. Resultado salvo continua sendo reaproveitado.
- A versão no título e na bandeja vem do próprio app, sem texto fixo.
- Interface deixou de subir sem CSS: o Tailwind v4 ignora o que está no
  `.gitignore`, e o `/src` tinha passado a ser ignorado. O `index.css` agora
  declara a origem com `@source`.

## [1.0.0] — 2026-12-07

### Adicionado

- Primeira versão pública do GuihzzyLiveBypass.
- Túnel WireGuard por aplicativo para Discord, DiscordPTB, DiscordCanary,
  DiscordDevelopment e Update via WireSock/WFP.
- Login Proton com SRP-6a, 2FA e verificação humana.
- Otimização de rotas Proton por latência, carga e saturação.
- Troca automática de rota com saúde lida do log do `wiresock-client`.
- Teste de até 3 rotas alternativas com confirmação de handshake e rollback.
- Suporte a arquivo `.conf` próprio com split tunnel e keepalive garantido.
- Instalação assistida do WireSock via `winget`.
- Reinício do Discord dentro do túnel ao ativar o bypass.
- Restaurar internet, bandeja, janela compacta, modo desenvolvedor e logs.
- Sessão Proton protegida com DPAPI.

### Corrigido

- O botão de parar não fica mais preso esperando UAC indefinidamente.
- O monitor de rota não ressuscita mais o túnel depois de parar o bypass.
- Rotas `.conf` sem `PersistentKeepalive` não ficam mais mudas após um tempo.
