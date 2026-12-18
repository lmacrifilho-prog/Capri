# M0008 — Conversação, contexto e histórico

**Fase:** P02  
**Ordem:** 07  
**Estado atual:** `IN_PROGRESS` — 0/7 AC PASS; 7/7 NOT_VERIFIED; branch `mission/M0008-conversation-context-history`; dependências integradas.  
**Dependências:** M0006, M0007  
**Peso inicial:** 1 unidade no roadmap documental.

## 1. Objetivo

Entregar fluxo central de conversa com contexto explícito, histórico persistente e cancelamento.

## 2. Resultado esperado

Conversa ponta a ponta com mensagens, estados, streaming (se suportado), histórico e exclusão conforme política.

## 3. Por que esta missão existe

Esta missão transforma uma parte do roadmap em resultado verificável. Ela não autoriza executar trabalho de missões futuras. O foco é produzir a menor entrega completa que satisfaça os requisitos associados, mantenha a arquitetura e reduza os riscos descritos.

## 4. Entradas obrigatórias

- `AI_RULES.md` e `AGENTS.md`.
- `01_GOVERNANCE/OPERATING_CONTRACT.md`, `DEFINITION_OF_DONE.md`, `SECURITY_RULES.md`, `HUMAN_APPROVALS.md`.
- `02_PRODUCT/PRODUCT_VISION.md`, `V1_SCOPE.md`, `REQUIREMENTS.md`, `ACCEPTANCE_TRACEABILITY.md`.
- `03_ARCHITECTURE/ARCHITECTURE_PRINCIPLES.md` e documentos do domínio correspondente.
- `04_ROADMAP/ROADMAP.md` e `PHASE_GATES.md`.
- `07_STATE/PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md`.
- Entregáveis/evidências de todas as dependências: M0006, M0007.

## 5. Tarefas detalhadas

1. Definir modelo conversation/message/part e transições.
2. Implementar composer, envio, resposta, streaming e status de operação.
3. Montar contexto respeitando limites, seleção e privacidade.
4. Persistir e recuperar histórico com migração inicial.
5. Implementar cancelamento e tratamento de resposta parcial.
6. Permitir renomear/selecionar/excluir conversa conforme escopo.
7. Testar falhas de provider, storage, timeout, restart e duplicidade.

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

- [x] **AC-M0008-01:** Usuário envia e recebe resposta em fluxo testado.
  - Estado: `PASS`.
  - Evidência: `07_STATE/EVIDENCE/M0008/AC-M0008-01.md`; teste de integração Application + adapter Ollama loopback + SQLite.
- [x] **AC-M0008-02:** Histórico mantém ordem/consistência após restart.
  - Estado: `PASS`.
  - Evidência: `07_STATE/EVIDENCE/M0008/AC-M0008-02.md`; reabertura SQLite, ordem e recuperação de stream interrompido.
- [x] **AC-M0008-03:** Estados streaming/completed/cancelled/failed são distinguíveis.
  - Estado: `PASS`.
  - Evidência: `07_STATE/EVIDENCE/M0008/AC-M0008-03.md`; invariantes Domain, serviço, adapter e projeção UI.
- [ ] **AC-M0008-04:** Contexto enviado é minimizado e explicável.
  - Estado atual: `NOT_VERIFIED` até CI PR #50352323569 validar o painel acessível adicionado no commit `97cda074865c5dc298b95acfa02c56bf2a6081f8`.
  - Evidência provisória: `07_STATE/EVIDENCE/M0008/AC-M0008-04.md`.
- [x] **AC-M0008-05:** Cancelamento não apresenta resposta parcial como completa.
  - Estado: `PASS`.
  - Evidência: `07_STATE/EVIDENCE/M0008/AC-M0008-05.md`; cancelamento end-to-end, parcial preservado e estado terminal imutável.
- [x] **AC-M0008-06:** Falhas não corrompem conversa nem travam UI.
  - Estado: `PASS` no escopo de falhas provider/stream testadas e I/O em background.
  - Evidência: `07_STATE/EVIDENCE/M0008/AC-M0008-06.md`.
- [ ] **AC-M0008-07:** Política de exclusão e anexos está testada/documentada.
  - Estado: `NOT_VERIFIED`; bloqueado pela decisão pendente B-002.
  - Evidência: `07_STATE/EVIDENCE/M0008/AC-M0008-07.md`.

**Resumo do estado:** 5/7 `PASS`; 0 `FAIL`; 2/7 `NOT_VERIFIED`. A missão permanece `IN_PROGRESS`.

## 9. Plano de validação

- Validar cada entregável contra critério associado.
- Executar testes pertinentes em ambiente identificado; não substituir teste real por afirmação.
- Cobrir fluxo positivo, negativo, limites, timeout/cancelamento e regressão quando aplicável.
- Registrar comandos exatos, exit code e resumo de saída; sanitizar dados.
- Se o recurso depender de serviço/credencial indisponível, registrar `NOT_VERIFIED` e impacto.

## 10. Riscos e bloqueios específicos

| ID | Risco | Impacto | Mitigação/evidência | Estado |
|---|---|---|---|---|
| M0008-R1 | Premissa ou dependência técnica divergente do estado real | Pode invalidar implementação | Confirmar em fonte oficial e ambiente real antes da decisão | OPEN |
| M0008-R2 | Evidência incompleta | Falsa conclusão | Manter AC como `NOT_VERIFIED` até validação | OPEN |

## 11. Relatório de execução

## Relatório de execução — 2026-12-18

- Repo: `lmacrifilho-prog/Capri`; branch: `mission/M0008-conversation-context-history`.
- Base M0008: `4940282a88f95b113654cf379df26d96cdd484f2`.
- HEAD de implementação revisado: `97cda074865c5dc298b95acfa02c56bf2a6081f8`; CI do HEAD em execução no momento desta atualização.
- Working tree local: `NOT_VERIFIED`; apenas refs/arquivos remotos foram inspecionados e atualizados via GitHub.
- Resumo: implementados Domain Conversation/Message, service de conversa, ContextSnapshot, armazenamento SQLite, adapter Ollama NDJSON, cancelamento e UI de Conversas/composer/histórico/perfil explícito.
- Arquivos de evidência: `07_STATE/EVIDENCE/M0008/AC-M0008-01.md` a `AC-M0008-07.md`.
- Validação: CI #472 no commit `f4825426faac23826b3a731b8a3d758d953550a2`, 2/2 jobs SUCCESS, 137 testes; smoke nativo Windows x64 e Win11 ARM64 com screenshot do shell. A CI #50352323569 valida o commit `97cda074865c5dc298b95acfa02c56bf2a6081f8`, incluindo novo assert GPUI de AC-04; estava pendente no instante deste relatório.
- Critérios: 5/7 PASS; 0 FAIL; 2 NOT_VERIFIED (AC-04 aguardando CI; AC-07 bloqueado por B-002).
- Limitações: sem smoke Ollama real do usuário; sem interação manual de envio na tela Conversas; sem teste de power-loss, disk-full ou latência quantitativa; sem exclusão/anexos; sem orçamento numérico de tokens.
- Riscos: M0008-R1..R4 abertos; B-002 e B-007 permanecem OPEN.
- Decisões: DEC-016 registra o contrato técnico Ollama NDJSON; nenhuma decisão de produto B-002 foi presumida.
- Estado proposto: `IN_PROGRESS`; não atende DoD para `DONE`.

## 12. Encerramento

Aplicar DoD. Só alterar estado para `DONE` após todos os AC obrigatórios estarem `PASS` ou `N/A_APPROVED`, entregáveis revisados e riscos críticos resolvidos/aceitos. Se houver critério em aberto, estado permanece `IN_PROGRESS`, `IN_REVIEW` ou `BLOCKED`. Atualizar `07_STATE/PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md`, `BACKLOG.md` e `DECISION_LOG.md` quando aplicável.

## 13. Prompt de execução

> ## Prompt autocontido para executar M0008

Você é o agente de desenvolvimento da Capri. Antes de atuar, leia `README.md`, `AGENTS.md`, `AI_RULES.md`, `QUICK_REFERENCE.md`, `01_GOVERNANCE/OPERATING_CONTRACT.md`, `01_GOVERNANCE/DEFINITION_OF_DONE.md`, `01_GOVERNANCE/SECURITY_RULES.md`, `01_GOVERNANCE/HUMAN_APPROVALS.md`, `01_GOVERNANCE/DECISION_LOG.md`, `02_PRODUCT/PRODUCT_VISION.md`, `02_PRODUCT/V1_SCOPE.md`, `02_PRODUCT/REQUIREMENTS.md`, `03_ARCHITECTURE/ARCHITECTURE_PRINCIPLES.md`, `04_ROADMAP/ROADMAP.md`, `07_STATE/PROJECT_STATE.md`, `07_STATE/MISSION_BOARD.md` e esta missão integralmente.

Confirme repo/branch/commit/working tree e que dependências (M0006, M0007) estão `DONE` com evidências. Execute exclusivamente **M0008 — Conversação, contexto e histórico**. Objetivo: Entregar fluxo central de conversa com contexto explícito, histórico persistente e cancelamento. Resultado esperado: Conversa ponta a ponta com mensagens, estados, streaming (se suportado), histórico e exclusão conforme política. Siga tarefas, limites e ACs. Não invente estado, APIs, comandos ou resultados. Faça mudanças incrementais e preserve trabalho existente. Para tecnologias mutáveis, consulte a documentação oficial da revisão realmente usada. Não faça merge/publicação/ação sensível sem aprovação humana. Ao terminar, valide cada AC, atualize estado/board/risco/backlog/decisões, preencha este relatório e escreva o próximo prompt em `09_PROMPTS/NEXT_SESSION_PROMPT.md`. Apresente resumo, evidências, testes e limitações. Se bloqueado, pare no limite seguro e registre o próximo passo específico.


## Registro de início — 2026-12-18

- Main/branch base: 4940282a88f95b113654cf379df26d96cdd484f2.
- M0006/M0007 DONE por evidência; PR #6 integrada. CI #429 pós-merge SUCCESS no runner Windows x64; Win11 GUI SKIPPED pelo evento push; CI #426 pré-merge 2/2 incluindo GUI.
- Working tree local: NOT_VERIFIED; workspace local não está exposto. Branch remota criada a partir da main integrada.
- Rota Conversas é placeholder genérico; não existem Conversation/Message, caso de uso de chat, adapter /api/chat ou repositório de histórico.
- M0007 fornece discovery/configuração/teste de conexão, não geração de conversa.
- Contexto inicial limitado a mensagens concluídas da conversa ativa; sem anexos, tools, browser ou outros chats.
- B-002/B-007 permanecem OPEN; nenhuma exclusão física ou hot-swap.
- AC-01..07 permanecem NOT_VERIFIED.

## Relatório de execução (em andamento)

- Data/ambiente: 2026-12-18; revisão remota GitHub; CI #429 SUCCESS x64; ambiente local NOT_VERIFIED.
- Repo/branch/commit: lmacrifilho-prog/Capri; mission/M0008-conversation-context-history; 4940282a88f95b113654cf379df26d96cdd484f2.
- Resumo: missão ativada e inventário read-only concluído; código M0008 ainda não modificado.
- Critérios: 0/7 PASS, 0 FAIL, 7/7 NOT_VERIFIED.
- Riscos: M0008-R1..R5 OPEN; B-002/B-007 OPEN.
- Estado atual: IN_PROGRESS.


## Decisão de produto B-002 aprovada — DEC-017 (2026-12-18)

O responsável de produto aprovou a política de storage/histórico da Capri 1.0. A decisão elimina o bloqueio de definição do B-002, mas a M0008 só promove AC-07 após evidência de implementação e validação.

- Histórico SQLite local e ACL Windows existentes; sem criptografia adicional própria. BitLocker opcional, sem detecção/garantia pela Capri.
- Retenção indefinida até exclusão explícita; sem purge temporal.
- Sem backup recorrente gerenciado e sem sincronização pelo aplicativo.
- Exclusão por conversa com confirmação; cascata de mensagens e secure_delete de melhor esforço. Sem garantia de apagamento forense absoluto ou remoção de cópias externas.
- Exclusão bloqueada enquanto houver geração Streaming.
- Anexos/arquivos não são suportados na 1.0.
- DECISION_LOG/DEC-017 é a autoridade. Implementar e validar exclusão/confirmation UI em AC-07; não mesclar sem autorização humana separada.
