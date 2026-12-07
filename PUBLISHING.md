# Publicação de versão

Checklist para cada versão do GuihzzyLiveBypass. A release publica **somente o
setup NSIS**; `.exe` portátil e arquivos intermediários ficam fora.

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

## 3. README e CHANGELOG

Atualize antes da tag, porque a tag congela o que aparece no repositório:

- `README.md`: badges de versão, link de download, nome do asset, seção de
  SHA-256 e o texto "A versão atual é a **X.Y.Z**".
- `CHANGELOG.md`: bloco novo no topo, com data e listas *Adicionado* /
  *Corrigido*.
- `RELEASE_v<versao>.md`: corpo da release no GitHub.

## 4. Tag e release

Tag `v<versao>`, marcada como *latest* quando for estável. Pré-release recebe
sufixo (`-beta1`) e **nunca** é publicada como latest.

Anexo único:

```text
GuihzzyLiveBypass_<versao>_x64-setup.exe
```

## 5. Conferir

- `https://api.github.com/repos/guihzzy/GuihzzyLiveBypass/releases/latest`
  mostra a tag nova.
- O asset `digest` bate com o SHA-256 do arquivo local.
- A release tem **um** asset e o nome tem a versão certa.
- `prerelease=false` e `draft=false` para versões estáveis.

## Observações

- Credenciais e tokens **não** entram no repositório nem no README.
- O que está fora do Git: `node_modules`, `dist`, `src-tauri/target`,
  `electron/`, `build/`, `assets/`, `scripts/` e `tests/` (restos do projeto
  Electron, não usados pelo app Tauri).
