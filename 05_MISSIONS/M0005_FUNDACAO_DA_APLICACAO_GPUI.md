# M0005 — Fundação da aplicação GPUI

**Fase:** P01 | **Ordem:** 04  
**Estado:** DONE — 6/6 critérios de aceitação PASS.  
**Branch:** `mission/M0005-gpui-app-foundation`  
**Commit de código validado:** `5bf991109b0abbda68b44321b3e34ec3edae282b`  
**PR:** https://github.com/macrifilho13-netizen/Capri/pull/9 (OPEN, DRAFT; sem merge)  
**Main ainda integrado em:** `002bf160344361b6191f7e3f6bceed31eaa69f8c` (M0004). A integração de M0005 aguarda aprovação humana.

## Resultado técnico

Workspace Cargo de quatro crates: Domain, Application, Infrastructure e Desktop. GPUI/gpui_platform estão pinados em 0.3.0, Cargo.lock v4 versionado. Domain e Application são puros; Infrastructure é fronteira independente; Desktop contém entrypoint, root view, TestApp e janela nativa Capri. Smoke crate M0004 segue excluído do workspace. A dependência Infrastructure não usada foi removida do manifest Desktop.

A validação do commit de código `5bf9911` passou no Windows Server 2022 x64 e no Windows 11 Enterprise ARM64, compilando e executando o binário x64 sob emulação no runner ARM64. O script de lifecycle permite foreground best-effort e captura diretamente o HWND verificado por PID e título via PrintWindow. A amostragem foi densificada para não classificar a interface minimalista como imagem uniforme.

## Critérios de aceitação

- [x] **AC-M0005-01 — PASS:** Janela GPUI Capri observada visualmente em desktop Windows 11 Enterprise ARM64. PNG versionado em `07_STATE/EVIDENCE/M0005/capri-run56-windows11-arm64.png`; 1040×788 px; PNG indexado de 16 cores (re-encoding visual sem alteração da janela); SHA-256 `c12d051ec0b9b8b1e97c5cf19850e3ebb664fdcb640442527a1751faeaa5c859`. O PNG original gerado pela CI permanece no artefato Actions #56 (ID `16912090396`). Inspeção confirmou barra de título “Capri” e conteúdo central “Capri”. Run #56 encontrou HWND do PID 2908, capturou com PrintWindow (14 cores amostradas na grade 130×99) e encerrou com ExitCode 0.
- [x] **AC-M0005-02 — PASS:** Ciclo de vida iniciou, HWND visível foi encontrado, WM_CLOSE foi enviado e o processo terminou com ExitCode 0. Evidência final do desktop no job #56; smoke Windows Server também passou.
- [x] **AC-M0005-03 — PASS:** GPUI/gpui_platform 0.3.0, Rust 1.100.1, target x86_64-pc-windows-msvc e Cargo.lock v4; comandos CI executados com `--locked`.
- [x] **AC-M0005-04 — PASS:** CapriRootView apenas compõe elementos e projeta a identidade do runtime; nenhuma operação longa de rede, disco, SQL ou subprocesso na UI.
- [x] **AC-M0005-05 — PASS:** `cargo fmt --all -- --check`, Clippy `--workspace --all-targets --locked`, `cargo test --workspace --all-targets --locked` e build Release foram aprovados no Windows 11 ARM64/x64 e na validação Windows x64 MSVC. TestApp e testes de workspace concluídos sem falhas.
- [x] **AC-M0005-06 — PASS:** Fronteiras de quatro crates mantidas conforme ADR-CAPRI-010/014; GPUI restrita à crate Desktop; Infrastructure permanece independente.

## Evidência CI e histórico

- #37 push: https://github.com/macrifilho13-netizen/Capri/actions/runs/49465201199 — SUCCESS (baseline).
- #38 PR: https://github.com/macrifilho13-netizen/Capri/actions/runs/49465206358 — SUCCESS (baseline).
- #45 PR: https://github.com/macrifilho13-netizen/Capri/actions/runs/49586213252 — build/lifecycle passaram; captura OOBE do Windows rejeitada, corretamente, como evidência visual.
- #51 PR: https://github.com/macrifilho13-netizen/Capri/actions/runs/49592052493 — build/test passaram; captura interrompida porque o runner não concedeu foreground.
- #54 PR: https://github.com/macrifilho13-netizen/Capri/actions/runs/49598146103 — falhou na validação de diversidade da amostragem antiga (três cores em grade espaçada); a imagem posteriormente inspecionada mostrava a janela Capri, mas o script encerrou antes de WM_CLOSE. Falso negativo do validador corrigido.
- #55 push: https://github.com/macrifilho13-netizen/Capri/actions/runs/49602315445 — SUCCESS no job Windows x64 MSVC; o job visual é PR-only e foi pulado no evento push.
- **#56 PR:** https://github.com/macrifilho13-netizen/Capri/actions/runs/49602334877 — **SUCCESS integral**, commit de código `5bf991109b0abbda68b44321b3e34ec3edae282b`. Job Windows x64 MSVC / Rust 1.100.1 e job Windows 11 Enterprise desktop / native GUI smoke concluídos com sucesso. O log confirma build Release, HWND visível, captura PNG, envio do artefato e `WM_CLOSE` com `ExitCode=0`.
- Artefato CI: `capri-windows11-desktop-49602334877`, ID `16912090396`, digest ZIP SHA-256 `928a13e6fa381c133d73b5ed0dec1cd05870a8973ebb3f1362b724b7f62669bb`; retenção do Actions até 2026-12-22. A imagem também foi adicionada ao repositório para retenção permanente.

## Limites e riscos residuais

A evidência de desktop é Windows 11 Enterprise ARM64 com binário x64 sob emulação; não demonstra hardware x64 nativo nem Windows 10 22H2. Não declarar compatibilidade dessas matrizes sem validação adicional. GPUI 0.3.0 permanece pré-1.0. Working tree local original não foi inspecionada e continua NOT_VERIFIED; isso não altera o resultado remoto desta missão.

O risco de captura ausente e o de evidência incompleta foram encerrados por #56 e pelo PNG versionado. O limite de matriz Windows 10/hardware x64 permanece registrado como risco residual, fora da alegação coberta pelo AC-M0005-01.

## Relatório de encerramento

- Data: 2026-12-15 (America/Sao_Paulo).
- Repo/branch: `macrifilho13-netizen/Capri`, `mission/M0005-gpui-app-foundation`.
- Commit de código validado: `5bf991109b0abbda68b44321b3e34ec3edae282b`.
- Resultado: workspace de quatro crates e aplicação GPUI mínima validados; 6/6 ACs PASS.
- Mudança corretiva: amostragem de pixels da captura ajustada de grade 24×18 para aproximadamente 130×99, mantendo a verificação contra imagem uniforme.
- Evidências finais: runs #55/#56, logs dos dois jobs da #56 e PNG versionado.
- Critérios: 6 PASS, 0 FAIL, 0 NOT_VERIFIED.
- Risco residual: Windows 10 22H2 e hardware x64 nativo ainda sem teste neste gate; working tree local não verificada; GPUI pré-1.0.
- PR #9 permanece OPEN/DRAFT e sem merge por controle de aprovação humana. M0005 está concluída tecnicamente/documentalmente nesta branch; a integração à main continua pendente.
- Estado final: `DONE`.

## Próximo passo

M0006 — Shell, navegação e estrutura visual fica `READY`, mas **não foi iniciada nesta missão**. Criar sua branch de trabalho somente após revisão/aprovação humana e integração da PR #9 à main. M0007 também satisfaz suas dependências documentais, mas M0006 é a próxima missão selecionada pela ordem do roadmap. Não iniciar duas missões em paralelo.
