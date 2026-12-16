# M0006 — Shell, navegação e estrutura visual

**Fase:** P02 · **Ordem:** 05 · **Estado:** IN_PROGRESS  
**Dependência:** M0005 concluída e integrada em `main` no commit `8727a235b442af404482c375938dcc27c04ea7e0`.  
**Branch de consolidação:** `mission/M0006-shell-navigation-visual-structure` · **HEAD de código em validação:** `24ec39b5d77101a2f23bc4890a6b428714439247` · **PR definitiva proposta:** #11.  
**PR #10:** branch concorrente preservada como histórico; será encerrada sem merge somente depois da integração aprovada da PR #11.

## 1. Objetivo e resultado esperado

Implementar a composição visual principal e o shell navegável do Capri, com rotas previstas no escopo 1.0, estados de apresentação distintos, navegação por teclado, acessibilidade, design tokens e evidência verificável de comportamento em Windows.

A missão apresenta áreas futuras como destinos planejados. Não implementa os serviços ou capacidades pertencentes às missões correspondentes.

## 2. Entradas e governança

Seguir `AI_RULES.md`, `AGENTS.md`, os contratos em `01_GOVERNANCE/`, os requisitos em `02_PRODUCT/`, os princípios/ADRs em `03_ARCHITECTURE/`, roadmap/gates em `04_ROADMAP/` e o estado persistente em `07_STATE/`.

Push, merge, release e ações externas seguem `01_GOVERNANCE/HUMAN_APPROVALS.md`. A autorização humana para consolidar #10/#11, mesclar a PR definitiva quando 6/6 ACs forem PASS e encerrar a PR substituída sem merge foi concedida em 2026-12-16. Essa autorização não dispensa nenhum gate técnico ou evidência.

## 3. Tarefas

1. Definir rotas e hierarquia de navegação alinhadas ao escopo Capri 1.0.
2. Compor sidebar, navegação rolável, barra contextual e conteúdo principal.
3. Definir tokens de cor, tipografia, espaçamento, densidade e estados.
4. Apresentar Empty, Loading, Error, foco e rota atual com semântica acessível.
5. Implementar Tab/Shift+Tab, Enter/Espaço e ativação por clique.
6. Validar dimensões, resize, DPI/escala e contraste no alvo Windows identificado.
7. Manter regra de domínio, policy e I/O fora da view e dos crates de apresentação.

## 4. Catálogo de navegação

| Grupo | Destino | Missão responsável | Disponibilidade em M0006 |
|---|---|---|---|
| Workspace | Visão geral | M0006 | Inicial |
| Workspace | Conversas | M0008 | Planejada; sem serviço |
| Integrações | Provedores | M0007 | Planejada; sem serviço |
| Capacidades | Ferramentas | M0009 | Planejada; sem serviço |
| Capacidades | Skills | M0010 | Planejada; sem serviço |
| Capacidades | Agentes | M0011 | Planejada; sem serviço |
| Capacidades | Computer Use | M0013/M0014 | Planejada; sem serviço |
| Sistema | Painel operacional | M0015 | Planejada; sem serviço |

## 5. Limites e não objetivos

- Não implementar providers, conversas funcionais, tools, Skills, agentes, Browser/MCP, Computer Use ou painel operacional nesta missão.
- Não duplicar regra de domínio, autorização ou policy na view.
- Não executar I/O no render path.
- Não converter placeholders em alegações de funcionalidade pronta.
- Não alterar baseline ou arquitetura sem decisão registrada.
- Não inferir compatibilidade com plataformas que não foram exercitadas.
- Não declarar working tree local inspecionada; ela não foi observada nesta sessão.

## 6. Critérios de aceitação

| AC | Critério | Evidência exigida | Estado nesta atualização |
|---|---|---|---|
| AC-M0006-01 | Shell apresenta as áreas previstas sem navegação quebrada | Testes de rotas, build e inspeção da navegação no smoke gráfico | NOT_VERIFIED |
| AC-M0006-02 | Views não duplicam regra de domínio nem policy | Cargo dependency graph, script arquitetural e revisão do diff | NOT_VERIFIED |
| AC-M0006-03 | Estados vazio/loading/error são distintos e úteis | Testes de descritores e renderização dos três estados | NOT_VERIFIED |
| AC-M0006-04 | Navegação e foco funcionam por teclado | Testes GPUI de foco/ativação e smoke nativo Tab/Enter | NOT_VERIFIED |
| AC-M0006-05 | Resize/escala/contraste têm evidência em alvo Windows identificado | Bounds/DPI, capturas de múltiplas geometrias e inspeção visual | NOT_VERIFIED |
| AC-M0006-06 | Design tokens e padrões estão documentados | Consistência entre código, documentação e teste WCAG | NOT_VERIFIED |

**Progresso atual: 0/6 PASS; 6 NOT_VERIFIED.** Nenhum critério será elevado sem resultado do mesmo HEAD validado.

## 7. Validação

Executar Rust 1.100.1 com GPUI 0.3.0 e Cargo.lock fixados. O workflow Windows valida rustfmt, Clippy, testes e build do workspace, fronteiras de dependência, build Release e lifecycle da janela. O job pull_request em Windows 11 Enterprise ARM64 compila o target x64, executa os testes e captura a janela nativa.

O smoke configurado registra screenshot inicial, dois tamanhos redimensionados, foco após sete Tabs e rota selecionada após Enter, além de bounds, DPI e métricas da sessão. Capturas devem ser examinadas; a verificação automática de diversidade de pixels não substitui inspeção visual.

## 8. Limitações de plataforma

O runner gráfico configurado é Windows 11 Enterprise ARM64 com binário x64. Isso não comprova Windows 11 em hardware x64 nativo. Windows 10 22H2 não foi exercitado. O envio de mensagens Win32 ao HWND verificado não equivale a uma validação manual com teclado físico nem a uma auditoria completa com leitor de tela.

## 9. Relatório de consolidação — 2026-12-16

- Reconciliadas duas PRs Draft e divergentes (#10 e #11), ambas baseadas no commit M0005 integrado `8727a23`.
- Escolhida a branch #11 como branch definitiva de consolidação por já conter evidência por AC, validação arquitetural, workflow Windows e testes de reflow; incorporada a implementação visual mais completa da #10.
- Implementado o catálogo de oito áreas, agrupadas em Workspace, Integrações, Capacidades e Sistema.
- Incorporados os testes de estados, landmarks AccessKit, dimensões mínimas e reflow em escala simulada de 1,5×.
- Smoke nativo expandido para capturar foco antes da ativação e rota selecionada após Enter, além das capturas de resize.
- Corrigidos problemas identificados em runs intermediários: formatação Rust e atributo de teste duplicado.
- HEAD candidato observado: `24ec39b5d77101a2f23bc4890a6b428714439247`.
- Runs de validação observados: #139 push (`49802662894`) e #140 pull_request (`49802677238`), ambos em execução na última consulta. Resultado final ainda não confirmado.
- As evidências gráficas desse HEAD ainda precisam ser produzidas e inspecionadas.
- PR #11 permanece Draft; PR #10 permanece aberta como branch concorrente. Nenhuma foi mesclada ou encerrada nesta etapa.

## 10. Regra de encerramento

A missão só pode ser concluída quando 6/6 ACs estiverem PASS com evidência versionada e reproduzível, CI verde no HEAD final, capturas examinadas, diferenças revisadas, riscos residuais delimitados e estado persistente atualizado. Depois disso, tornar PR #11 pronta para revisão, mesclar em `main`, verificar CI pós-merge e encerrar PR #10 sem merge. Se qualquer gate não for atendido, manter IN_PROGRESS/BLOCKED e não mesclar.
