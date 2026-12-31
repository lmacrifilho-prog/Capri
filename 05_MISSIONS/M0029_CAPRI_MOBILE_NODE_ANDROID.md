# M0029 — Capri Mobile Node — integração Android sem root

**Programa:** CAPRI-POST1-EXP-0.1  
**Ordem:** 10  
**Estado inicial:** BLOCKED  
**Dependências:** M0027  
**Progresso inicial:** 0%

## 1. Objetivo

Permitir que Android autorizado contribua com computação sem root, bootloader desbloqueado ou ROM modificada.

## 2. Resultado esperado

APK complementar com núcleo Rust e integração Android mínima.

## 3. Condições de entrada

- Capri 1.0 (M0019) encerrada formalmente por evidência.
- Dependências desta missão em DONE por evidência verificável.
- Esta é a única missão IN_PROGRESS, selecionada conforme DAG/playbook.
- Repositório, branch, HEAD, PRs, CI e working tree acessíveis revalidados; estados não observáveis permanecem NOT_VERIFIED.
- DEC-021 e baseline CAPRI-POST1-EXP-0.1 integradas.
- Mudanças materiais seguem Change Control.

## 4. Tarefas

1. Definir targets Android, ABI, toolchain e matriz real de dispositivos.
2. Projetar APK/lifecycle mantendo Node Agent e protocolo em Rust.
3. Implementar descoberta USB/ADB e LAN/Wi-Fi com pareamento/auth/revogação.
4. Detectar CPU/RAM/GPU/NPU/storage/bateria/temperatura por APIs reais.
5. Implementar budgets CPU/memória/temperatura/energia/horários/suspensão.
6. Executar tarefas isoladas sem acesso genérico a arquivos/apps/clipboard/secrets.
7. Tratar USB removido, Doze, background restrictions, encerramento e falta de bateria.
8. Persistir checkpoint mínimo e validar antes de reconectar.
9. Testar aparelhos físicos diferentes.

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

- [ ] **AC-M0029-01:** APK instala em Android físico sem root.
- [ ] **AC-M0029-02:** Núcleo de processamento/protocolo é Rust.
- [ ] **AC-M0029-03:** Pareamento/auth/autorização/revogação explícitos.
- [ ] **AC-M0029-04:** Hardware reportado sem inventar NPU/GPU.
- [ ] **AC-M0029-05:** Budgets e limites térmicos/energéticos respeitados onde API permite.
- [ ] **AC-M0029-06:** Tarefa autorizada executa e output é validado.
- [ ] **AC-M0029-07:** Desconexão para novas tarefas e salva estado recuperável.
- [ ] **AC-M0029-08:** Retomada usa checkpoint íntegro; não promete sobreviver a encerramento Android.
- [ ] **AC-M0029-09:** Privacidade, isolamento, lifecycle, segurança e builds aprovados.

Cada critério exige evidência própria ou referência inequívoca. Estados: PASS, FAIL, NOT_VERIFIED ou N/A_APPROVED. Não promover por inferência.

## 7. Validação

- Testes Domain/Application para casos positivos, negativos, limites, concorrência e falhas.
- Integração em SO/hardware/serviço real quando a capacidade depender deles.
- Rustfmt, Clippy, testes workspace e Release nos alvos aprovados.
- CI Windows exigida; alvos adicionais só quando formalmente suportados.
- Auditoria de origem, licença, dependências transitivas, RustSec, SBOM e Cargo.lock para alterações.
- Benchmarks revelam hardware, SO, toolchain, perfil, modelo/dados, cenário e repetições.

## 8. Riscos

1. Android encerra apps em background; checkpoint é essencial.
2. Drivers GPU/NPU variam por fabricante; suportar combinações testadas.
3. Bateria/temperatura exigem limites conservadores.

Riscos não resolvidos permanecem no Risk Register. Aceite residual crítico exige decisão humana expressa.

## 9. Entregáveis

- Código ou estudo correspondente ao escopo.
- ADR/CR para decisões materiais.
- Testes e relatório reproduzível.
- Evidências em 07_STATE/EVIDENCE/M0029/.
- Atualização da missão, board, state, risks, backlog e handoff.
- Prompt autocontido em 09_PROMPTS/NEXT_SESSION_PROMPT.md.

## 10. Relatório de execução

Preencher ao encerrar: data/ambiente; repo/branch/commit; resumo; arquivos alterados; testes/resultados; critérios PASS/FAIL/NOT_VERIFIED; riscos residuais; decisões/CRs; limitações; estado proposto.

## 11. Encerramento

DONE exige ACs obrigatórios aprovados por evidência, entregáveis revisáveis, CI concluída e riscos críticos tratados. Não iniciar a próxima missão no mesmo chat do encerramento.
