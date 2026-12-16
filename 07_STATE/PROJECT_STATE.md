# Estado persistente do projeto Capri

**Atualizado:** 2026-12-15 (America/Sao_Paulo)  
**Fase:** P02 — Núcleo.  
**Missão concluída mais recente:** M0005 — DONE (6/6 PASS), integrada à main pela PR #9.  
**Missão ativa:** M0006 — IN_PROGRESS; Shell, navegação e estrutura visual.  
**Main:** `8727a235b442af404482c375938dcc27c04ea7e0` (merge commit da PR #9).  
**Branch ativa:** `mission/M0006-shell-navigation-visual-shell`  
**PR M0005:** #9 MERGED em 2026-12-15T18:33:29Z.  
**CI pós-merge da main:** run #59 (`49616334250`) SUCCESS no job Windows x64/MSVC; Windows 11 desktop foi SKIPPED no evento push.

## Estado das missões

- M0001 DONE — 6/6.
- M0002 DONE — 7/7.
- M0003 DONE — 7/7 documental.
- M0004 DONE — PR #8 integrada.
- **M0005 DONE — 6/6 PASS; PR #9 integrada à main.**
- **M0006 IN_PROGRESS — branch criada a partir da main integrada; estado inicial 0/6 AC aprovados, 6 NOT_VERIFIED.**
- M0007 READY — dependências M0005 e M0003 satisfeitas; não iniciar em paralelo.
- M0008–M0019 permanecem conforme a DAG.

## Estado técnico confirmado

| Área | Estado |
|---|---|
| Workspace | Quatro crates: Domain, Application, Infrastructure e Desktop |
| Domain/Application | Identidade e runtime bootstrap puros |
| Infrastructure | Fronteira independente, sem I/O antecipado |
| Desktop | Entry point, root view e janela GPUI; M0006 amplia shell e navegação |
| GPUI | gpui/gpui_platform 0.3.0 pareados; Cargo.lock v4 |
| M0005 CI | PR #9: Windows x64/MSVC PASS; Windows 11 Enterprise desktop smoke PASS |
| CI pós-merge | Run #59: Windows x64/MSVC SUCCESS; job desktop SKIPPED no push |
| M0005 evidência | Captura real da janela versionada em `07_STATE/EVIDENCE/M0005/` |
| M0006 | Shell inicial escrito na branch; build/testes e critérios aguardam validação |
| Funcionalidades futuras | Provider real, conversa/histórico, tools, Skills, agentes, Browser/MCP, Computer Use e storage permanecem fora desta missão |

## Integração e controle

PR #9 foi mesclada com merge commit `8727a235b442af404482c375938dcc27c04ea7e0`; main foi confirmada nesse SHA. A branch M0006 foi criada a partir desse commit. Não iniciar M0007 em paralelo. Não fazer merge da M0006, publicar release ou executar ação privilegiada sem aprovação humana específica.

## Limites e riscos

- Windows 11 Enterprise ARM64 com binário x64 emulado não comprova suporte em hardware x64 nativo.
- Windows 10 22H2 ainda não foi testado neste ciclo.
- GPUI 0.3.0 permanece pré-1.0.
- Working tree local original continua NOT_VERIFIED; nenhuma afirmação de limpeza local.


## Atualização M0006 — HEAD 12b1ade

M0006 permanece IN_PROGRESS com 0/6 AC PASS e 6 NOT_VERIFIED. O branch contém shell de oito rotas, navegação por teclado, estados de apresentação, design tokens e testes de navegação/contraste. O smoke nativo foi ampliado para DPI, resize, Tab/Enter, PrintWindow e WM_CLOSE, mas ainda não foi concluído nem inspecionado. PR #10 permanece OPEN/DRAFT. Push #74 (49625149127) e PR #75 (49625164492) estavam IN_PROGRESS na última consulta; o runner GUI ainda não havia chegado à captura. Working tree local permanece NOT_VERIFIED.
