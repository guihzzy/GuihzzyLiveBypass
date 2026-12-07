# Publicação de versão

Checklist para cada versão do GuihzzyLiveBypass. A release publica **somente os
artefatos de distribuição**; `.exe` portátil, arquivos intermediários e
código-fonte ficam fora.

## 1. Subir a versão

A versão aparece em três lugares e precisa ser a mesma:

- `package.json` → `version`
- `src-tauri/Cargo.toml` → `version`
- `src-tauri/tauri.conf.json` → `version`

## 2. Chave de assinatura do updater

O auto-update é assinado com minisign. A chave **privada** fica fora do Git:

```text
D:\Codes\GuihzzyGoLiveBypass\.updater-keys\guihzzy-updater.key
```

A chave **pública** já está em `src-tauri/tauri.conf.json` → `plugins.updater.pubkey`.
Se a chave privada for perdida, o app instalado **não** aceita updates novos:
seria preciso reinstalar à mão.

## 3. Build

```powershell
cd golive-gui
$env:TAURI_SIGNING_PRIVATE_KEY='D:\Codes\GuihzzyGoLiveBypass\.updater-keys\guihzzy-updater.key'
npm run tauri build
```

Saídas em `src-tauri\target\release\bundle\nsis\`:

```text
GuihzzyLiveBypass_<versao>_x64-setup.exe       publicar
GuihzzyLiveBypass_<versao>_x64-setup.exe.sig   publicar
latest.json                                    publicar (gerado no passo 5)
```

O `.exe` portátil em `src-tauri\target\release\` **não** é publicado.

## 4. README, CHANGELOG e notas

Atualize antes da tag, porque a tag congela o que aparece no repositório:

- `README.md`: badge de versão e o bloco de novidades.
- `CHANGELOG.md`: bloco novo no topo, com data.
- `RELEASE_<versao>.md`: corpo da release no GitHub.

## 5. `latest.json`

O app consulta:

```text
https://github.com/guihzzy/GuihzzyLiveBypass/releases/latest/download/latest.json
```

Formato (`version` tem que ser **maior** que a do app instalado para o banner
aparecer):

```json
{
  "version": "1.0.1",
  "notes": "Resumo da versão.",
  "pub_date": "2026-12-08T00:00:00Z",
  "platforms": {
    "windows-x86_64": {
      "signature": "<conteúdo do .sig, em uma linha>",
      "url": "https://github.com/guihzzy/GuihzzyLiveBypass/releases/download/1.0.1/GuihzzyLiveBypass_1.0.1_x64-setup.exe"
    }
  }
}
```

Gere o `signature` lendo o `.sig` com `Get-Content ... -Raw` e removendo
espaços/quebras de linha.

## 6. Tag e release

A tag usa **apenas números**, sem prefixo:

```text
1.0.0
1.1.0
2.0.0
```

Nunca use `v1.0.0`. Versão estável é publicada como *latest*
(`prerelease=false`, `draft=false`). Pré-release recebe sufixo (`1.1.0-beta1`) e
**nunca** é publicada como latest.

Assets da release:

```text
GuihzzyLiveBypass_<versao>_x64-setup.exe
GuihzzyLiveBypass_<versao>_x64-setup.exe.sig
latest.json
```

Não anexe o `.exe` portátil, o código-fonte, o `dist` ou o `target`.

## 7. Conferir

- `releases/latest/download/latest.json` responde 200 e traz a versão nova.
- `version` do `latest.json` > versão do app instalado.
- `signature` do `latest.json` é igual ao `.sig` publicado.
- O asset `digest` bate com o SHA-256 do setup local.
- `prerelease=false` e `draft=false` para versões estáveis.
- O README aponta para `/releases/latest`.

## Observações

- Credenciais, tokens e a chave privada **não** entram no repositório, no
  README nem nos workflows.
- O que está fora do Git: `node_modules`, `dist`, `src-tauri/target`,
  `electron/`, `build/`, `assets/`, `scripts/` e `tests/` (restos do projeto
  Electron, não usados pelo app Tauri).
