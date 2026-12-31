# M0028 — Distributed Inference — pipeline, model sharding e avaliação de paralelismo

**Programa:** CAPRI-POST1-EXP-0.1  
**Ordem:** 9  
**Estado inicial:** BLOCKED  
**Dependências:** M0026, M0027  
**Progresso inicial:** 0%

## 1. Objetivo

Demonstrar inferência distribuída quando comunicação/sincronização não anularem benefício.

## 2. Resultado esperado

Pipeline/model sharding real para configuração suportada, com baseline local e fallback.

## 3. Condições de entrada

- Capri 1.0 (M0019) encerrada formalmente por evidência.
- Dependências desta missão em DONE por evidência verificável.
- Esta é a única missão IN_PROGRESS, selecionada conforme DAG/playbook.
- Repositório, branch, HEAD, PRs, CI e working tree acessíveis revalidados; estados não observáveis permanecem NOT_VERIFIED.
- DEC-021 e baseline CAPRI-POST1-EXP-0.1 integradas.
- Mudanças materiais seguem Change Control.

## 4. Tarefas

1. Medir topologia, latência, banda, estabilidade e memória por nó.
2. Comparar local, offload, task, pipeline, model sharding e tensor parallelism.
3. Definir ownership de pesos/tensores/buffers e transferências com hashes/versões.
4. Implementar pipeline/sharding quando topologia justificar; tensor parallelism só com backend/rede validados.
5. Planejar KV cache, contexto, batch, sincronização e backpressure.
6. Testar falha/reconnect/cancelamento no meio da tarefa.
7. Demonstrar modelo maior que memória de nó somente se capacidade real/backend suportarem.
8. Comparar TTFT, tokens/s, RAM/VRAM, throughput, latência e qualidade local/distribuído.
9. Documentar topologias onde distribuição piora e selecionar local.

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

- [ ] **AC-M0028-01:** Inferência real executa em pipeline em dois nós.
- [ ] **AC-M0028-02:** Partição e ownership determinísticos/verificáveis.
- [ ] **AC-M0028-03:** Transferências têm hash, limites, cancellation e backpressure.
- [ ] **AC-M0028-04:** Desconexão não corrompe pesos/cache/estado.
- [ ] **AC-M0028-05:** Benchmarks usam mesmas condições.
- [ ] **AC-M0028-06:** Execução local escolhida quando rede anula benefício.
- [ ] **AC-M0028-07:** Model sharding acima da memória individual comprovado por execução real.
- [ ] **AC-M0028-08:** Tensor parallelism unsupported até prova de benefício.
- [ ] **AC-M0028-09:** Segurança, privacidade, revogação, auditoria e CI aprovadas.

Cada critério exige evidência própria ou referência inequívoca. Estados: PASS, FAIL, NOT_VERIFIED ou N/A_APPROVED. Não promover por inferência.

## 7. Validação

- Testes Domain/Application para casos positivos, negativos, limites, concorrência e falhas.
- Integração em SO/hardware/serviço real quando a capacidade depender deles.
- Rustfmt, Clippy, testes workspace e Release nos alvos aprovados.
- CI Windows exigida; alvos adicionais só quando formalmente suportados.
- Auditoria de origem, licença, dependências transitivas, RustSec, SBOM e Cargo.lock para alterações.
- Benchmarks revelam hardware, SO, toolchain, perfil, modelo/dados, cenário e repetições.

## 8. Riscos

1. Comunicação pode anular ganho; selecionar por medição.
2. KV cache pode saturar memória/banda; budgets por sessão.
3. Falhas parciais podem divergir estado; checkpoints/commit.

Riscos não resolvidos permanecem no Risk Register. Aceite residual crítico exige decisão humana expressa.

## 9. Entregáveis

- Código ou estudo correspondente ao escopo.
- ADR/CR para decisões materiais.
- Testes e relatório reproduzível.
- Evidências em 07_STATE/EVIDENCE/M0028/.
- Atualização da missão, board, state, risks, backlog e handoff.
- Prompt autocontido em 09_PROMPTS/NEXT_SESSION_PROMPT.md.

## 10. Relatório de execução

Preencher ao encerrar: data/ambiente; repo/branch/commit; resumo; arquivos alterados; testes/resultados; critérios PASS/FAIL/NOT_VERIFIED; riscos residuais; decisões/CRs; limitações; estado proposto.

## 11. Encerramento

DONE exige ACs obrigatórios aprovados por evidência, entregáveis revisáveis, CI concluída e riscos críticos tratados. Não iniciar a próxima missão no mesmo chat do encerramento.
