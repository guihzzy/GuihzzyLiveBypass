### ✨ Novidades
- **Rota Proton automática na abertura:** O app mede os servidores sozinho ao abrir, sem clique em **Otimizar rota**. Se já existe um resultado salvo, ele é reaproveitado para não repetir a medição à toa.
- **Atualização automática:** Checagem ao abrir e a cada 5 minutos. Quando existe versão nova, aparece uma seta no canto superior direito que expande para **Atualizar** ao passar o mouse — baixa o novo setup, aplica e reinicia sozinho.

### 🐛 Correções & Melhorias
- **Versão dinâmica:** O título e o menu da bandeja mostram a versão lida do próprio app, sem texto fixo no código.
- **Barra de título limpa:** Versão e botões de janela perderam as caixas e bordas; fica só o ícone, com mudança de cor no hover.
- **Card de status sem caixas:** O painel de status e o selo de processos ficaram sem borda e sem pílula — só o texto e o ponto colorido.
- **CSS de volta:** O `.gitignore` passou a ignorar `/src`, e o Tailwind v4 pula o que está no `.gitignore` — a interface subia sem estilo. Agora o `index.css` declara a origem com `@source`.
- **Seleção de rota imediata:** Com a medição automática, a rota recomendada já aparece escolhida na abertura em vez de "Nenhuma rota...".
- **Fluxo de otimização:** O modal de progresso abre sozinho no primeiro carregamento e continua com cancelamento manual disponível.
