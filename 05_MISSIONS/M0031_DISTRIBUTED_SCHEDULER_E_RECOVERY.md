# M0031 — Scheduler distribuído, topologia adaptativa e recuperação

**Programa:** CAPRI-POST1-EXP-0.1  
**Ordem:** 12  
**Estado inicial:** BLOCKED  
**Dependências:** M0028, M0029, M0030  
**Progresso inicial:** 0%

## 1. Objetivo

Unificar decisões locais/distribuídas e recuperar tarefas com segurança usando métricas reais.

## 2. Resultado esperado

Scheduler adaptativo para recursos locais, computadores, Android e providers temporários suportados.

## 3. Condições de entrada

- Capri 1.0 (M0019) encerrada formalmente por evidência.
- Dependências desta missão em DONE por evidência verificável.
- Esta é a única missão IN_PROGRESS, selecionada conforme DAG/playbook.
- Repositório, branch, HEAD, PRs, CI e working tree acessíveis revalidados; estados não observáveis permanecem NOT_VERIFIED.
- DEC-021 e baseline CAPRI-POST1-EXP-0.1 integradas.
- Mudanças materiais seguem Change Control.

## 4. Tarefas

1. Consolidar capabilities reais de providers/nodes.
2. Modelar CPU/RAM/GPU/banda/latência/storage/energia/temperatura/transferência/sync/disponibilidade.
3. Criar benchmarks de topologia e previsão calibrada com confiança.
4. Escolher execução local quando distribuição for pior ou insegura.
5. Agendar task/pipeline/sharding onde comprovados; rejeitar tensor parallelism sem evidência.
6. Implementar checkpoints incrementais/periódicos e antes de encerramento, com versão e SHA-256.
7. Implementar transferência retomável, validação de partial files, recovery e limpeza.
8. Exigir idempotência/commit para side effects; impedir duplicação em retry.
9. Persistir tarefas/checkpoints localmente; remoto temporário é execução/cache.
10. Excluir prompts/conteúdo/secrets/caminhos privados de métricas e aprendizado.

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

- [ ] **AC-M0031-01:** Scheduler compara alternativas com medições atuais e explica razões.
- [ ] **AC-M0031-02:** Fallback local ocorre quando rede/custo/segurança invalidam distribuição.
- [ ] **AC-M0031-03:** Seleção de nó respeita autorização/budgets/capabilities/disponibilidade/revogação.
- [ ] **AC-M0031-04:** Checkpoints têm identidade/versão/hash/integridade.
- [ ] **AC-M0031-05:** Transferência retomável detecta arquivos incompletos/corrompidos.
- [ ] **AC-M0031-06:** Desconexão/restart recuperam último estado íntegro sem repetir trabalho concluído.
- [ ] **AC-M0031-07:** Retries não duplicam side effects e respeitam idempotência.
- [ ] **AC-M0031-08:** Métricas/aprendizado não contêm conteúdo privado ou credenciais.
- [ ] **AC-M0031-09:** Benchmarks mostram quando distribuição ganha ou perde.
- [ ] **AC-M0031-10:** Auditoria comprova isolamento/cancellation/shutdown/CI/documentação.

Cada critério exige evidência própria ou referência inequívoca. Estados: PASS, FAIL, NOT_VERIFIED ou N/A_APPROVED. Não promover por inferência.

## 7. Validação

- Testes Domain/Application para casos positivos, negativos, limites, concorrência e falhas.
- Integração em SO/hardware/serviço real quando a capacidade depender deles.
- Rustfmt, Clippy, testes workspace e Release nos alvos aprovados.
- CI Windows exigida; alvos adicionais só quando formalmente suportados.
- Auditoria de origem, licença, dependências transitivas, RustSec, SBOM e Cargo.lock para alterações.
- Benchmarks revelam hardware, SO, toolchain, perfil, modelo/dados, cenário e repetições.

## 8. Riscos

1. Previsões probabilísticas exigem confiança/fallback.
2. Checkpoint pode ser incompatível entre backend/versões; validar antes do restore.
3. Retry pode duplicar efeito; exigir idempotency ou proibir retry.

Riscos não resolvidos permanecem no Risk Register. Aceite residual crítico exige decisão humana expressa.

## 9. Entregáveis

- Código ou estudo correspondente ao escopo.
- ADR/CR para decisões materiais.
- Testes e relatório reproduzível.
- Evidências em 07_STATE/EVIDENCE/M0031/.
- Atualização da missão, board, state, risks, backlog e handoff.
- Prompt autocontido em 09_PROMPTS/NEXT_SESSION_PROMPT.md.

## 10. Relatório de execução

Preencher ao encerrar: data/ambiente; repo/branch/commit; resumo; arquivos alterados; testes/resultados; critérios PASS/FAIL/NOT_VERIFIED; riscos residuais; decisões/CRs; limitações; estado proposto.

## 11. Encerramento

DONE exige ACs obrigatórios aprovados por evidência, entregáveis revisáveis, CI concluída e riscos críticos tratados. Não iniciar a próxima missão no mesmo chat do encerramento.
