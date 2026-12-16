# M0003 — Arquitetura de referência e decisões técnicas

**Fase:** P00  
**Ordem:** 02  
**Estado inicial:** `BLOCKED`  
**Estado atual:** **IN_REVIEW**  
**Iniciada em:** 2026-12-14 (America/Sao_Paulo)  
**Branch:** `mission/M0003-architecture-reference`  
**Base remota:** `main` em `b7288368d53eeb72cc72c6b7be70b75e6a47ee80`  
**HEAD de trabalho observado:** `5149537131b25c3228b9876516b719e344db624b`  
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

## 10. Riscos e bloqueios específicos

| ID | Risco | Impacto | Mitigação/evidência | Estado |
|---|---|---|---|---|
| M0003-R1 | GPUI pré-1.0 e par de crates podem mudar | Regressão/build incompatível | Isolar Presentation; fixar gpui + gpui_platform e toolchain em M0004; smoke test em M0005 | OPEN — risco de evolução |
| M0003-R2 | Policy/dispatcher ainda não implementados | Side effect pode escapar do contrato | Fluxo único documentado em ADR-CAPRI-011; implementar/testar em M0009 e M0017 | OPEN — implementação futura |
| M0003-R3 | Criptografia integral, retention e backup não decididos | Exposição ou perda de histórico; expectativa de exclusão incorreta | ADR-CAPRI-016 PROPOSED; não implementar política antes de decisão do responsável de produto | OPEN — decisão necessária |
| M0003-R4 | Credential Manager possui limite de blob e vínculo ao perfil/logon | Provider pode exigir segredo não suportado | Limite 2.560 bytes documentado; sem fallback plaintext; validar em M0007 | OPEN — teste futuro |
| M0003-R5 | UI Automation varia conforme accessibility provider da aplicação alvo | Elemento pode estar ausente/stale ou ação não ser verificável | Worker MTA, snapshots, target fingerprint, postcondition; testes reais em M0013/M0014 | OPEN — validação futura |
| M0003-R6 | Versões de wrapper/SQLite e toolchain ainda não fixadas | Build pode divergir da documentação consultada | Pin e auditoria de licença/versão efetiva em M0004 | OPEN — dependência de M0004 |

## 11. Relatório final de execução — submetido à revisão

- **Data/ambiente:** 2026-12-14; revisão documental remota via integração GitHub; verificação de fontes oficiais atuais.
- **Repositório:** macrifilho13-netizen/Capri.
- **Base de main:** b7288368d53eeb72cc72c6b7be70b75e6a47ee80 (integração das PRs #4 e #5).
- **Branch:** mission/M0003-architecture-reference.
- **Último commit de evidência anterior à sincronização do estado:** f4461495c8c5b95efbd6632ff42dfcb435faadf4.
- **Entregáveis:** arquitetura de referência C4, modular monolith com quatro crates, mapa de domínios, contracts/ports, dataflows, data model, threat model, storage/secret handling, Windows/UIA, GPUI, concurrency, Skills, MCP/browser e agent orchestration.
- **ADRs:** ADR-CAPRI-010..015 APPROVED no escopo técnico da missão; ADR-CAPRI-016 PROPOSED para decisão explícita do responsável de produto.
- **Evidências:** AC-M0003-01..07, individualizadas em 07_STATE/EVIDENCE/M0003; 7/7 PASS documental.
- **Validações executadas:** leitura integral dos documentos de entrada; revisão de consistência arquitetural; consulta a fontes oficiais GPUI, Rust, Microsoft Windows e SQLite; conferência de branches/commits remotos via GitHub.
- **Não executados:** Cargo build, rustfmt, clippy, testes unitários/integrados, teste em Windows real, smoke test GPUI, teste UIA/COM, CredMan ou SQLite em runtime. Nenhum código ou manifest Cargo foi criado.
- **Working tree local original:** NOT_VERIFIED.
- **Implementação funcional confirmada:** permanece 0,0%; M0003 é entrega documental/arquitetural.
- **Riscos residuais:** M0003-R1..R6 em RISK_REGISTER.md; retenção/criptografia/backup continuam sob decisão do responsável de produto.
- **Estado proposto:** IN_REVIEW, aguardando revisão e merge autorizado da PR M0003.

## 12. Encerramento

Os sete critérios de aceitação da M0003 estão PASS no nível arquitetural/documental, com evidências por AC. A missão permanece IN_REVIEW até revisão e integração autorizada da PR de M0003.

O estado PASS não representa implementação funcional. Não houve criação de código Rust, build, Cargo, testes de aplicação ou teste de runtime. As escolhas de política de criptografia adicional, retenção e backup seguem PROPOSED em ADR-CAPRI-016 e OPEN em OPEN_PRODUCT_DECISIONS.md.

M0004 permanece BLOCKED até a M0003 estar formalmente DONE. Mesmo após a integração, não iniciar M0004 sem instrução explícita do usuário.

## 13. Prompt de execução

> ## Prompt autocontido para executar M0003

Você é o agente de desenvolvimento da Capri. Antes de atuar, leia `README.md`, `AGENTS.md`, `AI_RULES.md`, `QUICK_REFERENCE.md`, `01_GOVERNANCE/OPERATING_CONTRACT.md`, `01_GOVERNANCE/DEFINITION_OF_DONE.md`, `01_GOVERNANCE/SECURITY_RULES.md`, `01_GOVERNANCE/HUMAN_APPROVALS.md`, `01_GOVERNANCE/DECISION_LOG.md`, `02_PRODUCT/PRODUCT_VISION.md`, `02_PRODUCT/V1_SCOPE.md`, `02_PRODUCT/REQUIREMENTS.md`, `03_ARCHITECTURE/ARCHITECTURE_PRINCIPLES.md`, `04_ROADMAP/ROADMAP.md`, `07_STATE/PROJECT_STATE.md`, `07_STATE/MISSION_BOARD.md` e esta missão integralmente.

Confirme repo/branch/commit/working tree e que dependências (M0002) estão `DONE` com evidências. Execute exclusivamente **M0003 — Arquitetura de referência e decisões técnicas**. Objetivo: Definir a arquitetura de referência que permite evoluir Capri sem acoplamento excessivo e com fronteiras seguras. Resultado esperado: Modelo de contexto/componentes/dados/fluxos, contratos de domínio, threat model e ADRs fundamentais. Siga tarefas, limites e ACs. Não invente estado, APIs, comandos ou resultados. Faça mudanças incrementais e preserve trabalho existente. Para tecnologias mutáveis, consulte a documentação oficial da revisão realmente usada. Não faça merge/publicação/ação sensível sem aprovação humana. Ao terminar, valide cada AC, atualize estado/board/risco/backlog/decisões, preencha este relatório e escreva o próximo prompt em `09_PROMPTS/NEXT_SESSION_PROMPT.md`. Apresente resumo, evidências, testes e limitações. Se bloqueado, pare no limite seguro e registre o próximo passo específico.
