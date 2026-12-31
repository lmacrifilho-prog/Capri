# M0027 — Distributed Compute Fabric — fundação de cluster e segurança dos nós

**Programa:** CAPRI-POST1-EXP-0.1  
**Ordem:** 8  
**Estado inicial:** BLOCKED  
**Dependências:** M0020, M0023  
**Progresso inicial:** 0%

## 1. Objetivo

Estabelecer base segura de computação distribuída com dois computadores voluntários e tarefas independentes.

## 2. Resultado esperado

Device Registry, Node Agent Rust, Resource Broker e transporte autenticado.

## 3. Condições de entrada

- Capri 1.0 (M0019) encerrada formalmente por evidência.
- Dependências desta missão em DONE por evidência verificável.
- Esta é a única missão IN_PROGRESS, selecionada conforme DAG/playbook.
- Repositório, branch, HEAD, PRs, CI e working tree acessíveis revalidados; estados não observáveis permanecem NOT_VERIFIED.
- DEC-021 e baseline CAPRI-POST1-EXP-0.1 integradas.
- Mudanças materiais seguem Change Control.

## 4. Tarefas

1. Criar threat model, identidade dos nós, trust establishment, protocolo, versão, revogação e estado offline.
2. Implementar Device Registry com capacidades medidas/declaradas/UNKNOWN.
3. Implementar Node Agent Rust com baixo consumo, isolamento, budgets, cancellation e shutdown.
4. Resource Broker impõe CPU/RAM quando SO permite; caso contrário sinaliza estimativa.
5. Comparar LAN/Ethernet/Wi-Fi e TCP/QUIC/Iroh por segurança, licença, manutenção e medição.
6. Implementar autenticação mútua, criptografia, replay protection e mensagens limitadas.
7. Executar tarefa autorizada sem shell arbitrário.
8. Medir latência, throughput, perda, reconnect e overhead.
9. Implementar revoke, cancel, timeout e testes de nó hostil.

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

- [ ] **AC-M0027-01:** Dois computadores reais descobertos com identidade própria.
- [ ] **AC-M0027-02:** Handshake autenticado e criptografia em transporte real.
- [ ] **AC-M0027-03:** Registry diferencia medido/declarado/UNKNOWN.
- [ ] **AC-M0027-04:** Broker impõe budgets suportados sem inventar controle GPU/NPU.
- [ ] **AC-M0027-05:** Tarefa autorizada executa e resultado é validado.
- [ ] **AC-M0027-06:** Nó remoto não recebe acesso amplo a filesystem, credenciais, processos, shell ou desktop.
- [ ] **AC-M0027-07:** Revogação impede novas tarefas.
- [ ] **AC-M0027-08:** Replay, payload excessivo, schema inválido, nó hostil e timeout falham seguro.
- [ ] **AC-M0027-09:** Métricas não contêm conteúdo privado.
- [ ] **AC-M0027-10:** CI, testes, licenças e SBOM aprovados.

Cada critério exige evidência própria ou referência inequívoca. Estados: PASS, FAIL, NOT_VERIFIED ou N/A_APPROVED. Não promover por inferência.

## 7. Validação

- Testes Domain/Application para casos positivos, negativos, limites, concorrência e falhas.
- Integração em SO/hardware/serviço real quando a capacidade depender deles.
- Rustfmt, Clippy, testes workspace e Release nos alvos aprovados.
- CI Windows exigida; alvos adicionais só quando formalmente suportados.
- Auditoria de origem, licença, dependências transitivas, RustSec, SBOM e Cargo.lock para alterações.
- Benchmarks revelam hardware, SO, toolchain, perfil, modelo/dados, cenário e repetições.

## 8. Riscos

1. Nó comprometido pode adulterar outputs; validar.
2. Limites dependem de APIs OS/driver; distinguir imposição e estimativa.
3. Descoberta LAN expõe superfície; autenticação obrigatória.

Riscos não resolvidos permanecem no Risk Register. Aceite residual crítico exige decisão humana expressa.

## 9. Entregáveis

- Código ou estudo correspondente ao escopo.
- ADR/CR para decisões materiais.
- Testes e relatório reproduzível.
- Evidências em 07_STATE/EVIDENCE/M0027/.
- Atualização da missão, board, state, risks, backlog e handoff.
- Prompt autocontido em 09_PROMPTS/NEXT_SESSION_PROMPT.md.

## 10. Relatório de execução

Preencher ao encerrar: data/ambiente; repo/branch/commit; resumo; arquivos alterados; testes/resultados; critérios PASS/FAIL/NOT_VERIFIED; riscos residuais; decisões/CRs; limitações; estado proposto.

## 11. Encerramento

DONE exige ACs obrigatórios aprovados por evidência, entregáveis revisáveis, CI concluída e riscos críticos tratados. Não iniciar a próxima missão no mesmo chat do encerramento.
