# M0007 — Configuração e ciclo de vida dos provedores

**Fase:** P02  
**Ordem:** 06  
**Estado atual:** `IN_PROGRESS` — base de domínio, aplicação e adaptador Windows em implementação.  
**Dependências:** M0005, M0003  
**Peso inicial:** 1 unidade no roadmap documental.

## 1. Objetivo

Permitir configurar provedores/modelos com credenciais protegidas e contratos estáveis.

## 2. Resultado esperado

Provider gateway com cadastro, validação, conectividade, erros e gerenciamento seguro de credenciais.

## 3. Por que esta missão existe

Esta missão transforma uma parte do roadmap em resultado verificável. Ela não autoriza executar trabalho de missões futuras. O foco é produzir a menor entrega completa que satisfaça os requisitos associados, mantenha a arquitetura e reduza os riscos descritos.

## 4. Entradas obrigatórias

- `AI_RULES.md` e `AGENTS.md`.
- `01_GOVERNANCE/OPERATING_CONTRACT.md`, `DEFINITION_OF_DONE.md`, `SECURITY_RULES.md`, `HUMAN_APPROVALS.md`.
- `02_PRODUCT/PRODUCT_VISION.md`, `V1_SCOPE.md`, `REQUIREMENTS.md`, `ACCEPTANCE_TRACEABILITY.md`.
- `03_ARCHITECTURE/ARCHITECTURE_PRINCIPLES.md` e documentos do domínio correspondente.
- `04_ROADMAP/ROADMAP.md` e `PHASE_GATES.md`.
- `07_STATE/PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md`.
- Entregáveis/evidências de todas as dependências: M0005, M0003.

## 5. Tarefas detalhadas

1. Definir primeiro conjunto explícito de providers/models da 1.0.
2. Implementar configuração tipada e validação antes de persistir.
3. Integrar secret storage aprovado em M0003.
4. Implementar provider adapter/gateway e capacidades declaradas.
5. Mapear erros de auth, quota, rate limit, rede, timeout e endpoint.
6. Criar testes de contrato com fakes e integração real opt-in.
7. Exibir status e ações de conectar/desconectar/remover sem expor segredo.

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

- [ ] **AC-M0007-01:** Provider/model suportado está enumerado e versionado.
  - Evidência: `07_STATE/EVIDENCE/M0007/AC-M0007-01.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0007-02:** Configuração inválida não é salva/ativada silenciosamente.
  - Evidência: `07_STATE/EVIDENCE/M0007/AC-M0007-02.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0007-03:** Credencial não aparece em logs, export ou config texto puro.
  - Evidência: `07_STATE/EVIDENCE/M0007/AC-M0007-03.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0007-04:** Falhas comuns são classificadas com mensagem acionável.
  - Evidência: `07_STATE/EVIDENCE/M0007/AC-M0007-04.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0007-05:** Capabilities do provider não são presumidas nem inventadas.
  - Evidência: `07_STATE/EVIDENCE/M0007/AC-M0007-05.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0007-06:** Testes de contrato cobrem sucesso, erro, timeout e cancelamento quando suportado.
  - Evidência: `07_STATE/EVIDENCE/M0007/AC-M0007-06.md` ou referência equivalente.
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
| M0007-R1 | Provider/model 1.0 e capabilities ainda não aprovados | AC-01 não pode ser concluído sem decisão e documentação oficial | Manter catálogo vazio e não alegar suporte | OPEN |
| M0007-R2 | Escopo de persistência do Credential Manager em aberto | Persistência silenciosa ou incompatível com expectativa do usuário | Exigir Session/Local/Enterprise explicitamente no construtor; não ativar globalmente | OPEN |
| M0007-R3 | Perfil ainda não tem repositório durável/UI de ciclo de vida | Configuração não é funcional ponta a ponta | Não ativar perfil; concluir persistência e integração na UI | OPEN |
| M0007-R4 | Testes atuais usam fakes e não validam API real nem Credential Manager em execução | Evidência insuficiente para AC-03/06 | CI Windows e testes reais opt-in após provider/model e persistência aprovados | OPEN |
| M0007-R5 | Integração de rede pode bloquear a thread GPUI se chamada de forma síncrona | UI congelada e cancelamento inefetivo | Separar validação local do teste de conectividade; adotar runtime apenas após ADR/decisão | OPEN |

## 11. Relatório de execução

## Relatório de execução — atualização incremental

- Data: 2026-12-16
- Repo: `lmacrifilho-prog/Capri`
- Branch: `mission/M0007-provider-configuration-lifecycle`
- PR: #5 (Draft), https://github.com/lmacrifilho-prog/Capri/pull/5
- Main base: `215d5e761eddf0e38ccab12f35755905bec025b1`
- HEAD da atualização de CI em andamento: `8b00b866bff64eb0ccfd8c4905a4107fd2e36251`
- Resumo: adicionados tipos de domínio ProviderId/ModelId/ProfileId, ProviderEndpoint, SecretReference redigida, catálogo vazio e capacidades Unknown por padrão; serviço de configuração com validação fail-closed; erros tipados; estado AwaitingConnectionTest; porta SecretStore; adaptador Windows Credential Manager com persistência explícita e buffers temporários zeroized.
- Arquivos/artefatos alterados: `crates/capri-domain/src/providers.rs`, `crates/capri-domain/src/lib.rs`, `crates/capri-domain/Cargo.toml`, `crates/capri-application/src/provider_gateway.rs`, `crates/capri-application/src/lib.rs`, `crates/capri-infrastructure/src/windows_secret_store.rs`, `crates/capri-infrastructure/src/lib.rs`, `crates/capri-infrastructure/Cargo.toml`, `Cargo.lock`.
- Validações executadas: testes determinísticos implementados no código; CI Windows run #38 no SHA informado encontra-se em execução. Runs anteriores falharam exclusivamente em `cargo fmt --check`, cujas divergências foram corrigidas; ainda não há resultado verde do HEAD atual.
- Critérios aprovados: 0/6
- Critérios reprovados: 0
- Critérios não verificados: 6
- Bloqueios: seleção de provider/model para a 1.0 (PD-M0002-01); escolha de Persist Session/Local/Enterprise; repositório durável de perfis; integração UI; teste real opt-in de conectividade e validação de segredo em Windows.
- Estado atual: `IN_PROGRESS`; não propor `DONE` enquanto houver AC não verificado.

## 12. Encerramento

Aplicar DoD. Só alterar estado para `DONE` após todos os AC obrigatórios estarem `PASS` ou `N/A_APPROVED`, entregáveis revisados e riscos críticos resolvidos/aceitos. Se houver critério em aberto, estado permanece `IN_PROGRESS`, `IN_REVIEW` ou `BLOCKED`. Atualizar `07_STATE/PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md`, `BACKLOG.md` e `DECISION_LOG.md` quando aplicável.

## 13. Prompt de execução

> ## Prompt autocontido para executar M0007

Você é o agente de desenvolvimento da Capri. Antes de atuar, leia `README.md`, `AGENTS.md`, `AI_RULES.md`, `QUICK_REFERENCE.md`, `01_GOVERNANCE/OPERATING_CONTRACT.md`, `01_GOVERNANCE/DEFINITION_OF_DONE.md`, `01_GOVERNANCE/SECURITY_RULES.md`, `01_GOVERNANCE/HUMAN_APPROVALS.md`, `01_GOVERNANCE/DECISION_LOG.md`, `02_PRODUCT/PRODUCT_VISION.md`, `02_PRODUCT/V1_SCOPE.md`, `02_PRODUCT/REQUIREMENTS.md`, `03_ARCHITECTURE/ARCHITECTURE_PRINCIPLES.md`, `04_ROADMAP/ROADMAP.md`, `07_STATE/PROJECT_STATE.md`, `07_STATE/MISSION_BOARD.md` e esta missão integralmente.

Confirme repo/branch/commit/working tree e que dependências (M0005, M0003) estão `DONE` com evidências. Execute exclusivamente **M0007 — Configuração e ciclo de vida dos provedores**. Objetivo: Permitir configurar provedores/modelos com credenciais protegidas e contratos estáveis. Resultado esperado: Provider gateway com cadastro, validação, conectividade, erros e gerenciamento seguro de credenciais. Siga tarefas, limites e ACs. Não invente estado, APIs, comandos ou resultados. Faça mudanças incrementais e preserve trabalho existente. Para tecnologias mutáveis, consulte a documentação oficial da revisão realmente usada. Não faça merge/publicação/ação sensível sem aprovação humana. Ao terminar, valide cada AC, atualize estado/board/risco/backlog/decisões, preencha este relatório e escreva o próximo prompt em `09_PROMPTS/NEXT_SESSION_PROMPT.md`. Apresente resumo, evidências, testes e limitações. Se bloqueado, pare no limite seguro e registre o próximo passo específico.
