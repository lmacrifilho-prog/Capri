# M0006 — Shell, navegação e estrutura visual

**Fase:** P02 · **Ordem:** 05 · **Estado:** DONE — 6/6 AC PASS, CI de PR e CI pós-merge concluídas.  
**Base anterior ao merge:** `6c7268768ee5b4b2193a3fea494c23992761de52`  
**Branch integrada:** `mission/M0006-shell-navigation-visual-structure` · **PR #1:** merged.  
**Commit de merge na main:** `215d5e761eddf0e38ccab12f35755905bec025b1`.  
**PR substituída #3:** fechada sem merge.

## Objetivo
Entregar o shell desktop Capri 1.0 com oito áreas em quatro grupos, estados distintos, navegação por teclado, acessibilidade, design tokens e evidência reproduzível em Windows. Destinos futuros são placeholders, sem serviços simulados.

## Catálogo
| Grupo | Destino | Missão | Disponibilidade |
|---|---|---|---|
| Workspace | Visão geral | M0006 | Inicial |
| Workspace | Conversas | M0008 | Planejada |
| Integrações | Provedores | M0007 | Planejada |
| Capacidades | Ferramentas | M0009 | Planejada |
| Capacidades | Skills | M0010 | Planejada |
| Capacidades | Agentes | M0011 | Planejada |
| Capacidades | Computer Use | M0013/M0014 | Planejada |
| Sistema | Painel operacional | M0015 | Planejada |

## Critérios de aceitação
| AC | Critério | Estado |
|---|---|---|
| AC-M0006-01 | Shell apresenta as áreas previstas sem navegação quebrada | **PASS** |
| AC-M0006-02 | Views não duplicam regra de domínio nem policy | **PASS** |
| AC-M0006-03 | Estados Empty/Loading/Error são distintos e úteis | **PASS** |
| AC-M0006-04 | Navegação e foco funcionam por teclado | **PASS**, com limite Win32 documentado |
| AC-M0006-05 | Resize/escala/contraste têm evidência no alvo identificado | **PASS**, limitado a 96 DPI físico + escala 1,5× simulada |
| AC-M0006-06 | Design tokens e padrões estão documentados | **PASS** |

**Evidência gráfica:** run #154 SUCCESS, commit de código `a9ffd4f7d52ed1f1711e0bf23390d6910f1e1502`, artefato `capri-windows11-desktop-49822717531`. Capturas inicial, resize menor/maior, foco e seleção, mais métricas, foram baixadas e inspecionadas. As evidências AC-01/04/05 estão versionadas em `07_STATE/EVIDENCE/M0006/`.

**CI de PR:** run #11 SUCCESS no HEAD `3bbd163b1617d45f4944775294a5bb89c8bb09db`; jobs Windows x64 MSVC e Windows 11 desktop smoke concluídos com sucesso. Artefato `capri-windows11-desktop-49873647312`, ID `17036736064`, ZIP SHA-256 `40dcf2c75149dcaf4e6a2c183c6121b482525a39416aca854d6d79cdece8c428`; cinco PNGs e métricas inspecionados.  
**CI pós-merge:** run #12 SUCCESS no commit `215d5e761eddf0e38ccab12f35755905bec025b1`; job Windows x64 SUCCESS e GUI smoke SKIPPED conforme condição do workflow para eventos push.

## Limites
Runner Windows 11 Enterprise ARM64 com binário x64 emulado; não comprova Windows x64 nativo nem Windows 10 22H2. DPI físico medido: 96; escala 1,5× apenas simulada em testes. O smoke envia mensagens Win32 ao HWND; `ForegroundActivationGranted=False`; não equivale a teclado físico ou auditoria completa com leitor de tela.

## Gate terminal
Os seis ACs têm evidência PASS. PR #1 foi mesclada após CI verde e revisão no HEAD esperado. A CI pós-merge na main também concluiu SUCCESS. PR substituída #3 foi fechada sem merge. As limitações documentadas permanecem riscos residuais; não ampliam o escopo da evidência disponível.
