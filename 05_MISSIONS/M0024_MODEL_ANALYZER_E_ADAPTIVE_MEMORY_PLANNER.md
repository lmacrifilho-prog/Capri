# M0024 — Model Analyzer e Adaptive Memory Planner

**Programa:** CAPRI-POST1-EXP-0.1  
**Ordem:** 5  
**Estado inicial:** BLOCKED  
**Dependências:** M0023  
**Progresso inicial:** 0%

## 1. Objetivo

Analisar formatos/arquiteturas de modelos e planejar memória antes de executar inferência.

## 2. Resultado esperado

Parser Rust para formatos aprovados e planner de RAM/VRAM/KV cache/buffers.

## 3. Condições de entrada

- Capri 1.0 (M0019) encerrada formalmente por evidência.
- Dependências desta missão em DONE por evidência verificável.
- Esta é a única missão IN_PROGRESS, selecionada conforme DAG/playbook.
- Repositório, branch, HEAD, PRs, CI e working tree acessíveis revalidados; estados não observáveis permanecem NOT_VERIFIED.
- DEC-021 e baseline CAPRI-POST1-EXP-0.1 integradas.
- Mudanças materiais seguem Change Control.

## 4. Tarefas

1. Escolher formato por ADR; GGUF é candidato, não escolha implícita.
2. Especificar parser bounded para magic/version, metadados, offsets, dimensões, tipos, alinhamento e integridade.
3. Identificar camadas, tensores, parâmetros totais/ativos, experts, embeddings, atenção, KV cache e quantização.
4. Classificar modelos densos, MoE, híbridos, sparse e recorrentes; suporte explícito.
5. Recusar formatos, versões, campos, arquiteturas e tipos desconhecidos.
6. Planejar pesos, offload, KV cache, buffers, scratch, prefetch e reserva do sistema.
7. Usar aritmética checked e limites de leitura/alocação.
8. Separar memória estimada de capacidade real do backend.
9. Criar fixtures válidas/malformadas e testes determinísticos.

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

- [ ] **AC-M0024-01:** Formato escolhido por ADR com justificativa.
- [ ] **AC-M0024-02:** Parser aceita somente formatos/versões/tipos suportados.
- [ ] **AC-M0024-03:** Metadados estruturais corretos em fixtures.
- [ ] **AC-M0024-04:** Overflow/offset/tamanho/truncamento rejeitados sem panic ou alocação excessiva.
- [ ] **AC-M0024-05:** Planner separa pesos, KV cache, buffers, prefetch e reserva.
- [ ] **AC-M0024-06:** Planner produz planos determinísticos.
- [ ] **AC-M0024-07:** Não alegar execução baseada apenas em análise estrutural.
- [ ] **AC-M0024-08:** Identidade, digest, revisão e proveniência preservados.
- [ ] **AC-M0024-09:** Testes, CI e limitações documentados.

Cada critério exige evidência própria ou referência inequívoca. Estados: PASS, FAIL, NOT_VERIFIED ou N/A_APPROVED. Não promover por inferência.

## 7. Validação

- Testes Domain/Application para casos positivos, negativos, limites, concorrência e falhas.
- Integração em SO/hardware/serviço real quando a capacidade depender deles.
- Rustfmt, Clippy, testes workspace e Release nos alvos aprovados.
- CI Windows exigida; alvos adicionais só quando formalmente suportados.
- Auditoria de origem, licença, dependências transitivas, RustSec, SBOM e Cargo.lock para alterações.
- Benchmarks revelam hardware, SO, toolchain, perfil, modelo/dados, cenário e repetições.

## 8. Riscos

1. Formatos mudam; versionar e recusar versões desconhecidas.
2. Arquivos hostis podem causar DoS; impor limites.
3. Estimativas diferem do backend; validar e manter margens.

Riscos não resolvidos permanecem no Risk Register. Aceite residual crítico exige decisão humana expressa.

## 9. Entregáveis

- Código ou estudo correspondente ao escopo.
- ADR/CR para decisões materiais.
- Testes e relatório reproduzível.
- Evidências em 07_STATE/EVIDENCE/M0024/.
- Atualização da missão, board, state, risks, backlog e handoff.
- Prompt autocontido em 09_PROMPTS/NEXT_SESSION_PROMPT.md.

## 10. Relatório de execução

Preencher ao encerrar: data/ambiente; repo/branch/commit; resumo; arquivos alterados; testes/resultados; critérios PASS/FAIL/NOT_VERIFIED; riscos residuais; decisões/CRs; limitações; estado proposto.

## 11. Encerramento

DONE exige ACs obrigatórios aprovados por evidência, entregáveis revisáveis, CI concluída e riscos críticos tratados. Não iniciar a próxima missão no mesmo chat do encerramento.
