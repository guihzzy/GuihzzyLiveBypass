# Publicação de versão

Checklist para cada versão do GuihzzyLiveBypass. A release publica **somente o
setup NSIS**; `.exe` portátil, arquivos intermediários e código-fonte ficam
fora.

## 1. Subir a versão

A versão aparece em três lugares e precisa ser a mesma:

- `package.json` → `version`
- `src-tauri/Cargo.toml` → `version`
- `src-tauri/tauri.conf.json` → `version`

## 2. Build

```powershell
cd golive-gui
npm run tauri build
```

Saídas:

```text
src-tauri\target\release\guihzzylivebypass.exe                                  (não publicar)
src-tauri\target\release\bundle\nsis\GuihzzyLiveBypass_<versao>_x64-setup.exe   (publicar)
```

Copie o setup para `release\` na raiz do projeto e calcule o hash:

```powershell
Get-FileHash .\release\GuihzzyLiveBypass_<versao>_x64-setup.exe -Algorithm SHA256
```

## 3. README, CHANGELOG e notas

Atualize antes da tag, porque a tag congela o que aparece no repositório:

- `README.md`: badges de versão, link de download, nome do asset, seção de
  SHA-256 e o texto "A versão atual é a **X.Y.Z**".
- `CHANGELOG.md`: bloco novo no topo, com data e listas *Adicionado* /
  *Corrigido*.
- `RELEASE_<versao>.md`: corpo da release no GitHub.

## 4. Tag e release

A tag usa **apenas números**, sem prefixo:

```text
1.0.0
1.1.0
2.0.0
```

Nunca use `v1.0.0`. Versão estável é publicada como *latest*
(`prerelease=false`, `draft=false`). Pré-release recebe sufixo (`1.1.0-beta1`) e
**nunca** é publicada como latest.

Anexo único:

```text
GuihzzyLiveBypass_<versao>_x64-setup.exe
```

Não anexe o `.exe` portátil, o código-fonte, o `dist` ou o `target`.

## 5. Conferir

- `https://api.github.com/repos/guihzzy/GuihzzyLiveBypass/releases/latest`
  mostra a tag nova no formato numérico.
- O asset `digest` bate com o SHA-256 do arquivo local.
- A release tem **um** asset e o nome tem a versão certa.
- `prerelease=false` e `draft=false` para versões estáveis.
- O README abre o link do asset da tag publicada.

## Observações

- Credenciais e tokens **não** entram no repositório, no README nem nos
  workflows.
- O que está fora do Git: `node_modules`, `dist`, `src-tauri/target`,
  `electron/`, `build/`, `assets/`, `scripts/` e `tests/` (restos do projeto
  Electron, não usados pelo app Tauri).
