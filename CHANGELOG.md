# Changelog

Todas as versões publicadas têm uma release no GitHub. A release recebe apenas
o setup NSIS; o `.exe` portátil não é anexado.

## [1.0.2] — 2026-12-22

### Corrigido

- **Validação de rotas não trava mais:** Adicionado timeout por servidor (TCP/ICMP)
  e timeout total na medição de rotas (`probe.rs`), além de watchdog na interface
  e proteção contra corridas entre medições. Quando o prazo termina ou algum
  `ping` trava, o app usa as rotas já medidas e o fallback por menor carga da
  Proton em vez de ficar carregando infinitamente em "Validando as rotas com menor ping".
- **Fluxo inicial mais direto:** Ao abrir o programa, ele instala o WireSock
  automaticamente se estiver ausente; em seguida pede login (se desconectado) e,
  assim que o login conclui (inclusive com 2FA), busca a melhor rota automaticamente
  sem travar o botão de login.
- **Liberação do bypass após achar rota:** O botão principal só libera a conexão
  quando uma rota válida é encontrada (ou um `.conf` é selecionado), exibindo o
  estado **VALIDANDO ROTA** durante a medição e liberando o bypass assim que a
  melhor rota é escolhida.
- **Timeout na listagem Proton:** A consulta de servidores (`/vpn/v1/logicals`)
  agora tem timeout explícito de 15 s para não segurar o modal em `0 de 64`.
- **Rota só no Discord:** O `-network-lock` do WireSock fica sempre desligado
  (ligado, ele bloqueava a internet dos outros aplicativos), o perfil nunca
  leva `DNS` (aplicado no host inteiro) e nomes genéricos como `Update.exe` não
  entram mais no `AllowedApps` sem caminho completo. Os outros aplicativos
  seguem na rede normal.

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
