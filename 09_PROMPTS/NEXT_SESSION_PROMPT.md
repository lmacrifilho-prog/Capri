# PROMPT DE CONTINUIDADE — CAPRI / M0005 DONE / M0006 READY

Use o repositório GitHub como fonte persistente da verdade.

**Repo:** https://github.com/macrifilho13-netizen/Capri  
**Main atual:** `002bf160344361b6191f7e3f6bceed31eaa69f8c` (M0004; integração de M0005 ainda pendente)  
**Branch M0005:** `mission/M0005-gpui-app-foundation`  
**Commit de código validado:** `5bf991109b0abbda68b44321b3e34ec3edae282b`  
**PR:** https://github.com/macrifilho13-netizen/Capri/pull/9 (OPEN, DRAFT; não mesclada)  
**M0005:** DONE — 6/6 PASS.  
**Próxima missão:** M0006 — Shell, navegação e estrutura visual; READY, mas ainda NÃO INICIADA.

## Autoridade e pré-condições

O usuário autorizou o fechamento formal de M0005. O fechamento técnico/documental foi concluído na branch da missão. Não converter PR #9 de Draft nem fazer merge: aprovação humana explícita continua obrigatória conforme HUMAN_APPROVALS.md. Não iniciar implementação M0006 antes de confirmar que a PR #9 foi aprovada e integrada à main. Não iniciar M0007 em paralelo. Working tree local original permanece NOT_VERIFIED; obter fotografia local antes de qualquer operação que a modifique.

## Estado comprovado de M0005

Workspace de quatro crates, GPUI/gpui_platform 0.3.0, Cargo.lock v4, runtime inicial, root view, entrypoint, TestApp e smoke HWND/lifecycle. Infrastructure é fronteira independente.

- Run #55 push SUCCESS no job Windows x64 MSVC: https://github.com/macrifilho13-netizen/Capri/actions/runs/49602315445.
- Run #56 PR SUCCESS integral no commit de código `5bf991109b0abbda68b44321b3e34ec3edae282b`: https://github.com/macrifilho13-netizen/Capri/actions/runs/49602334877.
- Windows 11 Enterprise ARM64: fmt, Clippy, testes, build Release x64, captura PrintWindow e fechamento WM_CLOSE / ExitCode 0 aprovados.
- PNG inspecionado e versionado: `07_STATE/EVIDENCE/M0005/capri-run56-windows11-arm64.png`.
- AC-M0005-01..06: PASS.
- Limites: Windows 11 ARM64 com binário x64 emulado; não declara Win10 22H2 ou hardware x64 nativo. Working tree local não inspecionada.

## Próxima etapa — somente após PR #9 integrada

1. Verificar status da PR #9 e obter aprovação humana antes do merge; não assumir aprovação pela autorização anterior de desenvolvimento/fechamento.
2. Após merge aprovado, confirmar que main contém o commit de M0005 e reler README.md, AGENTS.md, AI_RULES.md, QUICK_REFERENCE.md, governança, produto, arquitetura, roadmap, PROJECT_STATE, MISSION_BOARD e M0006.
3. Confirmar branch/commit/working tree; criar branch exclusiva de M0006 a partir de main integrada.
4. Executar exclusivamente **M0006 — Shell, navegação e estrutura visual** conforme `05_MISSIONS/M0006_SHELL_NAVEGACAO_E_ESTRUTURA_VISUAL.md`.
5. Objetivo: implementar shell navegável, navegação lateral, área de conteúdo, regiões contextuais, design tokens, estados vazio/loading/error, foco/teclado/acessibilidade e validações de resize/DPI/contraste em alvos Windows.
6. Não adicionar providers, conversa, tools, Skills, agentes, Browser/MCP, Computer Use, painel ou escopo de outras missões.
7. Seguir DoD: mudanças incrementais, testes positivos/negativos/limites, logs sem segredos, evidências por AC, atualização de estado/board/riscos/backlog, relatório e próximo prompt. Não fazer merge/publicação sem aprovação humana.

M0006 é a menor ordem entre as missões READY e é a próxima selecionada. READY não autoriza início automático antes da integração aprovada da dependência M0005.
