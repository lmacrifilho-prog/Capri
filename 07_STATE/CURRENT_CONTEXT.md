# Contexto atual da Capri — M0005 concluída; próxima M0006

**Atualizado:** 2026-12-15 (America/Sao_Paulo)  
**M0004:** DONE — PR #8 integrada; commit `002bf160344361b6191f7e3f6bceed31eaa69f8c`.  
**M0005:** DONE — 6/6 critérios PASS na branch da missão.  
**Próxima missão:** M0006 — Shell, navegação e estrutura visual (**READY; não iniciada**).  
**Branch M0005:** `mission/M0005-gpui-app-foundation`.  
**Commit de código validado:** `5bf991109b0abbda68b44321b3e34ec3edae282b`.  
**PR #9:** OPEN, DRAFT, sem merge. Main ainda está no commit de M0004; a integração requer aprovação humana.

## Entrega M0005

Workspace de quatro crates. GPUI/gpui_platform 0.3.0 pinados; Cargo.lock v4 versionado. Domain/Application sem I/O; Infrastructure é fronteira vazia e independente; Desktop tem entrypoint, root view, TestApp e janela nativa.

## Evidência final

- Run #55 push: SUCCESS no job Windows x64 MSVC — https://github.com/macrifilho13-netizen/Capri/actions/runs/49602315445.
- Run #56 PR: SUCCESS integral — https://github.com/macrifilho13-netizen/Capri/actions/runs/49602334877.
- Windows 11 ARM64: fmt, Clippy, testes e build Release x64 passaram.
- Smoke visual: HWND Capri identificado, PrintWindow capturou a janela 1040×788, amostragem 130×99 / 14 cores; PNG inspecionado mostra a UI Capri.
- Lifecycle: WM_CLOSE e ExitCode 0.
- PNG versionado: `07_STATE/EVIDENCE/M0005/capri-run56-windows11-arm64.png`.

## Limites e riscos residuais

A execução de desktop usou Windows 11 Enterprise ARM64 com app x64 emulado; não comprova hardware x64 nativo nem Windows 10 22H2. Working tree local original continua NOT_VERIFIED. GPUI 0.3.0 é pré-1.0. Esses limites estão registrados no mission report e no RISK_REGISTER.

## Próximo passo e autoridade

M0006 está READY e é a próxima missão pela ordem. Antes de iniciar sua branch, obter aprovação humana para integrar a PR #9; não mesclar nem retirar o Draft automaticamente. Após o merge, confirmar que main contém M0005, recuperar o estado atualizado e executar exclusivamente M0006. M0007 também está READY pelas dependências, mas não deve ser executada em paralelo.
