# M0006 — Shell, navegação e estrutura visual

**Fase:** P02 · **Ordem:** 05 · **Estado:** IN_REVIEW — seis critérios aprovados; integração aguardando gate final.  
**Main base:** `8727a235b442af404482c375938dcc27c04ea7e0`  
**Branch:** `mission/M0006-shell-navigation-visual-structure` · **PR definitiva:** #11 OPEN/Draft.  
**PR concorrente:** #10 OPEN/Draft, substituída; não mesclar.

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

**CI:** run #157 SUCCESS no HEAD `d1023654b46523f9b865a6da11a110ec9a4814b5`. Este commit sincroniza exclusivamente registros/documentação que estavam inconsistentes; o CI subsequente do novo HEAD documental é o gate final antes do merge. O HEAD ativo deve ser consultado diretamente na PR #11.

## Limites
Runner Windows 11 Enterprise ARM64 com binário x64 emulado; não comprova Windows x64 nativo nem Windows 10 22H2. DPI físico medido: 96; escala 1,5× apenas simulada em testes. O smoke envia mensagens Win32 ao HWND; `ForegroundActivationGranted=False`; não equivale a teclado físico ou auditoria completa com leitor de tela.

## Gate terminal
Os seis ACs têm evidência PASS. Mesclar somente após CI verde no HEAD atual da PR, revisão final do diff e confirmação de que a PR segue baseada na main SHA `8727a235b442af404482c375938dcc27c04ea7e0`. A autorização prévia do usuário permite tornar #11 Ready e mesclar quando todos esses gates estiverem atendidos. Confirmar CI pós-merge e só então fechar #10 sem merge.
