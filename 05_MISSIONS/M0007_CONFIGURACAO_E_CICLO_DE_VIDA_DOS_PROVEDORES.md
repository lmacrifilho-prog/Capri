# M0007 — Configuração e ciclo de vida dos provedores

**Fase:** P02  
**Ordem:** 06  
**Estado atual:** `DONE` — 6/6 AC PASS; CI #423 e #425 concluídas com 2/2 jobs SUCCESS; M0007-R5 aceito com risco residual pela DEC-015. PR #6 está pronta para revisão e integração; main ainda não foi alterada.  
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

- [x] **AC-M0007-01:** Provider/model suportado está enumerado e versionado.
  - Evidência: `07_STATE/EVIDENCE/M0007/AC-M0007-01.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [x] **AC-M0007-02:** Configuração inválida não é salva/ativada silenciosamente.
  - Evidência: `07_STATE/EVIDENCE/M0007/AC-M0007-02.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [x] **AC-M0007-03:** Credencial não aparece em logs, export ou config texto puro.
  - Evidência: `07_STATE/EVIDENCE/M0007/AC-M0007-03.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [x] **AC-M0007-04:** Falhas comuns são classificadas com mensagem acionável.
  - Evidência: `07_STATE/EVIDENCE/M0007/AC-M0007-04.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [x] **AC-M0007-05:** Capabilities do provider não são presumidas nem inventadas.
  - Evidência: `07_STATE/EVIDENCE/M0007/AC-M0007-05.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [x] **AC-M0007-06:** Testes de contrato cobrem sucesso, erro, timeout e cancelamento quando suportado.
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
| M0007-R1 | Identidade/capabilities do candidato Ollama | Tag mutável poderia produzir identidade incorreta | SHA-256, versão API, revalidação de tags e capabilities explícitas; CI #50186653669 passou | MITIGATED |
| M0007-R2 | Persistência LocalMachine do Credential Manager | Disponibilidade por sessão do mesmo usuário neste computador | DEC-014 aprovada; fábrica explícita; round-trip LocalMachine passou na CI #423. Providers autenticados ainda não habilitados até integração específica | MITIGATED |
| M0007-R3 | Ciclo integrado completo de UI | AC-02 exige create/edit/test/list/disable/delete | Teste GPUI/SQLite com runtime composto passou em Windows x64 e Win11 ARM64 na CI #423 | MITIGATED — AC-02 PASS |
| M0007-R4 | Segredos e superfícies de export/log | AC-03 exige não exposição de credenciais | Varredura dos 13 arquivos, teste Credential Manager/SQLite/Debug/DTO e validação de endpoint passaram na CI #423; dependências/SO/dumps externos permanecem fora do escopo | MITIGATED — AC-03 PASS |
| M0007-R5 | Cancelamento de connect/write síncronos não é imediato | O worker de fundo evita congelar a renderização GPUI; uma chamada de rede em andamento pode continuar ocupando um worker até concluir ou atingir o deadline, mesmo após pedido de cancelamento | test_provider_profile usa background_executor; adapter consulta cancelamento antes do I/O e durante leitura com polling de 100 ms; connect usa connect_timeout e write usa write_timeout até o deadline. OutcomeUnknown impede promoção de evidência tardia. DEC-015 aceita esta semântica para M0007/1.0; transporte completamente cancelável fica para missão futura | ACCEPTED WITH RESIDUAL RISK — DEC-015 |

### Atualização de implementação — gateway local e CI #308 (2026-12-17)

- Repo: lmacrifilho-prog/Capri.
- Branch: mission/M0007-provider-configuration-lifecycle.
- PR: #5 Draft, sem merge.
- HEAD de código em validação: 4e7d58a15a202439a5d0c414d29becb189879fdc.
- A view GPUI foi desacoplada do Domain e recebe ProviderModelCandidate/ProviderCapabilityStatus da camada Application. A criação/configuração de candidatos e parsing do endpoint ficam encapsulados no serviço de Application; a arquitetura segue Desktop → Application.
- O erro de compilação observado no run #306 era teste do Ollama acessando AdapterValidation como se tivesse getters. O teste agora consulta os campos públicos api_revision e capabilities.
- Run #308 (pull_request): https://github.com/lmacrifilho-prog/Capri/actions/runs/50155058224. No último registro, toolchain/checkout estavam SUCCESS; Windows x64 e Windows 11 GUI continuavam em execução; não há ainda conclusão nem artefato.
- Run #306 (HEAD bdbe6f5) falhou em compile/test por AdapterValidation; não valida o HEAD atual.
- AC-02 e AC-03: PASS após inspeção individual dos testes e da CI #423 (2/2 jobs SUCCESS). M0007 totaliza 6/6 AC PASS; a missão continua IN_PROGRESS até resolução/aceitação dos gates residuais do DoD.
- Pendências: PD-M0002-01 (provider/model 1.0), DEC-014/ADR-CAPRI-013 LocalMachine para providers autenticados, edição/persistência de evidência/lifecycle Ready, contract tests ampliados e auditoria ponta a ponta de logs/config/export/backup/dumps.

## 11. Relatório de execução

### Atualização validada — 2026-12-16

- Repo: `lmacrifilho-prog/Capri`.
- Branch: `mission/M0007-provider-configuration-lifecycle`.
- PR: [#5](https://github.com/lmacrifilho-prog/Capri/pull/5), Draft, sem merge.
- Main base: `215d5e761eddf0e38ccab12f35755905bec025b1`.
- HEAD de código validado nos runs #114/#115: `94380c6036ec4d80fcdfc4f563446f0b9598b04e`. Run #152 validou posteriormente o código em `11c6dfbe09d3c597a7c601243914a9dbad2a32cf`; após ele, a documentação da branch foi atualizada e exige nova CI no HEAD atual.
- Correção nesta etapa: aplicação de rustfmt ao teste de lifecycle do Windows Credential Manager em `crates/capri-infrastructure/src/windows_secret_store.rs`.
- Run [#114](https://github.com/lmacrifilho-prog/Capri/actions/runs/49913346314), evento push: SUCCESS no HEAD acima; job Windows x64 SUCCESS; job GUI SKIPPED pela condição do workflow para push.
- Run [#115](https://github.com/lmacrifilho-prog/Capri/actions/runs/49913354056), evento pull_request: SUCCESS no mesmo HEAD; job Windows x64 e job Windows 11 desktop smoke SUCCESS.
- No run #115 passaram 28 testes de aplicação, 15 testes GPUI/desktop, 11 testes de domínio e 3 testes de infraestrutura. O lifecycle test do Credential Manager completou com segredo sintético, referência efêmera e persistência Session no runner Windows x64.
- Artefato gráfico #115: ID `17052542527`; seis PNGs e métricas extraídos, íntegros e inspecionados individualmente; SHA-256 do ZIP `46ae683e99581a72b60d5dcbe5242a1fd39c693db2df4ea665df691bae742e5d`.
- Capturas: base/foco/Provedores/selecionada 1040×759; resize pequeno 811×592; resize grande 1019×744. DPI 96. `ForegroundActivationGranted=False`; PrintWindow foi usado no HWND validado.
- Evidência detalhada: `07_STATE/EVIDENCE/M0007/CI-RUN-114-115-2026-12-16.md`.
- Critérios aprovados: 0/6. Reprovados: 0. Não verificados: 6.
- Limites: smoke gráfico em Windows 11 Enterprise ARM64 com binário x64 emulado; não demonstra Windows x64 nativo nem Windows 10 22H2. O teste Credential Manager com Session não decide a persistência de produção nem comprova LocalMachine/Enterprise.
- Decisões/bloqueios: PD-M0002-01 continua OPEN; ADR-CAPRI-013 Persist continua OPEN; adapter SQLite de perfis já existe, mas falta compô-lo no runtime com path/ACL seguros; faltam UI CRUD/lifecycle, adapter HTTP real, worker de rede, contract tests de transporte e auditoria de redaction ponta a ponta.
- Estado permanece `IN_PROGRESS`; não promover AC por sucesso genérico da CI.



### Fechamento das AC-02 e AC-03 — 2026-12-18

- Branch: `fix/M0007-connect-error-and-profile-lifecycle`; HEAD funcional validado: `c7e78a2e576440c482e3ecfebc5071e87b670ff5`.
- CI [#423](https://github.com/lmacrifilho-prog/Capri/actions/runs/50291432430): SUCCESS nos dois jobs — Windows x64 MSVC e Windows 11 Enterprise ARM64 (aplicação x64). Rustfmt, Clippy `-D warnings`, testes workspace/all-targets, build release e smoke de janela passaram.
- Por runner: 33 testes Application, 18 Desktop/GPUI, 2 Desktop startup, 15 Domain e 34 Infrastructure; 102 testes sem falhas. Os testes específicos de AC-02 e AC-03 foram identificados nos logs individuais como `ok` em ambos os runners.
- **AC-02 PASS:** rollback SQLite após configuração inválida/reabertura, adapter não chamado e ciclo GPUI/runtime de descobrir/criar/testar/editar/retestar/desativar/remover com inventário persistente reaberto vazio.
- **AC-03 PASS:** LocalMachine aprovado pela DEC-014; round-trip no Windows Credential Manager via segunda instância, ausência dos bytes secretos no SQLite e ausência de segredo/referência/endpoint em Debug/DTO; auditoria estática de logs/export/serialização e restrição de endpoint do adapter Ollama.
- Runner Win11: artefato gráfico #17223799813, seis capturas; janela e processo encerrados com ExitCode 0. Runner x64 também encerrou com ExitCode 0.
- Limites: GPUI TestAppContext invoca handlers reais, mas não simula mouse/teclado físicos nem Ollama real. O round-trip LocalMachine não é um logoff/login físico. Logs internos de dependências, logs do SO e ferramentas externas de dump não foram auditados; não há export/import, backup de credenciais ou crash dump próprio no runtime. Providers autenticados permanecem desabilitados até integração futura.
- Estado dos critérios: **6/6 PASS**. Estado da missão: **IN_PROGRESS**, sem merge; PR #6 permanece Draft. M0007-R5 e as limitações residuais do Definition of Done precisam de tratamento separado antes de declarar a missão DONE.


### Preparação de encerramento — CI #423/#425, DoD e dependências (2026-12-18)

- HEAD funcional testado: c7e78a2e576440c482e3ecfebc5071e87b670ff5 na CI #423. HEAD final atual: 3a7b05a647b5d0cec593c81d6a3a524e001f186d, validado pela CI #425.
- CI #425: https://github.com/lmacrifilho-prog/Capri/actions/runs/50293771857 — 2/2 jobs SUCCESS (Windows x64 MSVC/Rust 1.100.1; Windows 11 Enterprise ARM64 com aplicação x64). O diff entre o HEAD funcional #423 e o HEAD #425 contém somente documentação/estado e um comentário de teste corrigido; nenhuma lógica de provider, persistência ou lifecycle mudou.
- Por runner, a CI #425 passou 102 testes: 33 Application, 18 Desktop/GPUI, 2 Desktop startup, 15 Domain e 34 Infrastructure. Rustfmt, Clippy -D warnings, build release e smoke da janela passaram. Os testes específicos de AC-02/03 já haviam passado individualmente nos dois ambientes na #423 e voltaram a passar na #425.
- Artefato Win11 da #425: ID 17225577600, nome capri-windows11-desktop-50293771857, disponível no GitHub Actions; processo encerrou com ExitCode 0 também no runner x64. Não se declara inspeção individual das imagens do artefato #425; a inspeção individual anterior foi feita no artefato #423.
- Todas as AC obrigatórias permanecem PASS (6/6). A decisão B-006 foi resolvida pela DEC-014: LocalMachine aprovado; cofre continua não conectado ao runtime Ollama sem autenticação.
- Revisão de dependências/lockfile: dependências diretas adicionadas e novos pacotes de lockfile foram conferidos quanto a versão, licença declarada e finalidade; detalhes em 07_STATE/EVIDENCE/M0007/DEPENDENCY-REVIEW-2026-12-18.md. Não foi executado cargo audit, cargo deny ou geração de SBOM nesta missão; a análise automatizada completa permanece para M0017.
- DoD concluído: requisitos/escopo, implementação, arquitetura, seis ACs, testes Windows, formatação/lint/build, revisão focalizada do diff, revisão manual de dependências e lockfile, documentação, riscos/backlog e handoff foram atualizados.
- DoD: M0007-R5 aceito formalmente como risco residual pela DEC-015. A documentação não declara cancelamento imediato de connect/write; o worker pode permanecer ocupado até retorno/timeout, e evidência tardia não é promovida.
- Limites não executados: nenhum smoke com instalação Ollama real do usuário; nenhuma validação gráfica Windows 10 22H2 ou Windows x64 gráfico nativo; nenhum logoff/login físico para o teste LocalMachine; nenhuma auditoria de logging interno de dependências, logs do sistema operacional ou ferramentas externas de dump. Os limites estão documentados; compatibilidade Windows e threat review amplo continuam nos gates posteriores.
- Estado de encerramento: missão M0007 DONE, 6/6 AC PASS, riscos residuais registrados e aceitos na DEC-015. PR #6 está pronta para revisão; merge continua sujeito à autorização humana específica e à CI do HEAD final.

### Encerramento final — 2026-12-18 (DEC-015)

- Estado: DONE; 6/6 critérios de aceitação PASS.
- R5: ACCEPTED WITH RESIDUAL RISK. Connect/write síncronos permanecem deadline-bounded e não são canceláveis no meio; a UI permanece responsiva porque o teste executa no background_executor. O worker pode permanecer ocupado até retorno/timeout; OutcomeUnknown impede evidência tardia.
- CI funcional: #423 e #425, ambas 2/2 SUCCESS. A #425 validou 102 testes por runner, Rustfmt, Clippy, release build e smoke nativo Windows x64 / Windows 11 ARM64 (app x64).
- Limitações: sem smoke Ollama real; sem Windows 10 22H2 ou Windows x64 gráfico nativo; sem logoff/login físico LocalMachine; auditoria automatizada ampla de supply chain permanece em M0017.
- Integração: PR #6 pronta para revisão; main permanece inalterada até o merge autorizado.

## 12. Encerramento

Aplicar DoD. Só alterar estado para `DONE` após todos os AC obrigatórios estarem `PASS` ou `N/A_APPROVED`, entregáveis revisados e riscos críticos resolvidos/aceitos. Se houver critério em aberto, estado permanece `IN_PROGRESS`, `IN_REVIEW` ou `BLOCKED`. Atualizar `07_STATE/PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md`, `BACKLOG.md` e `DECISION_LOG.md` quando aplicável.

## 13. Prompt de execução

> ## Prompt autocontido para executar M0007

Você é o agente de desenvolvimento da Capri. Antes de atuar, leia `README.md`, `AGENTS.md`, `AI_RULES.md`, `QUICK_REFERENCE.md`, `01_GOVERNANCE/OPERATING_CONTRACT.md`, `01_GOVERNANCE/DEFINITION_OF_DONE.md`, `01_GOVERNANCE/SECURITY_RULES.md`, `01_GOVERNANCE/HUMAN_APPROVALS.md`, `01_GOVERNANCE/DECISION_LOG.md`, `02_PRODUCT/PRODUCT_VISION.md`, `02_PRODUCT/V1_SCOPE.md`, `02_PRODUCT/REQUIREMENTS.md`, `03_ARCHITECTURE/ARCHITECTURE_PRINCIPLES.md`, `04_ROADMAP/ROADMAP.md`, `07_STATE/PROJECT_STATE.md`, `07_STATE/MISSION_BOARD.md` e esta missão integralmente.

Confirme repo/branch/commit/working tree e que dependências (M0005, M0003) estão `DONE` com evidências. Execute exclusivamente **M0007 — Configuração e ciclo de vida dos provedores**. Objetivo: Permitir configurar provedores/modelos com credenciais protegidas e contratos estáveis. Resultado esperado: Provider gateway com cadastro, validação, conectividade, erros e gerenciamento seguro de credenciais. Siga tarefas, limites e ACs. Não invente estado, APIs, comandos ou resultados. Faça mudanças incrementais e preserve trabalho existente. Para tecnologias mutáveis, consulte a documentação oficial da revisão realmente usada. Não faça merge/publicação/ação sensível sem aprovação humana. Ao terminar, valide cada AC, atualize estado/board/risco/backlog/decisões, preencha este relatório e escreva o próximo prompt em `09_PROMPTS/NEXT_SESSION_PROMPT.md`. Apresente resumo, evidências, testes e limitações. Se bloqueado, pare no limite seguro e registre o próximo passo específico.


### Atualização validada — 2026-12-17

- HEAD de código: `9589b52d1710e6d34e2721f3a0d44236bcecbce2`.
- Corrigido risco de exposição em diagnósticos: `ProviderEndpoint` não deriva Debug e retorna apenas `ProviderEndpoint([redacted])`; testes dedicados cobrem host, caminho e ProviderProfile.
- Run [#166](https://github.com/lmacrifilho-prog/Capri/actions/runs/50114046209), evento pull_request, SUCCESS nos dois jobs: Windows x64 e Windows 11 Enterprise GUI smoke. Rustfmt, Clippy `-D warnings`, release build e 64 testes workspace passaram (28 Application, 15 Desktop, 12 Domain, 9 Infrastructure); smoke de toolchain 1/1.
- Run #165 push: SUCCESS no job x64; GUI SKIPPED pelo filtro de evento.
- Artefato gráfico ID `17146375275`, SHA-256 `3e7682f0567475c9971da870512e753001c36e40f78d114aacfad8eb17e0a2df`; sete arquivos e seis PNGs inspecionados individualmente; evidência em `07_STATE/EVIDENCE/M0007/CI-RUN-166-2026-12-17.md`.
- Critérios: 0/6 PASS; 6 NOT_VERIFIED. AC-03 continua NOT_VERIFIED: Debug está coberto, porém logs/config/export/backups/dumps reais não foram auditados e Persist segue OPEN.
- Limites: GUI em Windows 11 Enterprise ARM64 com aplicação x64 emulada; DPI 96; `ForegroundActivationGranted=False`. Não prova Windows x64 gráfico nativo, Windows 10 22H2, teclado físico ou leitor de tela integral.


### Atualização de produto e CI — 2026-12-17 (DEC-013)

- O responsável de produto aprovou Ollama local como provider inicial da Capri 1.0, com descoberta dinâmica dos modelos instalados, sem modelo global fixo e com escolha/troca explícita do modelo associado ao perfil.
- A decisão foi registrada em DEC-013, OPEN_PRODUCT_DECISIONS.md e DECISION_REGISTER.md. Providers remotos, inferência em nuvem e política de persistência de credenciais para providers autenticados não foram aprovados.
- Run [#312](https://github.com/lmacrifilho-prog/Capri/actions/runs/50156144120), HEAD `849045054c1c3dd3ddb53f20e686f874e36b35ec`, terminou com falha nos dois jobs Windows. Em ambos, 30 testes de Application passaram e 15/16 testes de Desktop passaram. A única falha foi a expectativa obsoleta `Nenhum provider/modelo foi aprovado`, incompatível com a decisão de produto agora aprovada. O smoke gráfico não foi executado e não houve artefato.
- Correção da mensagem/árvore de acessibilidade e do teste correspondente foi aplicada na branch; a validação do novo HEAD ainda é necessária.
- ACs M0007 permanecem NOT_VERIFIED. A decisão de produto remove o bloqueio de decisão, mas não substitui testes de contrato, validação de seleção/troca, auditoria de segurança ou evidência CI.


### Expansão dos contract tests e cancelamento da UI — 2026-12-17

- O adapter Ollama recebeu contract tests de transporte TCP loopback para falhas HTTP (401/403/429/422/503), sanitização do body, JSON inválido, schema de versão inválido, Content-Length truncado, timeout de leitura e cancelamento cooperativo durante leitura.
- A tela de perfis permite cancelar o teste de conexão em curso. O token é compartilhado com o worker; a view mostra “Cancelando teste...” até o adapter retornar. A UI impede testes paralelos.
- Limite explícito: a solicitação cooperativa é observada durante leitura e antes de iniciar I/O; uma chamada síncrona de connect/write não é interrompida no meio e permanece limitada pelo deadline.
- Estas alterações ainda aguardam execução CI no Windows x64 e Windows 11 GUI. AC-04/06 permanecem NOT_VERIFIED até inspeção da evidência do HEAD.


### Falha e correção dos testes GPUI — 2026-12-17

- Run #318 falhou depois de compilar os crates e passar 30/30 testes de Application; os 17 testes Desktop tiveram 15 PASS e 2 FAIL.
- O teste `provider_connection_test_can_be_cancelled_from_profile_row` consultava a árvore de acessibilidade sem ativar o mecanismo de acessibilidade GPUI. O teste agora chama `simulate_accessibility_activation()` antes de renderizar.
- O teste `providers_page_explains_pending_decisions_without_enabling_external_actions` esperava texto visual de filhos dentro de grupos com `aria_label`; a árvore expõe os rótulos/descrições acessíveis dos grupos. As asserções agora verificam DEC-013, o estado sem modelo global fixo e o estado do Credential Manager por seus rótulos acessíveis.
- O novo HEAD precisa repetir a CI em Windows x64 e Windows 11 GUI. O run #318 não produziu capturas; ACs permanecem NOT_VERIFIED.


### Validação #321/#322 e ajuste do estado acessível de cancelamento — 2026-12-17

- O run #322 (PR) executou Rustfmt, Clippy, smoke de toolchain e todos os testes de Application (30/30 PASS). O teste da página vazia de provedores passou após alinhar as asserções com os rótulos/descrições acessíveis.
- Nos testes Desktop/GPUI, 16/17 passaram; a única falha nos dois ambientes Windows foi a asserção sobre o estado de cancelamento: o grupo expunha “Cancelamento solicitado; aguardando o adapter”, enquanto o teste esperava “Cancelando teste...”.
- O rótulo acessível do estado foi alterado para “Cancelando teste; aguardando o adapter alcançar o próximo ponto de verificação” e a asserção agora verifica o prefixo acessível. O texto visual permanece “Cancelando teste...”.
- Run #321 push não inclui smoke gráfico; run #322 PR terminou FAILURE e não produziu captura, pois os testes falharam antes da etapa gráfica. O novo commit precisa de CI completa.


### Evolução do digest e migração — 2026-12-17

- DEC-013 aprovada: Ollama local, modelos dinâmicos, sem modelo global fixo.
- Digest SHA-256 de /api/tags agora percorre domínio, Application, adapter, UI e SQLite. A API entrega 64 hex sem prefixo; o domínio guarda a forma normalizada `sha256:<hex>`.
- Descoberta rejeita alterações do digest ocorridas durante /api/show; teste de conexão revalida a tag antes e depois de /api/show e falha sem evidência diante de divergência.
- SQLite foi atualizado para schema 2 com migração v1→v2, checksums e teste de preservação de perfil legado sem digest.
- Testes de regressão para digest ausente/mutável e migração v1 foram adicionados. A execução CI no HEAD após essas alterações ainda está pendente; os ACs continuam NOT_VERIFIED.


### Atualização validada — CI #50186653669 e revisão individual dos ACs (2026-12-17)

- Repo: lmacrifilho-prog/Capri; branch: `fix/M0007-connect-error-and-profile-lifecycle`; HEAD: `75ee6a50c77060a35b724365d58a777d7e99cfb8`.
- PR #6 permanece Draft, aberta e sem merge. `main` permanece em `215d5e761eddf0e38ccab12f35755905bec025b1`.
- Run [#50186653669](https://github.com/lmacrifilho-prog/Capri/actions/runs/50186653669) terminou SUCCESS nos dois jobs: Windows x64 MSVC/Rust 1.100.1 e Windows 11 Enterprise desktop (aplicação x64 em host ARM64).
- Rustfmt, Clippy com `-D warnings`, testes do workspace e build release passaram. 98/98 testes por ambiente: 33 Application, 17 Desktop/GPUI, 2 Desktop startup, 15 Domain e 31 Infrastructure.
- Novos testes de capability explicitamente ausente e round-trip SQLite dos seis estados Supported/Unsupported/Unknown passaram.
- Ambos os smoke nativos encontraram HWND visível e encerraram o processo com ExitCode 0.
- Artefato Windows 11 ID `17178640636`, SHA-256 `4fd63f6f5625427abf09ec99ae01242ee14ca6c2352fa771f0a593d9bc7ccb8a`; seis PNGs e métricas inspecionados. Captura 1040×759; DPI 96; redimensionamentos 811×592 e 1019×744; `ForegroundActivationGranted=False`.
- Estados desta revisão: AC-01 PASS, AC-04 PASS, AC-05 PASS, AC-06 PASS; AC-02 e AC-03 NOT_VERIFIED.
- AC-01 PASS refere-se a descoberta dinâmica versionada de candidatos Ollama locais, não a certificação universal de modelos.
- AC-02 permanece NOT_VERIFIED porque o smoke gráfico não executou CRUD completo por interação integrada da UI.
- AC-03 permanece NOT_VERIFIED porque logs/config/export/backup/crash dumps não foram auditados ponta a ponta; CREDENTIALW.Persist continua OPEN.
- Relatório: `07_STATE/EVIDENCE/M0007/CI-RUN-50186653669-2026-12-17.md`.
