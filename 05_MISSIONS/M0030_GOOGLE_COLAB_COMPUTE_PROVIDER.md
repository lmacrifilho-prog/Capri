# M0030 — Provedor de computação temporária Google Colab

**Programa:** CAPRI-POST1-EXP-0.1  
**Ordem:** 11  
**Estado inicial:** BLOCKED  
**Dependências:** M0027  
**Progresso inicial:** 0%

## 1. Objetivo

Estudar e, só com mecanismo oficial/documentado e permitido, oferecer execução opcional em sessões Colab temporárias.

## 2. Resultado esperado

Decisão de viabilidade e, se permitido, adaptador interativo com manifesto mínimo e persistência externa.

## 3. Condições de entrada

- Capri 1.0 (M0019) encerrada formalmente por evidência.
- Dependências desta missão em DONE por evidência verificável.
- Esta é a única missão IN_PROGRESS, selecionada conforme DAG/playbook.
- Repositório, branch, HEAD, PRs, CI e working tree acessíveis revalidados; estados não observáveis permanecem NOT_VERIFIED.
- DEC-021 e baseline CAPRI-POST1-EXP-0.1 integradas.
- Mudanças materiais seguem Change Control.

## 4. Tarefas

1. Consultar documentação/termos atuais e identificar operações permitidas.
2. Verificar APIs oficiais de sessão; ausência de API significa unsupported.
3. Exigir autorização explícita por sessão; não registrar credenciais.
4. Descobrir hardware/limites diretamente e guardar origem/timestamp/incerteza.
5. Preparar manifesto fechado com arquivos/dados mínimos.
6. Persistir outputs/checkpoints fora da sessão e verificar hashes/schema.
7. Tratar expiração/cota/interrupção como parada normal e replanejar em nó autorizado.
8. Proibir rotação de contas, multi-account quota evasion, keepalive artificial, proxy, P2P, hosting não permitido e despesas automáticas.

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

- [ ] **AC-M0030-01:** Políticas/mecanismos oficiais pesquisados em fonte atual e data registrada.
- [ ] **AC-M0030-02:** Somente operações documentadas oficialmente são implementadas.
- [ ] **AC-M0030-03:** Sessão autorizada pelo usuário e hardware descoberto de fonte real.
- [ ] **AC-M0030-04:** Manifesto limita tarefa/arquivos/destino/duração.
- [ ] **AC-M0030-05:** Resultados persistidos fora do runtime e validados.
- [ ] **AC-M0030-06:** Expiração/cota/interrupção produz parada segura.
- [ ] **AC-M0030-07:** Nenhuma evasão, keepalive, proxy, P2P ou serviço pago automático.
- [ ] **AC-M0030-08:** Se inviável, entregar NOT_SUPPORTED com evidência, sem simular.

Cada critério exige evidência própria ou referência inequívoca. Estados: PASS, FAIL, NOT_VERIFIED ou N/A_APPROVED. Não promover por inferência.

## 7. Validação

- Testes Domain/Application para casos positivos, negativos, limites, concorrência e falhas.
- Integração em SO/hardware/serviço real quando a capacidade depender deles.
- Rustfmt, Clippy, testes workspace e Release nos alvos aprovados.
- CI Windows exigida; alvos adicionais só quando formalmente suportados.
- Auditoria de origem, licença, dependências transitivas, RustSec, SBOM e Cargo.lock para alterações.
- Benchmarks revelam hardware, SO, toolchain, perfil, modelo/dados, cenário e repetições.

## 8. Riscos

1. Termos/APIs mudam; revalidar.
2. Runtime temporário é volátil; nunca usar como persistência única.
3. Dados compartilhados podem exceder autorização; manifesto e egress restritos.

Riscos não resolvidos permanecem no Risk Register. Aceite residual crítico exige decisão humana expressa.

## 9. Entregáveis

- Código ou estudo correspondente ao escopo.
- ADR/CR para decisões materiais.
- Testes e relatório reproduzível.
- Evidências em 07_STATE/EVIDENCE/M0030/.
- Atualização da missão, board, state, risks, backlog e handoff.
- Prompt autocontido em 09_PROMPTS/NEXT_SESSION_PROMPT.md.

## 10. Relatório de execução

Preencher ao encerrar: data/ambiente; repo/branch/commit; resumo; arquivos alterados; testes/resultados; critérios PASS/FAIL/NOT_VERIFIED; riscos residuais; decisões/CRs; limitações; estado proposto.

## 11. Encerramento

DONE exige ACs obrigatórios aprovados por evidência, entregáveis revisáveis, CI concluída e riscos críticos tratados. Não iniciar a próxima missão no mesmo chat do encerramento.
