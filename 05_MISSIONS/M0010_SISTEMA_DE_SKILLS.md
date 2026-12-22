# M0010 — Sistema de Skills

**Fase:** P03  
**Ordem:** 09  
**Estado inicial:** `BLOCKED`  
**Estado atual:** `IN_PROGRESS` — implementação presente; validação final e fluxo visual de aprovação pendentes.  
**Dependências:** M0009 — `DONE`, 7/7 AC PASS, CI #567 2/2 SUCCESS.  
**Peso inicial:** 1 unidade no roadmap documental.

## 1. Objetivo

Criar ciclo de vida seguro para catalogar, inspecionar, aprovar e usar Skills.

## 2. Resultado esperado

Skill manifest, import inativo, validação, capabilities, ativação/revogação e testes.

## 3. Por que esta missão existe

Esta missão transforma uma parte do roadmap em resultado verificável. Ela não autoriza executar trabalho de missões futuras. O foco é produzir a menor entrega completa que satisfaça os requisitos associados, mantenha a arquitetura e reduza os riscos descritos.

## 4. Entradas obrigatórias

- `AI_RULES.md` e `AGENTS.md`.
- `01_GOVERNANCE/OPERATING_CONTRACT.md`, `DEFINITION_OF_DONE.md`, `SECURITY_RULES.md`, `HUMAN_APPROVALS.md`.
- `02_PRODUCT/PRODUCT_VISION.md`, `V1_SCOPE.md`, `REQUIREMENTS.md`, `ACCEPTANCE_TRACEABILITY.md`.
- `03_ARCHITECTURE/ARCHITECTURE_PRINCIPLES.md` e documentos do domínio correspondente.
- `04_ROADMAP/ROADMAP.md` e `PHASE_GATES.md`.
- `07_STATE/PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md`.
- Entregáveis/evidências de todas as dependências: M0009.

## 5. Tarefas detalhadas

1. Definir formato e schema versionado de manifesto.
2. Implementar import/catalog sem execução de script.
3. Registrar origem, hash, versão, licença e dependências.
4. Inspecionar capacidades e solicitar aprovação explícita para ativação.
5. Resolver capabilities somente por tool registry e Policy Engine.
6. Implementar desativação/revogação e atualização com re-review.
7. Criar fixtures benignas e maliciosas para testes.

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

- [ ] **AC-M0010-01:** Importar/listar Skill não executa conteúdo.
  - Evidência: `07_STATE/EVIDENCE/M0010/AC-M0010-01.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0010-02:** Manifest inválido/incompatível/origem desconhecida é tratado como não confiável.
  - Evidência: `07_STATE/EVIDENCE/M0010/AC-M0010-02.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0010-03:** Permissões são exibidas antes de ativar.
  - Evidência: `07_STATE/EVIDENCE/M0010/AC-M0010-03.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0010-04:** Skills não podem alterar políticas ou secrets.
  - Evidência: `07_STATE/EVIDENCE/M0010/AC-M0010-04.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0010-05:** Atualização que altera capabilities exige nova aprovação.
  - Evidência: `07_STATE/EVIDENCE/M0010/AC-M0010-05.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0010-06:** Revogação impede novas invocações e encerra/limita execução ativa.
  - Evidência: `07_STATE/EVIDENCE/M0010/AC-M0010-06.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0010-07:** Testes negativos cobrem injection/path traversal/script execution.
  - Evidência: `07_STATE/EVIDENCE/M0010/AC-M0010-07.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.

## 9. Plano de validação

- Validar cada entregável contra critério associado.
- Executar testes pertinentes em ambiente identificado; não substituir teste real por afirmação.
- Cobrir fluxo positivo, negativo, limites, timeout/cancelamento e regressão quando aplicável.
- Registrar comandos exatos, exit code e resumo de saída; sanitizar dados.
- Se o recurso depender de serviço/credencial indisponível, registrar `NOT_VERIFIED` e impacto.

## 10. Riscos e bloqueios específicos

| ID | Risco | Impacto | Mitigação/evidência | Estado |
|---|---|---|---|---|
| M0010-R1 | Premissa ou dependência técnica divergente do estado real | Pode invalidar implementação | Confirmar em fonte oficial e ambiente real antes da decisão | OPEN |
| M0010-R2 | Evidência incompleta | Falsa conclusão | Manter AC como `NOT_VERIFIED` até validação | OPEN |

## 11. Relatório de execução

**Estado em 2026-12-22:** `IN_PROGRESS` — a implementação inicial existe na branch, mas os critérios ainda não foram promovidos a PASS. A CI final está em andamento no momento do handoff.

- Repo: `lmacrifilho-prog/Capri`
- Branch: `mission/M0010-skill-system`
- HEAD de código: `85f7eb0eb849f5699d51748d3def81e7b59817c3`
- PR #9: [Draft, aberta e não mesclada](https://github.com/lmacrifilho-prog/Capri/pull/9), base `mission/M0009-controlled-tool-execution`.
- Main permanece `4940282a88f95b113654cf379df26d96cdd484f2`; nenhuma PR foi mesclada.
- Implementado: manifesto estrito e versionado, digest SHA-256, importação inativa, allowlist de Markdown, catálogo em memória, revisão de capabilities/permissões/risco, port de aprovação fail-closed, invocação restrita a ToolDispatcher, exigência de dependências ativas e revogação com cancelamento cooperativo.
- Desktop: rota Skills com catálogo/metadados/permissões/estado e aviso de bloqueio; não existe seleção de arquivo nem adapter GPUI de aprovação conectado.
- Testes adicionados: 3 no Domain e 8 no Application para manifesto, injection, hash, paths/scripts, origem/schema, capability exata, política central, nova aprovação por versão, dependências, aprovação negada e revogação/cancelamento.
- CI anterior #51160640269 falhou por um caso de teste do pacote vazio sem `SKILL.md`; a ordem de validação foi corrigida no commit `85f7eb0`.
- CI push #51162032475 e PR #51162043108: status observado `IN_PROGRESS` no momento deste registro; os dois jobs do PR são Windows x64 e Windows 11 GUI. Não há ainda resultado final nem artefato GUI.
- Resultados parciais da tentativa anterior (HEAD `39ffdee`): Clippy e compilação avançaram; 75 testes Application, 25 GPUI e 2 binários passaram; 29/30 testes Domain passaram antes da correção mencionada.
- Arquivos principais: `crates/capri-domain/src/skills.rs`, `crates/capri-application/src/skills.rs`, `crates/capri-application/src/lib.rs`, `crates/capri-application/src/tools.rs`, `apps/capri-desktop/src/lib.rs`, `Cargo.lock`.
- Critérios: 0/7 PASS oficialmente registrados; 7 NOT_VERIFIED até CI final e revisão de evidências. AC-03 tem limitação adicional: falta conectar o fluxo humano de ativação à UI.
- Riscos residuais: catálogo não persiste entre reinicializações; importação pelo file picker não conectada; SkillApprovalPort sem adapter GPUI; dependências exigem estar previamente ativas e não são resolvidas/instaladas automaticamente. B-008 continua ativo para operações Sensitive/Destructive.
- Decisões/CRs: nenhuma baseline ou política foi relaxada; nenhuma permissão/grant foi concedida.

**Próximo passo:** consultar os jobs atuais, baixar e inspecionar o artefato GUI somente se o job terminar com sucesso; corrigir qualquer falha e repetir CI no HEAD final. Depois revisar AC individualmente, conectar o fluxo visual de aprovação ou manter AC-03 NOT_VERIFIED, atualizar registros e handoff. Não mesclar PR #9 nem iniciar M0011.

## 12. Encerramento
Aplicar DoD. Só alterar estado para `DONE` após todos os AC obrigatórios estarem `PASS` ou `N/A_APPROVED`, entregáveis revisados e riscos críticos resolvidos/aceitos. Se houver critério em aberto, estado permanece `IN_PROGRESS`, `IN_REVIEW` ou `BLOCKED`. Atualizar `07_STATE/PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md`, `BACKLOG.md` e `DECISION_LOG.md` quando aplicável.

## 13. Prompt de execução

> ## Prompt autocontido para executar M0010

Você é o agente de desenvolvimento da Capri. Antes de atuar, leia `README.md`, `AGENTS.md`, `AI_RULES.md`, `QUICK_REFERENCE.md`, `01_GOVERNANCE/OPERATING_CONTRACT.md`, `01_GOVERNANCE/DEFINITION_OF_DONE.md`, `01_GOVERNANCE/SECURITY_RULES.md`, `01_GOVERNANCE/HUMAN_APPROVALS.md`, `01_GOVERNANCE/DECISION_LOG.md`, `02_PRODUCT/PRODUCT_VISION.md`, `02_PRODUCT/V1_SCOPE.md`, `02_PRODUCT/REQUIREMENTS.md`, `03_ARCHITECTURE/ARCHITECTURE_PRINCIPLES.md`, `04_ROADMAP/ROADMAP.md`, `07_STATE/PROJECT_STATE.md`, `07_STATE/MISSION_BOARD.md` e esta missão integralmente.

Confirme repo/branch/commit/working tree e que dependências (M0009) estão `DONE` com evidências. Execute exclusivamente **M0010 — Sistema de Skills**. Objetivo: Criar ciclo de vida seguro para catalogar, inspecionar, aprovar e usar Skills. Resultado esperado: Skill manifest, import inativo, validação, capabilities, ativação/revogação e testes. Siga tarefas, limites e ACs. Não invente estado, APIs, comandos ou resultados. Faça mudanças incrementais e preserve trabalho existente. Para tecnologias mutáveis, consulte a documentação oficial da revisão realmente usada. Não faça merge/publicação/ação sensível sem aprovação humana. Ao terminar, valide cada AC, atualize estado/board/risco/backlog/decisões, preencha este relatório e escreva o próximo prompt em `09_PROMPTS/NEXT_SESSION_PROMPT.md`. Apresente resumo, evidências, testes e limitações. Se bloqueado, pare no limite seguro e registre o próximo passo específico.
