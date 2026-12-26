# CR-0001 — separar o primeiro slice MCP da entrega Browser

- **Solicitante:** proposta técnica para decisão do responsável do produto.
- **Data:** 2026-12-25.
- **Estado:** `DRAFT — AWAITING HUMAN DECISION`.
- **Decisor/aprovador:** responsável do produto (não aprovado).
- **Relacionada:** M0012, FR-014, PD-M0002-05, risco M0012-R6.

## Problema e evidência

FR-014 está classificado como Must e cobre browser/MCP explicitamente. PD-M0002-05 continua OPEN. A arquitetura `03_ARCHITECTURE/MCP_AND_BROWSER_INTEGRATION.md` determina perfis isolados, escopo de sessão, downloads/uploads, cookies, autenticação e permissões por domínio. O item 5 da M0012 também prevê definir perfil de browser.

A entrega atual valida o primeiro slice MCP (registry, Streamable HTTP discovery, catálogo/revisão, revogação e guard no Dispatcher). Desde o HEAD `e38b119`, também existe uma implementação parcial de Browser (port Application, UI explícita, adapter WebView2 e perfil ACL privado). Ela ainda não tem smoke real de janela WebView2 nem enforcement DNS/pinning para sub-recursos; portanto não satisfaz FR-014-BROWSER e M0012-R6 permanece OPEN. Marcar M0012 DONE sem completar ou reatribuir formalmente essa parcela deixaria um requisito Must sem caminho de entrega.

## Estado atual

- M0012: 7/7 AC PASS para o slice MCP documentado, mas a missão permanece IN_PROGRESS.
- Browser pessoal não é usado. Existe código parcial de perfil isolado/sessão WebView2 no HEAD M0012; não há comprovação runtime end-to-end, proteção DNS rebinding para sub-recursos, downloads/uploads controlados nem ciclo de vida integral validado. Ver `07_STATE/EVIDENCE/M0012/BROWSER-IMPLEMENTATION-REVIEW-2026-12-26.md`.
- PR #22 está Draft e empilhada sobre PRs anteriores da M0012.
- DEC-020 permanece aprovada para o primeiro slice MCP; esta CR não altera OAuth, credentials, STDIO, execução remota ou política de segurança.

## Proposta

1. Manter FR-014 como requisito **Must** da Capri 1.0.
2. Desdobrar a rastreabilidade em dois resultados: **FR-014-MCP** (slice MCP controlado) e **FR-014-BROWSER** (perfil isolado, escopo de sessão, políticas e ciclo de vida do browser). O identificador FR-014 original permanece como requisito agregado até os dois resultados serem entregues.
3. Tratar M0012 como missão do primeiro slice MCP e mover a entrega FR-014-BROWSER para uma missão futura, com ID/posição definidos em atualização aprovada do roadmap.
4. Somente após a aprovação desta CR, atualizar a missão, a matriz de rastreabilidade, PD-M0002-05 e o roadmap. Não marcar browser como entregue ou N/A.
5. Manter browser indisponível até a missão futura implementar e testar o isolamento. Sessões pessoais, cookies existentes e downloads automáticos continuam proibidos.

## Alternativas (incluindo não alterar)

- **A — implementar browser isolado agora em M0012:** mantém o escopo original intacto, porém exige escolher motor/browser suportado, arquitetura do perfil, isolamento, domínio/origem, sessão, download/upload e testes; aumenta a superfície de ataque e o tamanho da missão.
- **B — aprovar o desdobramento proposto:** permite fechar o slice MCP depois dos outros gates do DoD, mantendo a parte Browser como Must e com missão futura rastreável. **Recomendação técnica**, caso a prioridade seja encerrar o slice MCP sem remover requisito da 1.0.
- **C — não alterar:** M0012 permanece aberta até que browser isolado seja implementado dentro da própria missão.

## Impacto em requisitos, missões, arquitetura, dados e APIs

- Requisito: nenhum Must é removido; apenas a unidade de entrega e rastreabilidade é dividida.
- Missões: M0012 só pode ser encerrada no escopo MCP após a aprovação e atualização formal; a missão futura do browser deve ser criada no roadmap.
- Arquitetura/APIs/dados: nenhuma mudança imediata; a solução do browser será projetada na missão posterior.
- Compatibilidade: sem mudança de plataforma.
- Testes: browser profile, sessão, cookies, permissões por domínio, navegação/redirects, downloads/uploads e limpeza/revogação precisam de testes próprios na missão futura.

## Segurança, privacidade, licenças e compatibilidade

- Nenhum navegador pessoal, sessão pessoal, cookie, senha ou extensão será reaproveitado.
- O browser ficará indisponível até existir perfil dedicado e vazio com isolamento demonstrável.
- Não habilitar upload, download ou autenticação automática.
- Esta CR não aceita risco residual nem concede permissão sensível; limita-se à sequência de entregas.

## Migração/rollback

- Antes da aprovação: não alterar FR-014, baseline, roadmap ou estado da missão.
- Se aprovada: registrar a subdivisão de FR-014, criar missão futura e atualizar PD-M0002-05, matriz de rastreabilidade, board e handoff.
- Se rejeitada: manter M0012 IN_PROGRESS e implementar browser conforme o escopo original.
- Se a missão futura não for criada/rastreada: M0012 não pode ser fechada com base nesta proposta.

## Risco residual

O browser isolado não estará disponível até a conclusão da missão futura. FR-014 continua Must da 1.0 e permanece parcialmente aberto. Esta CR não cobre auditoria de supply chain nem aceitação dos resíduos DNS/runtime R2/R8; esses são gates separados do DoD de M0012.

## Decisão e data

**PENDENTE — nenhuma aprovação presumida.**

## Arquivos/IDs atualizados após aprovação

Apenas após decisão expressa: `02_PRODUCT/REQUIREMENTS.md`, `02_PRODUCT/ACCEPTANCE_TRACEABILITY.md`, `02_PRODUCT/OPEN_PRODUCT_DECISIONS.md`, `04_ROADMAP/ROADMAP.md`, `04_ROADMAP/PHASE_GATES.md`, `07_STATE/MISSION_BOARD.md`, M0012 e a nova missão futura. Até lá, nenhuma baseline é alterada.


## Retificação factual — 2026-12-26

A revisão estática de `07_STATE/EVIDENCE/M0012/BROWSER-IMPLEMENTATION-REVIEW-2026-12-26.md` encontrou código parcial de Browser no HEAD M0012. As referências anteriores desta CR a “nenhum perfil isolado” ou “browser não implementado” devem ser lidas como ausência de uma entrega completa/verificada, não como ausência total de código.

A CR continua `DRAFT — AWAITING HUMAN DECISION`. Esta atualização não escolhe entre as alternativas A/B/C, não aprova o desdobramento, não altera FR-014 e não autoriza encerramento. FR-014 segue Must. O código parcial de Browser permanece NOT_RUNTIME_VERIFIED; DNS rebinding de sub-recursos e smoke real da janela WebView2 são gates abertos.


## Estado de execução após CI #1668/#1670 — 2026-12-26

As validações recentes não alteram as opções A/B/C desta CR e não constituem decisão do responsável do produto. O Browser avançou em testes de policy de IP literal (PR #29 / CI #1670, Windows x64 e ARM64 PASS) e em testes unitários do helper de cleanup (PR #23 / CI #1668, Windows PASS). PR #26 tem novos testes unitários adicionais em HEAD `c6626b5d5a3589a2a49e63ee3f681e2ffdbc5bde`, ainda sem CI associada; cleanup físico do perfil real segue NOT_VERIFIED. DNS rebinding/socket pinning, redirects adversariais, workers, crash recovery e matriz de SO continuam pendentes.

**Decisão permanece pendente.** FR-014 continua Must. Esta anotação não escolhe nenhuma alternativa, não rebaixa requisito, não aceita risco e não autoriza encerrar M0012.