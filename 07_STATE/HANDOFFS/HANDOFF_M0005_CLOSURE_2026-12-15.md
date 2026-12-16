# HANDOFF — M0005 encerrada / 2026-12-15

**Missão:** M0005 — Fundação GPUI  
**Estado:** DONE — 6/6 critérios PASS.  
**Branch:** `mission/M0005-gpui-app-foundation`  
**Commit de código validado:** `5bf991109b0abbda68b44321b3e34ec3edae282b`  
**PR:** https://github.com/macrifilho13-netizen/Capri/pull/9 (OPEN, DRAFT, sem merge)  
**Main:** `002bf160344361b6191f7e3f6bceed31eaa69f8c` (M0004; integração M0005 pendente).

## Resultado definitivo

Run #56 PR SUCCESS: https://github.com/macrifilho13-netizen/Capri/actions/runs/49602334877. Os dois jobs foram aprovados:
- Windows x64 MSVC / Rust 1.100.1 — SUCCESS.
- Windows 11 Enterprise desktop / native GUI smoke — SUCCESS.

O job desktop compilou e testou a matriz x64 em runner Windows 11 ARM64, encontrou o HWND do PID 2908, capturou a janela com PrintWindow, gerou PNG de 1040×788 (grade 130×99, 14 cores) e fechou com WM_CLOSE / ExitCode 0. A inspeção visual mostra o título “Capri” e o texto central “Capri”. O PNG está versionado em `07_STATE/EVIDENCE/M0005/capri-run56-windows11-arm64.png`.

Run #55 push também passou no job Windows x64 MSVC: https://github.com/macrifilho13-netizen/Capri/actions/runs/49602315445.

## Correção que desbloqueou a captura

Commit `5bf991109b0abbda68b44321b3e34ec3edae282b` alterou a amostragem do script `scripts/dev/test-window-lifecycle.ps1`, densificando a grade de pixels. A verificação de imagem uniforme foi preservada. No runner, foreground não foi concedido; o script emitiu warning e continuou corretamente com PrintWindow no HWND validado.

## Critérios

| AC | Estado | Evidência |
|---|---|---|
| AC-M0005-01 | PASS | PNG inspeccionado e versionado; run #56 |
| AC-M0005-02 | PASS | WM_CLOSE / ExitCode 0; run #56 |
| AC-M0005-03 | PASS | Pins, lockfile e CI --locked; run #56 |
| AC-M0005-04 | PASS | Root view sem I/O; revisão estática |
| AC-M0005-05 | PASS | fmt, Clippy, testes, build Release; runs #55/#56 |
| AC-M0005-06 | PASS | Fronteiras de quatro crates; CI de workspace |

## Limites residuais

O runner de desktop é Windows 11 Enterprise ARM64 e executa binário x64 sob emulação. Isso não demonstra compatibilidade em hardware x64 nativo nem em Windows 10 22H2. A working tree local original não foi inspecionada. Esses limites estão registrados no RISK_REGISTER e não foram ocultados por declaração genérica de compatibilidade.

## Estado da PR e próximo passo

A M0005 está encerrada na branch da missão e seus seis critérios estão PASS. PR #9 continua OPEN/DRAFT, sem merge, porque integração exige aprovação humana. M0006 — Shell, navegação e estrutura visual está READY no quadro, mas permanece NÃO INICIADA até a integração aprovada da PR #9 à main. Após o merge, conferir main, selecionar M0006 (ordem seguinte) e executar apenas essa missão. Não iniciar M0007 em paralelo.
