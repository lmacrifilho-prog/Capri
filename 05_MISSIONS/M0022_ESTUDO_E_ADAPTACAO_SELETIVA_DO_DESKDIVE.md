# M0022 — Estudo técnico e adaptação seletiva do DeskDive

**Programa:** CAPRI-POST1-EXP-0.1  
**Ordem:** 3  
**Estado inicial:** BLOCKED  
**Dependências:** M0020  
**Progresso inicial:** 0%

## 1. Objetivo

Investigar DeskDive para decidir quais ideias ou componentes isolados podem melhorar Computer Use e observabilidade da Capri.

## 2. Resultado esperado

Relatório de arquitetura comparada, matriz de licenças/proveniência, threat model e plano de integração.

## 3. Condições de entrada

- Capri 1.0 (M0019) encerrada formalmente por evidência.
- Dependências desta missão em DONE por evidência verificável.
- Esta é a única missão IN_PROGRESS, selecionada conforme DAG/playbook.
- Repositório, branch, HEAD, PRs, CI e working tree acessíveis revalidados; estados não observáveis permanecem NOT_VERIFIED.
- DEC-021 e baseline CAPRI-POST1-EXP-0.1 integradas.
- Mudanças materiais seguem Change Control.

## 4. Tarefas

1. Inspecionar README, Cargo manifests/lock, módulos, protocolos, captura, observação, interação, Stop, takeover físico, confirmação local, MCP, lifecycle, CI e testes.
2. Fixar commit/tag, data, versões, targets e suporte de plataforma.
3. Separar código próprio, dependências, vendor e NOTICE; verificar licenças por componente.
4. Estudar pausa por entrada física, liberação de inputs, kill switch, confirmação local, escopo de sessão e auditoria.
5. Comparar com M0013/M0014, UI Automation, Policy Engine e Effect Dispatcher.
6. Revisar APIs nativas, dependências, runtime, footprint, compatibilidade Windows e superfície de ataque.
7. Classificar cada componente como reutilizar, reimplementar em Rust, referência, adiar ou rejeitar.
8. Definir testes e atribuições necessárias para adaptações.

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

- [ ] **AC-M0022-01:** Commit/tag e fontes analisadas registrados.
- [ ] **AC-M0022-02:** Arquitetura e trust boundaries documentados.
- [ ] **AC-M0022-03:** Matriz de licenças cobre código, dependências, vendor e NOTICE.
- [ ] **AC-M0022-04:** Takeover, Stop, release de inputs e confirmação comparados às proteções Capri.
- [ ] **AC-M0022-05:** Compatibilidade com quatro crates, GPUI e Windows avaliada.
- [ ] **AC-M0022-06:** Cada componente recebe decisão e justificativa.
- [ ] **AC-M0022-07:** Nenhum código é copiado sem licença, atribuição e auditoria.
- [ ] **AC-M0022-08:** Benchmarks upstream separados de medições Capri.

Cada critério exige evidência própria ou referência inequívoca. Estados: PASS, FAIL, NOT_VERIFIED ou N/A_APPROVED. Não promover por inferência.

## 7. Validação

- Testes Domain/Application para casos positivos, negativos, limites, concorrência e falhas.
- Integração em SO/hardware/serviço real quando a capacidade depender deles.
- Rustfmt, Clippy, testes workspace e Release nos alvos aprovados.
- CI Windows exigida; alvos adicionais só quando formalmente suportados.
- Auditoria de origem, licença, dependências transitivas, RustSec, SBOM e Cargo.lock para alterações.
- Benchmarks revelam hardware, SO, toolchain, perfil, modelo/dados, cenário e repetições.

## 8. Riscos

1. Licenças variam entre subcomponentes; bloquear cópia sem proveniência.
2. Modelo de segurança pode divergir do Policy Engine; não importar bypass.
3. Suporte de plataforma pode não cobrir alvos Capri.

Riscos não resolvidos permanecem no Risk Register. Aceite residual crítico exige decisão humana expressa.

## 9. Entregáveis

- Código ou estudo correspondente ao escopo.
- ADR/CR para decisões materiais.
- Testes e relatório reproduzível.
- Evidências em 07_STATE/EVIDENCE/M0022/.
- Atualização da missão, board, state, risks, backlog e handoff.
- Prompt autocontido em 09_PROMPTS/NEXT_SESSION_PROMPT.md.

## 10. Relatório de execução

Preencher ao encerrar: data/ambiente; repo/branch/commit; resumo; arquivos alterados; testes/resultados; critérios PASS/FAIL/NOT_VERIFIED; riscos residuais; decisões/CRs; limitações; estado proposto.

## 11. Encerramento

DONE exige ACs obrigatórios aprovados por evidência, entregáveis revisáveis, CI concluída e riscos críticos tratados. Não iniciar a próxima missão no mesmo chat do encerramento.
