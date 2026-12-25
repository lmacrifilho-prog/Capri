# M0012 — prontidão para encerramento — 2026-12-25

**Status:** `NOT_READY_FOR_DONE` — preparação concluída; a missão permanece `IN_PROGRESS`.  
**Branch:** `mission/M0012-discovery-integration`  
**HEAD de referência:** `2052588bf8ba2adf756f2826a75ce90036602809` (documentação); código validado em `1a0a82943f717a9d26d911eafe9f09683620265c`.  
**PR principal:** [#22](https://github.com/lmacrifilho-prog/Capri/pull/22), Draft, aberta, não mesclada.

## 1. O que já está concluído

- AC-M0012-01..07: **7/7 PASS; 0 FAIL; 0 NOT_VERIFIED** dentro dos limites descritos nas evidências.
- CI #1577 / run [51832659455](https://github.com/lmacrifilho-prog/Capri/actions/runs/51832659455): **2/2 SUCCESS**, Windows x64 e Windows 11 ARM64/target x64.
- Em cada ambiente: 361 testes de workspace aprovados (144 + 33 + 2 + 66 + 116), Rustfmt, Clippy `-D warnings` e Release build.
- Smoke real Ollama 1/1 no x64; smoke nativo da janela Windows 11 concluído; artefato #17867094258 inspecionado.
- Transporte MCP Streamable HTTP, inventário de tools/resources, revisão humana, estado Disabled/revogação e registro guardado no ToolDispatcher presentes.
- Execução remota MCP permanece negada; `tools/call` e `resources/read` não foram habilitados.
- AC-07 PASS tem escopo limitado: o teste envia uma resposta HTTP 401 com desafio Bearer `invalid_token`/expiração, confirma ausência de Authorization/Cookie e ausência de retry. Nenhum token real ou lifecycle OAuth foi implementado, conforme DEC-020.

## 2. Bloqueios reais do Definition of Done

| Gate | Estado | Evidência / ação exigida |
|---|---|---|
| DoD-01 — browser isolado | **OPEN** | FR-014 é Must e PD-M0002-05 permanece OPEN. A arquitetura exige perfil isolado, escopo de sessão, cookies, downloads/uploads e permissões por domínio. O item 5 da M0012 pede definir o perfil; não há implementação de perfil/browser na branch. Implementar ou aprovar CR-0001 antes de encerrar. |
| DoD-02 — supply chain | **OPEN** | R5 continua OPEN. Cargo.lock e versões exatas existem; a CI valida build locked e gera feature graph, mas não foi encontrada evidência de auditoria formal completa de todas as dependências transitivas, licenças/obrigações, advisories, fontes/actions e SBOM. Executar e registrar auditoria reproduzível. |
| DoD-03 — risco DNS/runtime | **RESIDUAL / ACCEPTANCE REQUIRED** | Resolver do SO é bloqueante e não cancelável à força. Deadline de 5 s e gate global de uma vaga limitam o impacto, mas não eliminam a possibilidade de worker continuar preso. Rever M0012-R2/R8; mitigar adicionalmente ou obter aceitação explícita do risco residual. |
| DoD-04 — cadeia de PRs | **OPEN** | PR #22 é empilhada sobre #21; #21 sobre #20; #20 sobre #19; #19 sobre #18; #18 sobre #17; #17 sobre #16. PRs #16–#22 permanecem Draft e abertas. GitHub reportou PR #16 como `mergeable=false` / `dirty`; PR #22 aparece `unstable` enquanto CI #1578 executa. Reconciliar bases e snapshots, preservar commits e não usar force-push. PR #15 está fechada sem merge. |
| DoD-05 — CI do HEAD documental | **IN_PROGRESS** | CI #1578 / run [51835691410](https://github.com/lmacrifilho-prog/Capri/actions/runs/51835691410) valida HEAD documental `2052588`. Aguardar 2/2 e inspecionar os resultados antes de considerar este snapshot validado. |
| DoD-06 — revisão final e integração | **PENDING** | Revisão humana da PR/CR e integração ordenada da cadeia. Merge, conversão de Draft para Ready, fechamento da missão ou alteração de `main` requerem autorização específica. |

## 3. Limites intencionais — não tratar como defeito nem habilitar para fechar

- DEC-020 exclui OAuth, bearer credentials, cookies de autenticação, STDIO/child process e browser pessoal neste primeiro slice.
- Nenhum servidor MCP está habilitado para execução de ferramentas remotas. O Dispatcher mantém `McpExecutionDisabled` ou `McpBindingInvalid` antes do executor.
- Nenhuma leitura de recursos remotos está implementada.
- B-008 permanece GATED; nenhum grant Sensitive/Destructive foi criado.
- Esses limites de segurança não são para ser removidos como atalho para aumentar o número de PASS.

## 4. Proposta de decisão de escopo

A CR-0001 anexa propõe manter FR-014 como Must da Capri 1.0, dividir a entrega MCP da entrega Browser e atribuir o perfil/browser isolado a uma missão futura ainda não numerada. Isso permitiria encerrar M0012 como o primeiro vertical slice MCP apenas após aprovação da CR e dos demais gates do DoD. A CR está em rascunho; não altera a baseline nem autoriza fechamento.

Alternativa sem alteração de escopo: manter M0012 aberta e implementar o perfil de browser isolado nesta mesma missão.

## 5. Checklist de saída

- [x] AC-M0012-01..07 PASS com evidência.
- [x] CI de código #1577 2/2 SUCCESS.
- [x] Artefato gráfico #17867094258 inspecionado.
- [x] Estado, risco, backlog e próximo prompt atualizados.
- [ ] CI #1578 2/2 SUCCESS no HEAD documental atual.
- [ ] Decisão humana sobre CR-0001 e destino do browser.
- [ ] Auditoria de dependências transitivas, licenças, advisories e SBOM concluída.
- [ ] R2/R8 mitigados ou aceitos formalmente.
- [ ] Bases/snapshots da cadeia PR #16–#22 reconciliados; PR #16 com estado dirty resolvida.
- [ ] Revisão humana final e autorização específica para integração.
- [ ] CI final 2/2 executada no último HEAD integrado.

## 6. Regra de status

**M0012 deve permanecer `IN_PROGRESS`.** Não marcar `DONE` somente porque os sete ACs estão PASS. O fechamento só é elegível depois que todos os gates aplicáveis acima forem resolvidos ou formalmente aceitos, a cadeia de PRs estiver reconciliada e o último HEAD tiver validação completa.

`main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`; nenhuma PR foi mesclada ou fechada por esta preparação.
