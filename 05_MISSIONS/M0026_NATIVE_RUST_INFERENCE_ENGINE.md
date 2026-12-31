# M0026 — Native Rust Inference Engine e integração progressiva

**Programa:** CAPRI-POST1-EXP-0.1  
**Ordem:** 7  
**Estado inicial:** BLOCKED  
**Dependências:** M0025  
**Progresso inicial:** 0%

## 1. Objetivo

Construir primeira inferência local funcional end-to-end com núcleo e lógica de execução em Rust.

## 2. Resultado esperado

Backend Rust delimitado a uma arquitetura/modelo, comparado ao Ollama.

## 3. Condições de entrada

- Capri 1.0 (M0019) encerrada formalmente por evidência.
- Dependências desta missão em DONE por evidência verificável.
- Esta é a única missão IN_PROGRESS, selecionada conforme DAG/playbook.
- Repositório, branch, HEAD, PRs, CI e working tree acessíveis revalidados; estados não observáveis permanecem NOT_VERIFIED.
- DEC-021 e baseline CAPRI-POST1-EXP-0.1 integradas.
- Mudanças materiais seguem Change Control.

## 4. Tarefas

1. Escolher primeiro modelo/arquitetura via Model Analyzer, memória, licença de pesos e fixtures.
2. Definir contratos runtime, tensor, tokenizer, KV cache, sessão, stream, cancellation, deadlines e erros.
3. Implementar kernels CPU/SIMD em Rust, detecção ISA e fallback.
4. Avaliar GPU/NPU por API/crate Rust; hardware enumerado não prova execução.
5. Implementar carregamento, prefill, decode, KV cache, streaming e shutdown.
6. Integrar Memory Planner/Storage Streaming fora da GPUI.
7. Comparar TTFT, prompt/generation tokens/s, RAM/VRAM, startup, estabilidade e qualidade com Ollama.
8. Estudar speculative decoding somente com compatibilidade/equivalência comprovadas.
9. Auditar crates, FFI, shaders, build scripts, licenças e unsafe.
10. Documentar operações/formats unsupported, sem simular.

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

- [ ] **AC-M0026-01:** Primeira arquitetura/modelo executa inferência real end-to-end.
- [ ] **AC-M0026-02:** Lógica principal/kernels Capri são Rust, sem delegação oculta a runtime C/C++/Python.
- [ ] **AC-M0026-03:** CPU/SIMD detectados e fallback funciona.
- [ ] **AC-M0026-04:** GPU/NPU suportadas só após execução real verificada.
- [ ] **AC-M0026-05:** Streaming/KV/cancelamento/timeout/shutdown preservam estado.
- [ ] **AC-M0026-06:** Memory/Storage respeitam budgets.
- [ ] **AC-M0026-07:** Benchmark com Ollama usa mesmas condições.
- [ ] **AC-M0026-08:** Qualidade avaliada por tarefas, não só velocidade.
- [ ] **AC-M0026-09:** Dependências, licenças, advisories, SBOM e CI aprovados.
- [ ] **AC-M0026-10:** Limitações explícitas; nenhuma capacidade simulada.

Cada critério exige evidência própria ou referência inequívoca. Estados: PASS, FAIL, NOT_VERIFIED ou N/A_APPROVED. Não promover por inferência.

## 7. Validação

- Testes Domain/Application para casos positivos, negativos, limites, concorrência e falhas.
- Integração em SO/hardware/serviço real quando a capacidade depender deles.
- Rustfmt, Clippy, testes workspace e Release nos alvos aprovados.
- CI Windows exigida; alvos adicionais só quando formalmente suportados.
- Auditoria de origem, licença, dependências transitivas, RustSec, SBOM e Cargo.lock para alterações.
- Benchmarks revelam hardware, SO, toolchain, perfil, modelo/dados, cenário e repetições.

## 8. Riscos

1. Backend Rust pode não cobrir arquiteturas; limitar vertical slice.
2. Kernels podem requerer unsafe ou ISA; preservar forbid/fallback.
3. Comparações dependem da versão/config do Ollama; registrar tudo.

Riscos não resolvidos permanecem no Risk Register. Aceite residual crítico exige decisão humana expressa.

## 9. Entregáveis

- Código ou estudo correspondente ao escopo.
- ADR/CR para decisões materiais.
- Testes e relatório reproduzível.
- Evidências em 07_STATE/EVIDENCE/M0026/.
- Atualização da missão, board, state, risks, backlog e handoff.
- Prompt autocontido em 09_PROMPTS/NEXT_SESSION_PROMPT.md.

## 10. Relatório de execução

Preencher ao encerrar: data/ambiente; repo/branch/commit; resumo; arquivos alterados; testes/resultados; critérios PASS/FAIL/NOT_VERIFIED; riscos residuais; decisões/CRs; limitações; estado proposto.

## 11. Encerramento

DONE exige ACs obrigatórios aprovados por evidência, entregáveis revisáveis, CI concluída e riscos críticos tratados. Não iniciar a próxima missão no mesmo chat do encerramento.
