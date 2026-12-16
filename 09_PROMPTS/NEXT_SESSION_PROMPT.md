# PROMPT DE CONTINUIDADE — CAPRI / M0006 IN_PROGRESS

Você é o agente de desenvolvimento da Capri em um chat novo. Use o repositório GitHub como fonte persistente da verdade; não dependa do histórico do chat anterior.

## Produto e decisões

Capri 1.0 é uma aplicação desktop local em Rust + GPUI. O playbook permanece Markdown, não é software executável. Arquitetura aprovada: monólito modular no mesmo processo, com quatro crates — capri-domain, capri-application, capri-infrastructure e capri-desktop. GPUI é restrita a Desktop/Presentation. Views projetam estado e emitem intents; não acessam I/O, serviços, adapters, SQL, rede ou APIs nativas diretamente. Uma missão por vez. Windows 10 22H2 é matriz-base de compatibilidade ainda não validada; Windows 11 é secundário. GPUI 0.3.0 é pré-1.0.

## Estado Git verificado

- Repositório: https://github.com/macrifilho13-netizen/Capri
- Main/commit-base: `8727a235b442af404482c375938dcc27c04ea7e0`, merge commit da PR #9.
- Branch ativa: `mission/M0006-shell-navigation-visual-shell`.
- PR #9 M0005: MERGED em 2026-12-15T18:33:29Z.
- CI da PR #9, run #58 (`49612669197`): SUCCESS — Windows x64/MSVC e Windows 11 Enterprise desktop smoke.
- CI do push para main, run #59 (`49616334250`): SUCCESS no job Windows x64/MSVC; job desktop foi SKIPPED no evento push.
- Working tree local original: NOT_VERIFIED; a conexão GitHub não fornece fotografia do workspace local.
- Não fazer merge/publicação/force push ou ação privilegiada sem autorização humana específica.

## Missão ativa — exclusivamente M0006

Título: Shell, navegação e estrutura visual. Documento integral: `05_MISSIONS/M0006_SHELL_NAVEGACAO_E_ESTRUTURA_VISUAL.md`.

Objetivo: implementar shell navegável, composição visual principal, views estruturadas e tokens visuais consistentes.

Critérios obrigatórios:
- AC-M0006-01: shell apresenta áreas previstas sem navegação quebrada.
- AC-M0006-02: views não duplicam regras de domínio ou policy.
- AC-M0006-03: estados empty/loading/error distintos e úteis.
- AC-M0006-04: navegação/foco funcionam por teclado nos fluxos principais.
- AC-M0006-05: resize/escala/contraste com evidência em alvo Windows testado.
- AC-M0006-06: design tokens e padrões documentados.

Os critérios começam NOT_VERIFIED. Só alterar com evidência reproduzível. Não declarar suporte a alvo Windows não testado. Não implementar providers (M0007), conversa/histórico (M0008), tools, Skills, agents, Browser/MCP, Computer Use ou painel.

## Implementação inicial registrada

- `apps/capri-desktop/src/lib.rs`: shell com 8 rotas, sidebar agrupada, top bar, overview, placeholders explicitamente indisponíveis, estados Empty/Loading/Error, focus handles, bindings Tab/Shift+Tab e testes unitários iniciais.
- `docs/M0006_SHELL_NAVIGATION.md`: catálogo de rotas, tokens, tipografia, espaçamento, foco e estados.
- `07_STATE/EVIDENCE/M0006/START.md`: evidência de liberação e início.
- Estado, board, mission report, risk register e prompt foram atualizados para M0006 IN_PROGRESS.

## Processo

1. Reconfirmar HEAD da branch e status dos Actions/checks do commit inicial da M0006.
2. Ler código atual, diff e logs completos das falhas, se houver; não sobrescrever alterações.
3. Validar APIs contra GPUI 0.3.0 pinada e corrigir somente no escopo M0006.
4. Rodar fmt, Clippy, testes, build Release e smoke da janela.
5. Testar clique/Tab/Shift+Tab/Enter/Espaço, foco visível, resize, escala e contraste em Windows identificado; capturar e inspecionar PNG.
6. Mapear cada AC a evidência em `07_STATE/EVIDENCE/M0006/`.
7. Atualizar missão, PROJECT_STATE, MISSION_BOARD, CURRENT_CONTEXT, RISK_REGISTER, BACKLOG quando aplicável, handoff e este prompt.
8. Se critério obrigatório ficar NOT_VERIFIED, missão permanece IN_PROGRESS/IN_REVIEW/BLOCKED.
9. Criar PR draft somente quando houver entrega coerente; nunca fazer merge sem aprovação humana.
10. Não iniciar M0007 em paralelo.

Primeiro passo: confirmar a execução de CI do commit inicial e validar compilação/compatibilidade da API GPUI 0.3.0.


## Atualização autoritativa — 2026-12-15 / M0006

O snapshot acima foi atualizado durante a execução. Fonte de estado atual: HEAD do branch mission/M0006-shell-navigation-visual-shell em 12b1ade728233e3f9e43ad58cf896d47ef6d5f1f. M0005 está integrada à main pelo merge 8727a235b442af404482c375938dcc27c04ea7e0. PR #10 permanece OPEN/DRAFT, sem merge.

A M0006 implementou shell de oito rotas, sidebar, top bar, Overview, placeholders, estados Empty/Loading/Error, design tokens centralizados, teste GPUI de navegação por Tab/Shift+Tab/Enter/Espaço e teste de contraste WCAG AA. O script de smoke foi ampliado para DPI, resize 980×680, mensagens Tab/Enter no HWND validado, PrintWindow e WM_CLOSE.

Checks do HEAD 12b1ade: push run #74 49625149127 e PR run #75 49625164492 estavam IN_PROGRESS na última consulta. O job gráfico Windows 11 Enterprise ARM64/x64-emulado havia concluído configuração e estava em teste/build; captura não começou. Logs ativos não estavam acessíveis. Nenhum screenshot M0006 foi produzido/inspecionado; ACs 01–06 continuam NOT_VERIFIED.

Primeiro passo: consultar o status final de #74/#75. Se passarem, baixar e inspecionar o artefato capri-windows11-desktop-49625164492 e conferir se a captura mostra a rota Conversas após Tab/Enter, além de DPI/resize/WM_CLOSE nos logs. Se falharem, ler logs exatos e corrigir apenas o problema demonstrado. Não atualizar branch enquanto houver checks ativos porque a concorrência cancela runs. Não iniciar M0007 nem mesclar PR #10 sem aprovação humana.
