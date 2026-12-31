# M0025 — Adaptive Storage Streaming, Expert Cache e otimização de precisão

**Programa:** CAPRI-POST1-EXP-0.1  
**Ordem:** 6  
**Estado inicial:** BLOCKED  
**Dependências:** M0024  
**Progresso inicial:** 0%

## 1. Objetivo

Reduzir pressão de memória/I/O e avaliar precisão adaptável sem corromper modelos ou degradar qualidade não detectada.

## 2. Resultado esperado

Storage streaming, prefetch/cache e análise/planejamento de quantização.

## 3. Condições de entrada

- Capri 1.0 (M0019) encerrada formalmente por evidência.
- Dependências desta missão em DONE por evidência verificável.
- Esta é a única missão IN_PROGRESS, selecionada conforme DAG/playbook.
- Repositório, branch, HEAD, PRs, CI e working tree acessíveis revalidados; estados não observáveis permanecem NOT_VERIFIED.
- DEC-021 e baseline CAPRI-POST1-EXP-0.1 integradas.
- Mudanças materiais seguem Change Control.

## 4. Tarefas

1. Medir latência/throughput sequencial e aleatório de HDD, SSD SATA, NVMe e storage externo autorizado.
2. Projetar leitura assíncrona/paralela com budgets, buffers reutilizáveis, alinhamento real, deadline e cancelamento.
3. Implementar prefetch só quando próxima unidade conhecida e sobreposição I/O/compute oferecer benefício.
4. Planejar cache de pesos/segmentos e estratégias específicas para HDD.
5. Para MoE suportado, contabilizar experts e cachear por frequência/custo sem remover pesos em uso.
6. Separar sensitivity analysis, precision planning, conversão, validação e publicação.
7. Estudar KL divergence, sensibilidade por tensor/camada/expert, budget de bits e matrizes sensíveis.
8. Avaliar Trellis/bit planes apenas para formato preparado e validado.
9. Manter modelo original imutável e registrar proveniência/licença/hash dos derivados.
10. Validar tarefas de raciocínio, matemática, programação e linguagem.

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

- [ ] **AC-M0025-01:** Leitura tem limites finitos de bytes, paralelismo, memória, I/O, deadline e cancellation.
- [ ] **AC-M0025-02:** Alinhamento/direct I/O usa requisito real da plataforma e fallback.
- [ ] **AC-M0025-03:** Prefetch só mantido com ganho medido.
- [ ] **AC-M0025-04:** Cache respeita leases, orçamento e integridade.
- [ ] **AC-M0025-05:** Expert Cache só para MoE identificado e backend compatível.
- [ ] **AC-M0025-06:** Precision planner não descarta bits arbitrariamente e separa análise de conversão.
- [ ] **AC-M0025-07:** Modelo original permanece imutável; derivados possuem metadados/hash/licença.
- [ ] **AC-M0025-08:** Qualidade validada por tarefas representativas.
- [ ] **AC-M0025-09:** Benchmarks HDD/SSD e cache frio/aquecido reproduzíveis.

Cada critério exige evidência própria ou referência inequívoca. Estados: PASS, FAIL, NOT_VERIFIED ou N/A_APPROVED. Não promover por inferência.

## 7. Validação

- Testes Domain/Application para casos positivos, negativos, limites, concorrência e falhas.
- Integração em SO/hardware/serviço real quando a capacidade depender deles.
- Rustfmt, Clippy, testes workspace e Release nos alvos aprovados.
- CI Windows exigida; alvos adicionais só quando formalmente suportados.
- Auditoria de origem, licença, dependências transitivas, RustSec, SBOM e Cargo.lock para alterações.
- Benchmarks revelam hardware, SO, toolchain, perfil, modelo/dados, cenário e repetições.

## 8. Riscos

1. Streaming pode piorar HDD com I/O aleatório; medir.
2. Cache pode remover peso em uso; proteger referências.
3. Quantização pode degradar raciocínio; validar e permitir rollback.

Riscos não resolvidos permanecem no Risk Register. Aceite residual crítico exige decisão humana expressa.

## 9. Entregáveis

- Código ou estudo correspondente ao escopo.
- ADR/CR para decisões materiais.
- Testes e relatório reproduzível.
- Evidências em 07_STATE/EVIDENCE/M0025/.
- Atualização da missão, board, state, risks, backlog e handoff.
- Prompt autocontido em 09_PROMPTS/NEXT_SESSION_PROMPT.md.

## 10. Relatório de execução

Preencher ao encerrar: data/ambiente; repo/branch/commit; resumo; arquivos alterados; testes/resultados; critérios PASS/FAIL/NOT_VERIFIED; riscos residuais; decisões/CRs; limitações; estado proposto.

## 11. Encerramento

DONE exige ACs obrigatórios aprovados por evidência, entregáveis revisáveis, CI concluída e riscos críticos tratados. Não iniciar a próxima missão no mesmo chat do encerramento.
