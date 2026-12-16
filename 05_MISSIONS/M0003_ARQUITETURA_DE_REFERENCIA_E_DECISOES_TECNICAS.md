# M0003 — Arquitetura de referência e decisões técnicas

**Fase:** P00  
**Ordem:** 02  
**Estado inicial:** `BLOCKED`  
**Estado atual:** **DONE** — conclusão documental e integração verificadas  
**Iniciada em:** 2026-12-14 (America/Sao_Paulo)  
**Branch de entrega:** `mission/M0003-architecture-reference`  
**Branch de closeout:** `mission/M0003-closeout`  
**Base de integração em main:** `83ad6ad7bd0ab062a4dfc764822f6f8968c48247` (merge da PR #6)  
**HEAD da branch integrado:** `fe109167b0646328cda38390d7d1d47e804e0cfc`  
**Merge commit verificado:** `83ad6ad7bd0ab062a4dfc764822f6f8968c48247`  
**Dependências:** M0002 — DONE, 7/7 PASS  
**Peso inicial:** 1 unidade no roadmap documental.

## 1. Objetivo

Definir a arquitetura de referência que permite evoluir Capri sem acoplamento excessivo e com fronteiras seguras.

## 2. Resultado esperado

Modelo de contexto/componentes/dados/fluxos, contratos de domínio, threat model e ADRs fundamentais.

## 3. Por que esta missão existe

Esta missão transforma uma parte do roadmap em resultado verificável. Ela não autoriza executar trabalho de missões futuras. O foco é produzir a menor entrega completa que satisfaça os requisitos associados, mantenha a arquitetura e reduza os riscos descritos.

## 4. Entradas obrigatórias

- `AI_RULES.md` e `AGENTS.md`.
- `01_GOVERNANCE/OPERATING_CONTRACT.md`, `DEFINITION_OF_DONE.md`, `SECURITY_RULES.md`, `HUMAN_APPROVALS.md`.
- `02_PRODUCT/PRODUCT_VISION.md`, `V1_SCOPE.md`, `REQUIREMENTS.md`, `ACCEPTANCE_TRACEABILITY.md`.
- `03_ARCHITECTURE/ARCHITECTURE_PRINCIPLES.md` e documentos do domínio correspondente.
- `04_ROADMAP/ROADMAP.md` e `PHASE_GATES.md`.
- `07_STATE/PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md`.
- Entregáveis/evidências de todas as dependências: M0002.

## 5. Tarefas detalhadas

1. Inspecionar arquitetura encontrada e distinguir o que deve ser preservado do que falta.
2. Produzir C4/contexto, componentes, dependências e fluxos de dados.
3. Decidir boundaries/crates/módulos sem fragmentação prematura.
4. Definir contratos iniciais de providers, conversa, tools, Skills, agents, policy e audit.
5. Definir persistência, segredo, migração, retenção, backup e exclusão.
6. Modelar ameaças, fronteiras de confiança, prompt injection e Computer Use.
7. Avaliar GPUI, Windows APIs, UI Automation, IPC apenas se justificado, e dependências.
8. Registrar ADRs com alternativas, trade-offs, consequências e revisão.

## 6. Limites e não objetivos

- Não implementar escopo pertencente a outra missão.
- Não alterar baseline, arquitetura, permissões ou dependências críticas sem registrar decisão/CR.
- Não presumir que API, versão ou serviço funciona sem verificar fonte oficial e testar.
- Não descartar alteração preexistente do usuário.
- Não transformar protótipo, mock ou stub em alegação de funcionalidade pronta.
- Operações externas, destrutivas, privilegiadas, push, merge e publicação seguem `HUMAN_APPROVALS.md`.
- Se o estado real contradisser o plano, documentar a divergência e solicitar decisão apenas se irreversível/material.

## 7. Entregáveis

- Artefato funcional/documental correspondente ao resultado esperado.
- Testes e validações criados/ajustados dentro do escopo.
- Documentação técnica e de uso pertinente.
- Evidência por critério em `07_STATE/EVIDENCE/` ou local rastreável no repo.
- Relatório de execução atualizado neste arquivo.
- Atualização do estado, board, riscos, backlog e próximo prompt.

## 8. Critérios de aceitação

- [x] **AC-M0003-01 — PASS:** Arquitetura cobre todos os domínios da 1.0 e suas dependências.
  - Evidência: 07_STATE/EVIDENCE/M0003/AC-M0003-01.md.
- [x] **AC-M0003-02 — PASS:** Direção de dependências mantém domínio independente de UI/infra.
  - Evidência: 07_STATE/EVIDENCE/M0003/AC-M0003-02.md.
- [x] **AC-M0003-03 — PASS:** Policy intercepta toda execução com side effect no contrato arquitetural.
  - Evidência: 07_STATE/EVIDENCE/M0003/AC-M0003-03.md. Implementação runtime e testes futuros ficam em M0009/M0012–M0014/M0017.
- [x] **AC-M0003-04 — PASS:** Data flows, storage e secret handling estão definidos.
  - Evidência: 07_STATE/EVIDENCE/M0003/AC-M0003-04.md.
- [x] **AC-M0003-05 — PASS:** Threat model identifica ativos, atores, ameaças e controles.
  - Evidência: 07_STATE/EVIDENCE/M0003/AC-M0003-05.md.
- [x] **AC-M0003-06 — PASS:** GPUI/toolchain/Windows assumptions foram validados em fontes oficiais atuais.
  - Evidência: 07_STATE/EVIDENCE/M0003/AC-M0003-06.md. Build e validação de runtime permanecem em M0004/M0005.
- [x] **AC-M0003-07 — PASS:** Decisões críticas têm ADR e riscos residuais.
  - Evidência: 07_STATE/EVIDENCE/M0003/AC-M0003-07.md; ADR-CAPRI-010..016.

**Resultado documental:** 7/7 PASS. PASS atesta a arquitetura e a rastreabilidade documental; não atesta implementação, compilação ou testes de runtime.

## 9. Plano de validação

- Validar cada entregável contra critério associado.
- Executar testes pertinentes em ambiente identificado; não substituir teste real por afirmação.
- Cobrir fluxo positivo, negativo, limites, timeout/cancelamento e regressão quando aplicável.
- Registrar comandos exatos, exit code e resumo de saída; sanitizar dados.
- Se o recurso depender de serviço/credencial indisponível, registrar `NOT_VERIFIED` e impacto.

## 10. Riscos residuais transferidos

| ID | Risco | Destino/mitigação | Estado |
|---|---|---|---|
| M0003-R1 | GPUI pré-1.0 e par de crates podem mudar; runtime Win10 22H2 não provado | Fixar GPUI/toolchain em M0004; build/smoke test em Win10 22H2 x64 e Win11 x64 em M0005 | OPEN — fora do escopo documental |
| M0003-R2 | Policy/dispatcher ainda não implementados | Implementar e testar em M0009/M0017 | OPEN — implementação futura |
| M0003-R3 | Criptografia integral, retention e backup não decididos | ADR-CAPRI-016 PROPOSED; decisão explícita do responsável de produto | OPEN — decisão necessária |
| M0003-R4 | Credential Manager: limite de blob e CREDENTIALW.Persist ainda OPEN | Auditar API em M0004; resolver Persist e testar sessão/logoff/perfil em M0007 antes da aceitação do adapter | OPEN — subdecisão futura |
| M0003-R5 | UI Automation varia por accessibility provider | Testes reais em M0013/M0014 | OPEN — validação futura |
| M0003-R6 | Wrapper/SQLite e toolchain ainda não fixados | Pin e auditoria em M0004 | OPEN — dependência futura |
| M0003-R7 | OCR pode reconhecer alvo incorretamente ou expor tela | Fallback local/delimitado/não confiável; sem egress/retenção; testes M0013/M0014 | OPEN — validação futura |

Esses riscos permanecem registrados como residuais e são transferidos às missões responsáveis. O encerramento documental não equivale a aceitar risco de release nem a declarar implementação ou teste concluído.

## 11. Relatório final de execução — DONE

- **Data/ambiente:** 2026-12-15; execução documental remota via integração GitHub.
- **Repositório:** macrifilho13-netizen/Capri.
- **Base de integração:** main em `83ad6ad7bd0ab062a4dfc764822f6f8968c48247`.
- **PR de entrega:** [#6 — M0003](https://github.com/macrifilho13-netizen/Capri/pull/6), estado CLOSED/MERGED.
- **Branch de entrega:** mission/M0003-architecture-reference.
- **HEAD integrado da branch:** fe109167b0646328cda38390d7d1d47e804e0cfc.
- **Merge commit:** 83ad6ad7bd0ab062a4dfc764822f6f8968c48247; confirmado como HEAD de main após o merge.
- **Entregáveis:** arquitetura C4, modular monolith com quatro crates, mapa de domínios, contracts/ports, dataflows, data model, threat model, storage/secret handling, Windows/UIA, GPUI, concurrency, Skills, MCP/browser e agent orchestration.
- **ADRs:** ADR-CAPRI-010..015 aprovados no escopo técnico da missão, com CREDENTIALW.Persist como subdecisão OPEN em ADR-013; ADR-CAPRI-016 PROPOSED para decisão explícita do responsável de produto.
- **Evidências:** AC-M0003-01..07, individualizadas em 07_STATE/EVIDENCE/M0003; 7/7 PASS documental.
- **Revisão:** três pontos de revisão (OCR fallback, CREDENTIALW.Persist e GPUI/Windows runtime) corrigidos/esclarecidos na branch; comentários respondidos e revisão COMMENT registrada; PR #6 mesclada após autorização expressa do usuário.
- **Validações executadas:** leitura documental, revisão de consistência arquitetural, fontes oficiais GPUI/Rust/Microsoft/SQLite, conferência de diff, branches, PR e commit integrado via GitHub.
- **Não executados:** Cargo build, rustfmt, clippy, testes unitários/integrados, teste Windows real, smoke test GPUI, teste UIA/COM, OCR real, CredMan ou SQLite em runtime. Nenhum código ou manifest Cargo foi criado.
- **Working tree local original:** NOT_VERIFIED.
- **Implementação funcional confirmada:** permanece 0,0%; M0003 foi entrega documental/arquitetural.
- **Riscos residuais:** M0003-R1..R7 permanecem no RISK_REGISTER.md, com validações e decisões atribuídas a missões futuras.
- **Resultado:** M0003 DONE — 7/7 critérios PASS documental; integração remota confirmada.

## 12. Encerramento

M0003 está formalmente concluída no escopo documental aprovado. Os sete critérios de aceitação têm evidências individuais; os três esclarecimentos da revisão foram tratados; a PR #6 foi mesclada com autorização expressa e o merge commit foi confirmado como HEAD de main.

O estado DONE não representa implementação funcional. Não houve criação de código Rust, Cargo build, testes de aplicação ou testes de runtime. CREDENTIALW.Persist permanece uma subdecisão OPEN; ADR-CAPRI-016 permanece PROPOSED; testes de GPUI/Windows, Computer Use/OCR e Credential Manager permanecem atribuídos às missões correspondentes.

M0004 está READY, pois sua dependência M0003 foi concluída, mas permanece NOT_STARTED. Exige instrução explícita do usuário para começar. Esta conclusão não autoriza execução automática da missão seguinte.

## 13. Continuidade

O estado persistente, board, risco, contexto atual e prompt da próxima sessão foram sincronizados na branch `mission/M0003-closeout`. Essa sincronização será submetida em PR separada para revisão/merge humano.
