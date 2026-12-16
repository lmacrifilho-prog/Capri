# Ambiente Windows reproduzível — Capri 1.0

**Estado:** baseline de toolchain para a fundação; validação de runtime do produto ainda depende de M0005.  
**Plataforma de build:** Windows x64 / MSVC.  
**Data da verificação de fontes:** 2026-12-15.

## 1. Limite desta fundação

O repositório de entrada da M0004 continha apenas o playbook Markdown: não havia `Cargo.toml` de workspace, binário, crate de aplicação, script PowerShell nem GitHub Actions. Esta missão cria apenas um crate de smoke test isolado em `tooling/toolchain-smoke/`.

O smoke test demonstra que Rust, Cargo, MSVC, linker e Windows SDK conseguem compilar, testar e executar um binário mínimo para `x86_64-pc-windows-msvc`. Ele **não** prova que GPUI inicia uma janela, que Capri compila, nem que APIs Windows/UIA/COM/SQLite funcionem em runtime. A criação do workspace real e da janela GPUI pertence à M0005.

## 2. Toolchain fixada

As versões abaixo são baseline deliberada para o início da implementação. Não use `stable`, `latest`, `windows-latest`, ranges flutuantes ou wildcard para dependências de produção.

| Componente | Versão fixada | Finalidade / origem |
|---|---:|---|
| Rust toolchain | `1.100.1` | Compilador e bibliotecas Rust; release oficial de 2026-11-27. |
| Rust target | `x86_64-pc-windows-msvc` | ABI x64/MSVC, única arquitetura do build-base 1.0. |
| Rust components | `rustfmt`, `clippy` | Formatação e lint do toolchain fixado. |
| Visual Studio Build Tools 2022 (setup local) | `17.14.46`, build `17.14.37930.15` | Bootstrapper fixo oficial Microsoft. A CI observada usa Visual Studio Enterprise `17.14.37906.3` (17.14.45); o pin do toolset MSVC abaixo é verificado separadamente. |
| MSVC C++ x64/x64 toolset | `14.44.35207` | Compilador/linker nativo necessário para Rust MSVC. Validado pelo script através de `VsDevCmd`. |
| Windows SDK | `10.0.26100.0` | Headers e bibliotecas Windows x64. |
| GitHub Actions runner | `windows-2022` | Ambiente de CI; imagem é atualizada pela GitHub e não é imutável. A execução registra versão real da imagem e ferramentas. |
| `actions/checkout` | `v7.0.1`, commit `3d3c42e5aac5ba805825da76410c181273ba90b1` | Checkout com SHA completo imutável; `persist-credentials: false`. |
| GPUI | `gpui = "=0.3.0"` | Framework de apresentação; Apache-2.0; pré-1.0. |
| GPUI platform | `gpui_platform = "=0.3.0"` | Backend de plataforma pareado com GPUI 0.3.0. |
| SQLite wrapper | `rusqlite = { version = "=0.44.0", features = ["bundled"] }` | Wrapper Rust MIT; SQLite embutido evita depender de DLL/SQLite instalado no host. |
| SQLite embarcado pelo wrapper | `3.55.0` via `libsqlite3-sys 0.41.0` | Acima do mínimo arquitetural `3.51.3`; código-fonte SQLite é domínio público. |

Fontes oficiais e referências primárias:

- Rust releases: https://doc.rust-lang.org/releases.html
- Rust 1.100.1 announcement: https://blog.rust-lang.org/2026/11/27/Rust-1.100.1/
- Rust Windows/MSVC installation: https://rust-lang.github.io/rustup/installation/windows.html
- Visual Studio 2022 release history (builds and fixed bootstrappers): https://learn.microsoft.com/visualstudio/releases/2022/release-history
- Fixed Visual Studio Build Tools 17.14.46 bootstrapper: https://download.visualstudio.microsoft.com/download/pr/b56fea77-2133-4e37-9404-fb00a1e401b8/c5d7560fc9ceb3a76a9acc4fa788067d1835fdc6ac07529f35ebce0627d2e712/vs_BuildTools.exe
- Windows SDK downloads: https://learn.microsoft.com/windows/apps/windows-sdk/downloads
- `gpui` 0.3.0: https://docs.rs/crate/gpui/0.3.0
- `gpui_platform` 0.3.0: https://docs.rs/crate/gpui_platform/0.3.0
- GPUI upstream repository: https://github.com/zed-industries/gpui
- GPUI versioning and paired-release guidance: https://gpui.rs/docs/reference/versioning/
- `rusqlite` 0.44.0: https://docs.rs/crate/rusqlite/0.44.0
- `libsqlite3-sys` 0.41.0: https://docs.rs/crate/libsqlite3-sys/0.41.0
- SQLite copyright/license: https://www.sqlite.org/copyright.html
- `actions/checkout` v7.0.1: https://github.com/actions/checkout/releases/tag/v7.0.1
- Windows 2022 runner image inventory: https://github.com/actions/runner-images/blob/main/images/windows/Windows2022-Readme.md

### 2.1 Observações de compatibilidade

GPUI é pré-1.0, pode conter breaking changes e não garante MSRV; sua documentação informa que acompanha a versão estável recente do Rust. Portanto, o pin GPUI 0.3.0 + Rust 1.100.1 é uma baseline testável, não uma garantia de compilação. A prova efetiva do par depende do build GPUI real em M0005.

`gpui` e `gpui_platform` devem permanecer na mesma release. Não atualizar apenas um deles. Mudança futura exige revisão das notas upstream, changelog, licença e testes.

`rusqlite` 0.44.0 usa `libsqlite3-sys` 0.41.0 e, com a feature `bundled`, incorpora SQLite 3.55.0. Isso atende ao mínimo arquitetural SQLite 3.51.3. O lockfile transitivo do workspace de produção deve ser gerado e versionado quando M0005/M0008 integrar esse wrapper; este smoke crate não adiciona dependências externas.

## 3. Instalação limpa

Execute em PowerShell 7 ou Windows PowerShell com uma conta administradora apenas para a etapa do Visual Studio. Não desative UAC, antivírus ou controles de segurança.

### 3.1 Visual Studio Build Tools e Windows SDK

Baixe o bootstrapper de versão fixa a partir do link Microsoft da tabela acima. Verifique a assinatura Authenticode antes da instalação:

```powershell
$installer = Join-Path $env:TEMP "vs_BuildTools_17.14.46.exe"
Invoke-WebRequest `
  -Uri "https://download.visualstudio.microsoft.com/download/pr/b56fea77-2133-4e37-9404-fb00a1e401b8/c5d7560fc9ceb3a76a9acc4fa788067d1835fdc6ac07529f35ebce0627d2e712/vs_BuildTools.exe" `
  -OutFile $installer

$signature = Get-AuthenticodeSignature -FilePath $installer
if ($signature.Status -ne "Valid" -or $signature.SignerCertificate.Subject -notmatch "Microsoft Corporation") {
    throw "Assinatura Microsoft inválida ou não verificável."
}

$process = Start-Process -FilePath $installer -Verb RunAs -Wait -PassThru -ArgumentList @(
  "--quiet", "--wait", "--norestart", "--nocache",
  "--installPath", "C:\BuildTools",
  "--add", "Microsoft.VisualStudio.Workload.VCTools",
  "--add", "Microsoft.VisualStudio.Component.VC.Tools.x86.x64",
  "--add", "Microsoft.VisualStudio.Component.Windows11SDK.26100"
)
if ($process.ExitCode -notin @(0, 3010)) {
    throw "Instalação do Visual Studio Build Tools falhou: exit code $($process.ExitCode)."
}
```

O comando acima solicita instalação elevada porque o Visual Studio instala ferramentas compartilhadas no sistema. Confira o resultado no Visual Studio Installer; não considere o processo concluído se houver código de saída de falha ou instalação pendente de reinicialização.

### 3.2 Rust

Instale `rustup` pelo procedimento oficial para Windows: https://rust-lang.github.io/rustup/installation/windows.html

Depois, na raiz do repositório, o arquivo `rust-toolchain.toml` seleciona Rust `1.100.1`, perfil `minimal`, `rustfmt`, `clippy` e o target MSVC x64. A instalação explícita equivalente é:

```powershell
rustup toolchain install 1.100.1 --profile minimal --component rustfmt --component clippy --target x86_64-pc-windows-msvc
rustup target add x86_64-pc-windows-msvc --toolchain 1.100.1
rustup component add --toolchain 1.100.1-x86_64-pc-windows-msvc rustfmt clippy
```

Feche e reabra o terminal após instalar Visual Studio e Rust para recarregar o `PATH`.

### 3.3 Obter o código e validar

```powershell
git clone https://github.com/macrifilho13-netizen/Capri.git
Set-Location Capri
git switch main
git pull --ff-only
.\scripts\dev\validate-windows.ps1
```

Para validar uma branch de trabalho, substitua `main` pelo nome da branch autorizada. O script falha de forma explícita se toolchain, target, MSVC ou SDK não corresponderem à baseline.

## 4. Verificações executadas pelo PowerShell

`scripts/dev/validate-windows.ps1`:

1. Identifica nome/edição/build do Windows, arquitetura do processo, dados do runner e versão instalada do Visual Studio.
2. Confirma Rust/Cargo `1.100.1` e host/target `x86_64-pc-windows-msvc`.
3. Localiza a instalação MSVC via `vswhere`, carrega `VsDevCmd.bat` para o processo PowerShell e exige MSVC `14.44.35207`.
4. Exige Windows SDK `10.0.26100.0` (headers e bibliotecas x64).
5. Confirma que `rustfmt` e `clippy` estão instalados no toolchain-alvo; falha com o comando exato de recuperação quando um componente falta.
6. Confirma que `.gitignore` cobre `.env`, `.secrets` e saídas de build; verifica caminhos versionados de segredo conhecidos.
7. Executa, sem action de cache e sem secret de produto:
   - `cargo fmt --all -- --check`
   - `cargo clippy --locked --all-targets -- -D warnings`
   - `cargo test --locked --target x86_64-pc-windows-msvc`
   - `cargo build --release --locked --target x86_64-pc-windows-msvc`
   - `cargo run --release --locked --target x86_64-pc-windows-msvc`

Os comandos são limitados a `tooling/toolchain-smoke`; não existe um Cargo workspace Capri nesta missão.

## 5. CI

O workflow `.github/workflows/windows-ci.yml` roda em `windows-2022` para pushes em `main`/`mission/**`, PRs direcionadas a `main` e acionamento manual. A CI instala explicitamente `rustfmt` e `clippy` no toolchain alvo e reutiliza o mesmo PowerShell local. A imagem hospedada é mutável; o run #5 aprovado observou Windows Server 2022 Datacenter build 20348, imagem `windows-2022` versão `20261207.389.1` e Visual Studio Enterprise `17.14.37906.3`, com MSVC `14.44.35207` e Windows SDK `10.0.26100.0`. O script imprime OS, `ImageOS`, `ImageVersion`, Visual Studio, MSVC e SDK e valida as versões críticas.

Antes do validador, o workflow instala explicitamente Rust `1.100.1` com perfil `minimal`, target `x86_64-pc-windows-msvc`, `rustfmt` e `clippy` por `rustup toolchain install`. Assim, a execução não depende do fallback de auto-instalação implícita do rustup. A action de checkout usa SHA completo, permissão mínima `contents: read`, e `persist-credentials: false`. Não há actions de cache, artifacts, publicação ou secrets. Não se deve introduzir cache até haver justificativa e política explícita de chave, escopo e descarte.

## 6. Secrets, variáveis, caches e artefatos

- Não versionar `.env`, `.env.*`, `.secrets/`, tokens, certificados privados, arquivos `.pfx`/`.p12`, chaves privadas ou banco local.
- `.env.example` pode conter somente nomes de variáveis e valores fictícios não sensíveis.
- Nunca inserir secret em argumento de linha de comando, output de CI, logs, arquivo de diagnóstico ou prompt.
- `CARGO_HOME` e `RUSTUP_HOME` pertencem ao perfil do usuário; não os copiar para o repositório.
- `target/`, `build/`, `dist/`, `artifacts/`, logs e estado local do Visual Studio ficam ignorados pelo Git.
- O workflow não configura action de cache, secrets próprios, upload de artefatos nem egress a provider. O checkout recebe um `GITHUB_TOKEN` efêmero com escopo `contents: read`; `persist-credentials: false` impede sua persistência no repositório local. Nenhum secret de produto é passado ao script.
- Credenciais futuras de providers permanecem no Windows Credential Manager conforme ADR-CAPRI-013, não em variável de ambiente permanente.

## 7. Matriz Windows e lifecycle

| Ambiente | Papel | Estado nesta missão |
|---|---|---|
| Windows 10 22H2 x64, build 19045 | Compatibilidade histórica aprovada em DEC-006 | Runtime da Capri ainda NOT_VERIFIED; smoke real de janela e APIs é gate de M0005/M0017. |
| Windows 11 x64 | Ambiente secundário recomendado | Runtime da Capri ainda NOT_VERIFIED; deve registrar edição/build/patch em M0005/M0017. |
| GitHub Actions `windows-2022` | Build/CI MSVC | Ambiente de compilação hospedado; não substitui teste de runtime em Windows 10/11 desktop. |

**Aviso de ciclo de vida:** o suporte regular do Windows 10 22H2 para Home, Pro, Enterprise e Education terminou em **14/10/2025**. Windows 10 LTSC/IoT LTSC tem ciclo próprio; ESU depende de inscrição/edição elegível e não equivale ao suporte regular geral. Compatibilidade técnica solicitada em DEC-006 não deve ser anunciada como suporte de segurança vigente. Cada ensaio precisa registrar edição, build, patch level e situação ESU/LTSC. A recomendação de uso conectado é Windows 11 com suporte vigente.

## 8. Recuperação de erros frequentes

- **`link.exe` ou `cl.exe` não encontrado:** abra novo terminal após instalar o Build Tools; rode o validador, que carrega `VsDevCmd.bat`. Verifique a workload Desktop C++ e o componente x64/x64.
- **MSVC toolset divergente:** instale/ative a versão fixada `14.44.35207` pelo Visual Studio Installer e confirme a seleção via `VsDevCmd`; não aceite silenciosamente uma versão próxima nem troque o pin por `14.52.37029` sem nova evidência e revisão.
- **SDK ausente:** instale o componente `Microsoft.VisualStudio.Component.Windows11SDK.26100`; confirme `Include\10.0.26100.0` e `Lib\10.0.26100.0`.
- **Target Rust ausente:** rode o `rustup target add` da seção 3.2; não troque para GNU.
- **Rust divergente:** verifique se a raiz do repositório contém `rust-toolchain.toml` e se `rustup` está no PATH. Não altere o pin só para contornar falha local.
- **Falha em download/servidor corporativo:** preserve o erro e a origem; não desative TLS, assinatura, proxy corporativo ou antivírus como workaround.
- **Falha do smoke test:** mantenha o exit code e o output sanitizado; não a classifique como falha de GPUI.

## 9. Limitações e próximos gates

- Não foi possível identificar o hardware, edição/build Windows ou ferramentas da estação local original através da integração GitHub; esses dados permanecem `NOT_VERIFIED`.
- A CI hospedada valida build em Windows Server 2022 build 20348, não janela GPUI nem runtime em Windows 10 22H2/Windows 11 desktop.
- GPUI 0.3.0 ainda precisa ser compilada com esta toolchain no workspace real em M0005. O upstream não oferece garantia MSRV.
- O lockfile de produção e a auditoria de todo o grafo transitivo GPUI/SQLite serão criados quando os crates reais forem integrados. Não declarar todas as dependências transitivas do app congeladas nesta fase.
- Nenhum componente de produto, provider, storage runtime, janela ou API de automação é implementado pelo smoke crate.

## 10. Execução de validação registrada

Em 2026-12-15, o GitHub Actions run #5 passou no evento push da branch M0004:

- URL: https://github.com/macrifilho13-netizen/Capri/actions/runs/49457507559
- OS: Windows Server 2022 Datacenter, build 20348, AMD64.
- Imagem: windows-2022 / 20261207.389.1.
- Visual Studio Enterprise: 17.14.37906.3.
- MSVC: 14.44.35207.
- Windows SDK: 10.0.26100.0.
- Rust/Cargo: 1.100.1.
- Resultados: rustfmt PASS; Clippy PASS com -D warnings; 1 teste PASS; build release PASS; execução PASS, saída "Capri Windows toolchain smoke: windows x86_64 0.1.0".

As quatro primeiras execuções falharam durante o ajuste do baseline e foram preservadas no histórico do GitHub Actions: (1) toolset MSVC 14.52.37029 não presente na imagem (substituído por 14.44.35207, observado e validado); (2) componente rustfmt ausente (instalação explícita no workflow); (3) Clippy rejeitou uma asserção constante (invariante movida para verificação const de compilação); (4) rustfmt exigiu normalização da formatação. O baseline foi corrigido com base nos resultados observados, sem desativar verificações. O run #5 é a execução final aprovada.

O run #5 não compila GPUI nem testa janela/runtime Capri; ele comprova apenas a toolchain e o smoke crate isolado. A instalação local do Visual Studio pelo bootstrapper está documentada, mas não foi executada pelo runner, que já recebe Visual Studio/SDK pré-provisionados.


## 11. Validação da correção da CI

A revisão técnica corrigiu a instalação implícita da toolchain. O workflow agora instala explicitamente Rust `1.100.1`, perfil `minimal`, target `x86_64-pc-windows-msvc`, `rustfmt` e `clippy` antes do validador.

Commit da correção: `2d0c8b56d616d8cd3cfdad950dca1e1716416211`.

- Run #13 (push): https://github.com/macrifilho13-netizen/Capri/actions/runs/49460731497 — `success`.
- Run #14 (pull_request): https://github.com/macrifilho13-netizen/Capri/actions/runs/49460739153 — `success`.
- Os logs de ambos confirmam o comando `rustup toolchain install 1.100.1 --profile minimal --component rustfmt --component clippy --target x86_64-pc-windows-msvc` e não mostram aviso de instalação implícita/deprecada.

A atualização documental e do handoff foi commitada em `1224e6b05d95514c6698a75b749f0981b84d6596`; os runs #15 (push) e #16 (pull_request) também passaram:

- https://github.com/macrifilho13-netizen/Capri/actions/runs/49460822656
- https://github.com/macrifilho13-netizen/Capri/actions/runs/49460831586

A PR permanece OPEN e não mesclada; a conclusão do CI não equivale à autorização de merge.
