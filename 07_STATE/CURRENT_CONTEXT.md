# Contexto atual da Capri — M0006 em execução

**Atualizado:** 2026-12-15 (America/Sao_Paulo)  
**Produto:** Capri desktop 1.0 — Rust + GPUI; playbook 2.1.0.  
**Tipo de transferência:** MISSION_INCOMPLETE (M0006 em andamento).  
**M0005:** DONE — 6/6 PASS, integrada à main pela PR #9.  
**Missão atual:** M0006 — Shell, navegação e estrutura visual.  
**Branch atual:** `mission/M0006-shell-navigation-visual-shell`.  
**Commit-base da branch:** `8727a235b442af404482c375938dcc27c04ea7e0`.  
**Main observado:** `8727a235b442af404482c375938dcc27c04ea7e0`.  
**Working tree local original:** NOT_VERIFIED; a integração GitHub não fornece fotografia do workspace local.

## Autoridade e decisões relevantes

- Rust + GPUI aprovado; gpui/gpui_platform 0.3.0 pareados.
- Arquitetura modular monolith com quatro crates: Domain, Application, Infrastructure e Desktop.
- GPUI fica isolada em Desktop/Presentation. Views apresentam state e emitem intents; não executam I/O, SQL, rede, processos ou UI Automation.
- A UI não é autoridade de policy; serviços e adapters não são chamados diretamente por views.
- Branch por missão; PR e merge exigem aprovação humana específica.
- Windows 10 22H2 é alvo-base de compatibilidade ainda não verificado; Windows 11 secundário. Não generalizar resultados ARM64 emulados para hardware x64.
- Uma missão por vez. Não antecipar provider, conversa, ferramentas, Skills, agentes, Browser/MCP, Computer Use ou painel pertencentes a missões futuras.

## Estado M0005 e dependência

- PR #9: MERGED em 2026-12-15T18:33:29Z.
- Merge commit/main: `8727a235b442af404482c375938dcc27c04ea7e0`.
- CI da PR #9 no commit `d30070e`: Windows x64/MSVC PASS; Windows 11 Enterprise desktop/native GUI smoke PASS.
- CI pós-merge da main, run #59 (`49616334250`): SUCCESS no job Windows x64/MSVC; job desktop foi SKIPPED no evento push.
- M0005 evidências persistentes: `07_STATE/EVIDENCE/M0005/`; relatório/handoff: `05_MISSIONS/` e `07_STATE/HANDOFFS/HANDOFF_M0005_CLOSURE_2026-12-15.md`.

## Escopo exclusivo M0006

Documento canônico: `05_MISSIONS/M0006_SHELL_NAVEGACAO_E_ESTRUTURA_VISUAL.md`.

Objetivo: implementar estrutura de navegação e composição visual principal. Resultado esperado: shell navegável com views estruturadas e design tokens consistentes.

Critérios:
1. AC-M0006-01 — shell apresenta áreas previstas sem navegação quebrada.
2. AC-M0006-02 — views não duplicam regra de domínio nem policy.
3. AC-M0006-03 — estados vazio/loading/error distintos e úteis.
4. AC-M0006-04 — navegação e foco funcionam por teclado nos fluxos principais.
5. AC-M0006-05 — resize/escala/contraste têm evidência em alvo Windows testado.
6. AC-M0006-06 — design tokens e padrões documentados.

A implementação inicial da shell e documentação foi gravada nesta branch. Todos os seis critérios permanecem NOT_VERIFIED até validação reproduzível. Não declarar PASS somente porque o código existe.

## Próximo passo

Verificar CI acionada pelo commit inicial desta branch e inspecionar eventuais falhas de compilação. Corrigir APIs GPUI incompatíveis com a versão 0.3.0, depois obter captura visual inspecionada e teste nativo de teclado/resize em Windows identificado. Não iniciar M0007. Não fazer merge/publicação sem aprovação humana.


## Atualização autoritativa da sessão — HEAD 12b1ade

A branch contém a implementação inicial do shell com oito rotas, navegação por teclado, estados Empty/Loading/Error, tokens centralizados e testes GPUI de navegação e contraste WCAG AA. O smoke nativo agora verifica DPI, resize 980×680, Tab/Enter no HWND Capri, captura PrintWindow e WM_CLOSE. A execução Windows 11 ARM64/x64-emulado ainda não terminou; captura não foi produzida/inspecionada. Push #74 (49625149127) e PR #75 (49625164492) estavam IN_PROGRESS na última consulta. PR #10 permanece Draft e sem merge. Critérios AC-M0006-01..06 permanecem NOT_VERIFIED.
