# M0023 — Capri Adaptive Runtime (CAR) e Automatic Local AI Optimizer

**Programa:** CAPRI-POST1-EXP-0.1  
**Ordem:** 4  
**Estado inicial:** BLOCKED  
**Dependências:** M0020  
**Progresso inicial:** 0%

## 1. Objetivo

Implementar controlador único e adaptativo de recursos, concorrência e observabilidade de inferência, otimizando componentes existentes.

## 2. Resultado esperado

Hardware Profiler, Resource Governor coordenado, Inference Profiler e autotuning reproduzível.

## 3. Condições de entrada

- Capri 1.0 (M0019) encerrada formalmente por evidência.
- Dependências desta missão em DONE por evidência verificável.
- Esta é a única missão IN_PROGRESS, selecionada conforme DAG/playbook.
- Repositório, branch, HEAD, PRs, CI e working tree acessíveis revalidados; estados não observáveis permanecem NOT_VERIFIED.
- DEC-021 e baseline CAPRI-POST1-EXP-0.1 integradas.
- Mudanças materiais seguem Change Control.

## 4. Tarefas

1. Auditar limites do AgentOrchestrationRunner, ToolDispatcher, HARD_MAX_CONCURRENCY, MAX_ACTIVE_TOOL_WORKERS, budgets e exclusividade.
2. Projetar Hardware Profiler Rust para CPU/SIMD, memória/pressão, processo, GPU/VRAM/NPU e storage; UNKNOWN quando indisponível.
3. Projetar Resource Governor único para agentes/ferramentas sem dupla reserva ou deadlocks aninhados.
4. Adaptar concorrência por CPU/RAM, tipo de tarefa, filas, custos, budgets, deadlines e cancelamento.
5. Implementar hysteresis, estabilidade, prevenção de starvation, fallback conservador e shutdown.
6. Medir queue wait, TTFT, duração, tokens/s e tokens reais do provider, falhas/timeouts, vinculados a digest/revisão.
7. Separar observação de estimativa; não contar bytes como tokens nem inventar consumo GPU.
8. Auto-benchmarks determinísticos fora de startup e thread GPUI.
9. Persistir apenas métricas agregadas locais/minimizadas.
10. Calibrar gradualmente e permitir rollback auditável após mudanças de hardware.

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

- [ ] **AC-M0023-01:** Hardware Profiler identifica recursos e UNKNOWN corretamente.
- [ ] **AC-M0023-02:** Um único Governor coordena agentes e ferramentas.
- [ ] **AC-M0023-03:** Concorrência adapta sem exceder limites rígidos/budgets.
- [ ] **AC-M0023-04:** Exclusividade, deadlines, cancellation, starvation e permissões preservados.
- [ ] **AC-M0023-05:** Hysteresis/fallback tratam métricas inválidas.
- [ ] **AC-M0023-06:** Inference Profiler usa apenas métricas medidas ou fornecidas.
- [ ] **AC-M0023-07:** Persistência não contém prompts, conteúdo, secrets ou caminhos privados.
- [ ] **AC-M0023-08:** Benchmarks reproduzíveis ocorrem fora de startup/GPUI render.
- [ ] **AC-M0023-09:** Adaptações são graduais/reversíveis e sem hot-swap de geração.
- [ ] **AC-M0023-10:** Timeout, panic, falha de métrica e shutdown deixam estado consistente.
- [ ] **AC-M0023-11:** CI Windows, testes, licenças, advisories e SBOM aprovados.

Cada critério exige evidência própria ou referência inequívoca. Estados: PASS, FAIL, NOT_VERIFIED ou N/A_APPROVED. Não promover por inferência.

## 7. Validação

- Testes Domain/Application para casos positivos, negativos, limites, concorrência e falhas.
- Integração em SO/hardware/serviço real quando a capacidade depender deles.
- Rustfmt, Clippy, testes workspace e Release nos alvos aprovados.
- CI Windows exigida; alvos adicionais só quando formalmente suportados.
- Auditoria de origem, licença, dependências transitivas, RustSec, SBOM e Cargo.lock para alterações.
- Benchmarks revelam hardware, SO, toolchain, perfil, modelo/dados, cenário e repetições.

## 8. Riscos

1. GPU/NPU podem ser indetectáveis ou não controláveis.
2. Controladores duplicados podem deadlock; manter um owner.
3. Autotuning pode degradar estabilidade; exigir limites/rollback.

Riscos não resolvidos permanecem no Risk Register. Aceite residual crítico exige decisão humana expressa.

## 9. Entregáveis

- Código ou estudo correspondente ao escopo.
- ADR/CR para decisões materiais.
- Testes e relatório reproduzível.
- Evidências em 07_STATE/EVIDENCE/M0023/.
- Atualização da missão, board, state, risks, backlog e handoff.
- Prompt autocontido em 09_PROMPTS/NEXT_SESSION_PROMPT.md.

## 10. Relatório de execução

Preencher ao encerrar: data/ambiente; repo/branch/commit; resumo; arquivos alterados; testes/resultados; critérios PASS/FAIL/NOT_VERIFIED; riscos residuais; decisões/CRs; limitações; estado proposto.

## 11. Encerramento

DONE exige ACs obrigatórios aprovados por evidência, entregáveis revisáveis, CI concluída e riscos críticos tratados. Não iniciar a próxima missão no mesmo chat do encerramento.
