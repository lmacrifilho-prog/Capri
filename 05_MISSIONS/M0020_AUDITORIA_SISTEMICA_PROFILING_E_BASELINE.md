# M0020 — Auditoria sistêmica, profiling e baseline de desempenho

**Programa:** CAPRI-POST1-EXP-0.1  
**Ordem:** 1  
**Estado inicial:** BLOCKED  
**Dependências:** M0019  
**Progresso inicial:** 0%

## 1. Objetivo

Estabelecer uma fotografia técnica verificável da Capri pós-1.0 e uma baseline reproduzível antes de qualquer otimização.

## 2. Resultado esperado

Relatório das quatro crates, baseline de CPU/RAM/startup/GPUI/I/O, diagnóstico priorizado, método de benchmark e plano. Nenhum código de produção alterado.

## 3. Condições de entrada

- Capri 1.0 (M0019) encerrada formalmente por evidência.
- Dependências desta missão em DONE por evidência verificável.
- Esta é a única missão IN_PROGRESS, selecionada conforme DAG/playbook.
- Repositório, branch, HEAD, PRs, CI e working tree acessíveis revalidados; estados não observáveis permanecem NOT_VERIFIED.
- DEC-021 e baseline CAPRI-POST1-EXP-0.1 integradas.
- Mudanças materiais seguem Change Control.

## 4. Tarefas

1. Revalidar GitHub, branches, HEAD, PRs, CI, árvore, documentação, código e arquivos observáveis; marcar como NOT_VERIFIED o que não puder ser visto.
2. Inspecionar Domain, Application, Infrastructure e Desktop: ownership, alocações, clonagens, estruturas, acoplamento, duplicação, código obsoleto e complexidade.
3. Auditar CPU, RAM, working set, private bytes, picos, retenção, threads, locks, filas, backpressure, budgets, cancellation, lifecycle e shutdown.
4. Medir startup frio/quente, primeira UI utilizável, latência de interação, navegação, scroll, GPUI, frames perdidos e carga.
5. Auditar provider/Ollama, modelos, streaming, contexto, agentes, tools, Skills, Browser/MCP e Effect Dispatcher sem coletar conteúdo privado.
6. Auditar SQLite, EXPLAIN QUERY PLAN, índices, transações, WAL, migrações, conexões, crescimento, backup e recovery sem mudar política de dados.
7. Auditar rede, DNS, TLS, proxy, WebView2, MCP, Tokio, Reqwest, buffers, retry e cancelamento preservando segurança.
8. Auditar Cargo, features, lockfile, dependências, advisories, licenças, SBOM, build timings e tamanho do executável.
9. Estabelecer baseline com hardware/SO/toolchain/build/dados/cenário identificados, repetições e estatísticas adequadas.
10. Priorizar oportunidades com localização, evidência, causa, confiança, impacto, risco, esforço, teste e rollback.

## 5. Restrições

- Rust como linguagem principal; GPUI permanece na UI desktop.
- Preservar modular monolith e quatro crates: Domain, Application, Infrastructure e Desktop.
- Domain não conhece UI/rede/filesystem; Application define use cases/ports; Infrastructure implementa adapters; Desktop compõe/apresenta.
- Preservar Policy Engine, Effect Dispatcher, least privilege, deny-by-default, fail-closed, aprovação humana, auditoria, budgets, deadlines e cancellation.
- Não adicionar microserviços, scripts arbitrários, permissões, serviços pagos ou providers sem decisão/CR necessária.
- Não presumir hardware, API, modelo ou sistema operacional sem fonte/teste.
- Não enfraquecer testes, CI, RustSec, SBOM ou critérios.
- Mock, stub, documentação e screenshot não equivalem a comportamento real.
- Nenhum merge, release ou efeito externo de alto impacto sem autorização específica.

## 6. Critérios de aceitação

- [ ] **AC-M0020-01:** Inventário das quatro crates e boundaries com referências a arquivos/funções.
- [ ] **AC-M0020-02:** Estado documental reconciliado com código, separando implementado, parcial, stub, planejado e desconhecido.
- [ ] **AC-M0020-03:** Baseline de CPU, memória, startup e responsividade medida ou NOT_VERIFIED com motivo.
- [ ] **AC-M0020-04:** GPUI e render thread avaliadas em repouso, navegação e carga.
- [ ] **AC-M0020-05:** IA, agentes, ferramentas, providers, contexto e concorrência auditados sem exposição de conteúdo.
- [ ] **AC-M0020-06:** SQLite, rede, Browser/MCP, I/O e lifecycle auditados com evidências.
- [ ] **AC-M0020-07:** Dependências, features, builds, binário, advisories, licenças e SBOM revisados.
- [ ] **AC-M0020-08:** Mapa priorizado contém localização, evidência, impacto, confiança, risco, esforço, teste e rollback.
- [ ] **AC-M0020-09:** Plano de otimização tem método comparável antes/depois e não inventa metas.
- [ ] **AC-M0020-10:** Nenhum código executável, dependência de produção ou política foi alterado.

Cada critério exige evidência própria ou referência inequívoca. Estados: PASS, FAIL, NOT_VERIFIED ou N/A_APPROVED. Não promover por inferência.

## 7. Validação

- Testes Domain/Application para casos positivos, negativos, limites, concorrência e falhas.
- Integração em SO/hardware/serviço real quando a capacidade depender deles.
- Rustfmt, Clippy, testes workspace e Release nos alvos aprovados.
- CI Windows exigida; alvos adicionais só quando formalmente suportados.
- Auditoria de origem, licença, dependências transitivas, RustSec, SBOM e Cargo.lock para alterações.
- Benchmarks revelam hardware, SO, toolchain, perfil, modelo/dados, cenário e repetições.

## 8. Riscos

1. Ambientes diferentes contaminam comparação; registrar hardware e SO.
2. Profiling introduz overhead; medir custo da instrumentação.
3. Relatórios podem expor dados privados; sanitizar e manter apenas agregados.

Riscos não resolvidos permanecem no Risk Register. Aceite residual crítico exige decisão humana expressa.

## 9. Entregáveis

- Código ou estudo correspondente ao escopo.
- ADR/CR para decisões materiais.
- Testes e relatório reproduzível.
- Evidências em 07_STATE/EVIDENCE/M0020/.
- Atualização da missão, board, state, risks, backlog e handoff.
- Prompt autocontido em 09_PROMPTS/NEXT_SESSION_PROMPT.md.

## 10. Relatório de execução

Preencher ao encerrar: data/ambiente; repo/branch/commit; resumo; arquivos alterados; testes/resultados; critérios PASS/FAIL/NOT_VERIFIED; riscos residuais; decisões/CRs; limitações; estado proposto.

## 11. Encerramento

DONE exige ACs obrigatórios aprovados por evidência, entregáveis revisáveis, CI concluída e riscos críticos tratados. Não iniciar a próxima missão no mesmo chat do encerramento.
