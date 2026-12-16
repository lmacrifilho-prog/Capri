# HANDOFF M0005 — revisão da captura visual / 2026-12-15

**Missão:** M0005 — Fundação GPUI  
**Estado:** IN_PROGRESS — 5/6 critérios PASS; AC-01 aguarda PNG válido da janela Capri.  
**Branch:** mission/M0005-gpui-app-foundation  
**HEAD de código/CI:** `f266e96b71525007386209dfd0b6c35ec16faf04`  
**PR:** https://github.com/macrifilho13-netizen/Capri/pull/9 (OPEN, DRAFT)  
**Main:** 002bf160344361b6191f7e3f6bceed31eaa69f8c.

## Resultado comprovado

Workspace de quatro crates, GPUI/gpui_platform 0.3.0, Cargo.lock v4 e manifest Desktop sem dependência Infrastructure não utilizada. Workflow read-only, Windows 11 visual PR-only, Markdown/docs-only ignorados.

Runs #37/#38 SUCCESS com fmt/tree/Clippy/test/build --locked. Run #45 Windows 11 Enterprise ARM64/x64 emulado passou build/test e HWND/WM_CLOSE/ExitCode 0, mas a captura era OOBE/privacidade e foi rejeitada.

## Histórico da captura

- Run #51: build/test passou; HWND Capri foi detectado, mas o runner não concedeu foreground. O script encerrou antes de PrintWindow.
- Commit `f266e96b71525007386209dfd0b6c35ec16faf04`: foreground passou a ser best-effort; em caso de bloqueio, o script avisa e continua a renderização PrintWindow do HWND que pertence ao PID e título da Capri. A captura segue validada por variedade de pixels e saída limpa.

## CI atual

- #52 push: https://github.com/macrifilho13-netizen/Capri/actions/runs/49596232191 — Windows x64 Server em execução; job visual pulado.
- #53 PR: https://github.com/macrifilho13-netizen/Capri/actions/runs/49596252038 — Windows x64 Server e Windows 11 ARM64 em execução; setup/toolchain/linker concluídos; build/test ativo; captura e artifact pendentes.

## Critérios

| AC | Estado |
|---|---|
| AC-M0005-01 | NOT_VERIFIED — screenshot #45 OOBE; #51 bloqueada em foreground; #53 testa PrintWindow sem exigir foreground |
| AC-M0005-02 | PASS — HWND/WM_CLOSE/ExitCode 0 |
| AC-M0005-03 | PASS — pins, Cargo.lock v4 e CI --locked |
| AC-M0005-04 | PASS — root view sem I/O |
| AC-M0005-05 | PASS — TestApp/testes/build anteriores aprovados |
| AC-M0005-06 | PASS — fronteiras de quatro crates |

## Próximas ações

1. Concluir #53 e analisar logs.
2. Baixar artifact e inspecionar PNG; aprovar AC-01 somente se mostrar a UI Capri.
3. Se PrintWindow falhar ou imagem ficar preta/OOBE, corrigir com base no erro concreto e reexecutar.
4. Atualizar evidências finais.
5. Manter PR #9 DRAFT; não mesclar nem iniciar M0006 sem revisão/aprovação humana.
