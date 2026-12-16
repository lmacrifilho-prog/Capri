# M0005 — Smoke test manual e automatizado da janela GPUI no Windows

O workflow valida a aplicação em Windows x64 MSVC e executa smoke adicional no Windows 11 Enterprise ARM64, utilizando o binário x64 sob emulação. O teste encontra o HWND superior pertencente ao PID da Capri, confere o título **Capri**, tenta ativá-lo (best-effort), captura o HWND via Win32 `PrintWindow`, salva PNG e fecha com `WM_CLOSE`. A imagem precisa ser inspecionada; OOBE, overlay, tela preta, uniforme ou outra janela não comprovam a UI Capri.

## Pré-requisitos para teste manual

- Windows 11 x64 ou Windows 10 22H2 x64 em desktop interativo.
- Visual Studio Build Tools 2022 com MSVC x64/x64 e Windows SDK.
- Rust/Cargo 1.100.1, target `x86_64-pc-windows-msvc`, rustfmt e clippy.
- Repositório Capri na branch/commit em revisão.

## Execução manual

Na raiz do repositório, em PowerShell:

```powershell
cargo +1.100.1 run --locked -p capri-desktop --target x86_64-pc-windows-msvc
```

Resultado esperado: abre janela nativa com título **Capri** e conteúdo centralizado. Feche pelo X ou Alt+F4. O processo `capri.exe` deve encerrar sem crash nem processo órfão.

Após build Release:

```powershell
cargo +1.100.1 build --locked -p capri-desktop --release --target x86_64-pc-windows-msvc
./scripts/dev/test-window-lifecycle.ps1 -ExecutablePath ./target/x86_64-pc-windows-msvc/release/capri.exe
```

Para capturar PNG do HWND:

```powershell
./scripts/dev/test-window-lifecycle.ps1 -ExecutablePath ./target/x86_64-pc-windows-msvc/release/capri.exe -ScreenshotPath ./artifacts/capri-window.png
```

O script verifica janela por PID/título, tenta foreground (best-effort), renderiza o HWND específico com `PrintWindow`, amostra a imagem em grade densa, rejeita falha ou imagem uniforme, salva PNG e exige ExitCode 0. O foco de janela não é requisito porque runners podem bloquear foreground; a identidade do HWND e o conteúdo do PNG são obrigatórios.

## Resultado automatizado final — 2026-12-15

- Commit de código validado: `5bf991109b0abbda68b44321b3e34ec3edae282b`.
- Run #56 PR: https://github.com/macrifilho13-netizen/Capri/actions/runs/49602334877 — SUCCESS nos dois jobs (Windows x64 MSVC / Rust 1.100.1 e Windows 11 Enterprise desktop / native GUI smoke).
- No Windows 11 Enterprise ARM64, o binário x64 compilou em Release; fmt, Clippy e testes passaram. O runner não concedeu foreground, então o script usou PrintWindow no HWND verificado.
- Resultado do script: HWND PID 2908, título Capri, bounds 1040×788, 14 cores em grade 130×99; PNG salvo. `WM_CLOSE` encerrou o PID com ExitCode 0.
- PNG inspecionado e versionado como PNG indexado de 16 cores (re-encoding visual, preservando layout/título/conteúdo): `07_STATE/EVIDENCE/M0005/capri-run56-windows11-arm64.png`; SHA-256 `c12d051ec0b9b8b1e97c5cf19850e3ebb664fdcb640442527a1751faeaa5c859`. O original do runner está retido no artefato Actions #56, ID `16912090396`.
- Artefato temporário Actions: ID `16912090396`, nome `capri-windows11-desktop-49602334877`, digest ZIP SHA-256 `928a13e6fa381c133d73b5ed0dec1cd05870a8973ebb3f1362b724b7f62669bb`.
- Run #55 push: SUCCESS no job Windows x64 MSVC; job desktop é PR-only.
- Histórico: #45 OOBE rejeitada; #51 foreground bloqueado antes de PrintWindow; #54 falso negativo de amostragem esparsa (3 cores). A correção da grade foi validada em #56.

## Registro obrigatório

Anote commit, edição/versão/build Windows, arquitetura do sistema e binário, Rust/Cargo, MSVC/SDK, inspeção visual do PNG, fechamento X/Alt+F4 e saída do processo. Exemplo:

```powershell
Get-ComputerInfo | Select-Object WindowsProductName, WindowsVersion, OsBuildNumber, OsArchitecture
rustc +1.100.1 -vV
cargo +1.100.1 --version
```

## Limites de evidência

- Windows Server 2022 e TestApp headless não comprovam observação visual desktop.
- Windows 11 Enterprise ARM64 com app x64 emulado não é hardware x64 nativo.
- Não declarar Windows 10 22H2 sem executar nesse sistema.
- O teste final comprova a janela no ambiente de runner descrito; outras matrizes precisam de validação própria.
