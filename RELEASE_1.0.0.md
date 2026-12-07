### ✨ Novidades
- **Atualizações automáticas:** O app checa por versão nova ao abrir e depois a cada 5 minutos. Quando existe atualização, aparece uma seta no canto superior direito que expande para **Atualizar** ao passar o mouse — baixa o novo setup, aplica e reinicia sozinho.
- **Túnel WireGuard por aplicativo:** O WireSock aplica o túnel via WFP **somente** em `Discord.exe`, `DiscordPTB.exe`, `DiscordCanary.exe`, `DiscordDevelopment.exe` e `Update.exe`. Navegador, jogos e o restante do Windows seguem na rede normal.
- **Go Live e câmera liberados:** O client entra no túnel já reiniciado e a saída de região deixa de bloquear a transmissão.
- **Discord vanilla:** Nada de substituir `app.asar`, instalar Vencord/Equicord ou modificar a instalação do Discord.
- **ProtonVPN nativo:** Login com SRP-6a, suporte a 2FA e verificação humana, com plano gratuito ou pago.
- **Otimização de rotas:** Medição de latência dos servidores Proton com ranking por ping, carga e saturação.
- **Troca automática de rota:** Saúde lida do log do `wiresock-client` (amostras de 3s, 4 falhas consecutivas, carência de 12s). Testa até 3 rotas candidatas, só aceita a nova depois do handshake, mantém o Discord aberto e faz rollback para a rota anterior se nenhuma responder.
- **Arquivo `.conf` próprio:** Importe qualquer configuração WireGuard — o app injeta o split tunnel do Discord e garante o `PersistentKeepalive`.
- **WireSock assistido:** Instalação automática pelo `winget` (`NTKERNEL.WireSockVPNClientCLI`) quando o cliente não está presente.
- **Restaurar internet:** Encerra o túnel, limpa a trava de rede e o cache DNS.
- **Interface completa:** Bandeja, janela compacta, animações configuráveis, logs, modo desenvolvedor e selo **Bypass Conectado**.
- **Sessão protegida:** Tokens Proton salvos com DPAPI no Windows; a senha nunca é gravada.

### 🐛 Correções & Melhorias
- **Botão Parar sem travar:** Estado `Stopping` imediato, época de túnel e encerramento limitado a ~4s, sem espera indefinida por UAC.
- **Saúde do túnel mais precisa:** Handshake sem resposta, log parado e processo morto passam a disparar o failover corretamente.
- **Estados de UI novos:** `switching` e `stopping` refletidos no orbe, na barra lateral e no menu da bandeja.
- **Keepalive garantido:** Perfis `.conf` personalizados recebem o `PersistentKeepalive` automaticamente.
- **Isolamento preservado:** O filtro continua restrito aos processos do Discord, sem ampliar para a máquina inteira.
