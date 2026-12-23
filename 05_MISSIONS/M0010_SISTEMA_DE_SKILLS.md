# M0010 — Sistema de Skills

**Fase:** P03  
**Ordem:** 09  
**Estado inicial:** `BLOCKED`  
**Estado atual:** `DONE` — 7/7 critérios PASS; B-009, B-010, B-012 e M0010-R2 PASS; B-011 N/A_APPROVED pela DEC-019. PR #9 mesclada em 2026-12-23 na branch `mission/M0009-controlled-tool-execution`; merge commit `d8e39f2d8d917e51c3e9d94e2aceb7a38fa22c43`. CI final do HEAD documental `4e5e5cf8bb3a5f7f126f15fef89b23872d177870`: 2/2 SUCCESS.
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

- [x] **AC-M0010-01:** Importar/listar Skill não executa conteúdo.
  - Evidência: `07_STATE/EVIDENCE/M0010/AC-M0010-01.md` ou referência equivalente.
  - **Estado validado: PASS** — ver ficha individual e CI #629.
- [x] **AC-M0010-02:** Manifest inválido/incompatível/origem desconhecida é tratado como não confiável.
  - Evidência: `07_STATE/EVIDENCE/M0010/AC-M0010-02.md` ou referência equivalente.
  - **Estado validado: PASS** — ver ficha individual e CI #629.
- [x] **AC-M0010-03:** Permissões são exibidas antes de ativar.
  - Evidência: `07_STATE/EVIDENCE/M0010/AC-M0010-03.md` ou referência equivalente.
  - **Estado validado: PASS** — ver ficha individual e CI #629.
- [x] **AC-M0010-04:** Skills não podem alterar políticas ou secrets.
  - Evidência: `07_STATE/EVIDENCE/M0010/AC-M0010-04.md` ou referência equivalente.
  - **Estado validado: PASS** — ver ficha individual e CI #629.
- [x] **AC-M0010-05:** Atualização que altera capabilities exige nova aprovação.
  - Evidência: `07_STATE/EVIDENCE/M0010/AC-M0010-05.md` ou referência equivalente.
  - **Estado validado: PASS** — ver ficha individual e CI #629.
- [x] **AC-M0010-06:** Revogação impede novas invocações e encerra/limita execução ativa.
  - Evidência: `07_STATE/EVIDENCE/M0010/AC-M0010-06.md` ou referência equivalente.
  - **Estado validado: PASS** — ver ficha individual e CI #629.
- [x] **AC-M0010-07:** Testes negativos cobrem injection/path traversal/script execution.
  - Evidência: `07_STATE/EVIDENCE/M0010/AC-M0010-07.md` ou referência equivalente.
  - **Estado validado: PASS** — ver ficha individual e CI #629.

## 9. Plano de validação

- Validar cada entregável contra critério associado.
- Executar testes pertinentes em ambiente identificado; não substituir teste real por afirmação.
- Cobrir fluxo positivo, negativo, limites, timeout/cancelamento e regressão quando aplicável.
- Registrar comandos exatos, exit code e resumo de saída; sanitizar dados.
- Se o recurso depender de serviço/credencial indisponível, registrar `NOT_VERIFIED` e impacto.

## 10. Riscos e bloqueios específicos

| ID | Risco | Impacto | Mitigação/evidência | Estado |
|---|---|---|---|---|
| M0010-R1 | Conteúdo de Skill não confiável (injection, traversal, scripts) | Alto/Crítico | Manifesto estrito, allowlist, hash e testes negativos AC-01/02/07 na CI #629 | MITIGATED |
| M0010-R2 | Revisão visual de permissões sem captura dedicada | Médio | CI #730 2/2 SUCCESS; artefato #17692207633 inspecionado, painel e ações integralmente visíveis | MITIGATED — VISUAL GATE PASS |
| M0010-R3 | Persistência/importação do catálogo pode falhar na integração Windows | Médio | Teste integrado diretório real→FileSystem reader→SkillService→SQLite→reopen→ImportedInactive, executor 0; CI #713 2/2 SUCCESS no HEAD a5834c3 | MITIGATED — B-009 PASS |
| M0010-R4 | Dependência declarada ausente/revogada | Médio | Exigir dependências ativas e revalidar após aprovação; teste dedicado aprovado | MITIGATED — PRÉ-REQUISITO MANUAL |
| M0010-R5 | Skill tentar alterar policy/secrets ou invocar capability não declarada | Crítico | Campos policy/secrets rejeitados; ToolDispatcher/Policy Engine central e capability exata; AC-04 PASS | MITIGATED |
| M0010-R6 | Executor não cooperar com pedido de cancelamento | Médio/Alto | Revogação bloqueia chamadas novas e sinaliza cancelamento; limite cooperativo documentado; AC-06 PASS | ACCEPTED WITH RESIDUAL RISK |
| M0010-R7 | TOCTOU no leitor: caminho/arquivo pode ser trocado entre validação e File::open | Média | O leitor verifica canonical path/metadata e depois abre por nome; revisão identificou janela concorrente. Não há abertura segura/validação do handle efetivamente aberto | OPEN — BLOQUEIA DONE |

## 11. Relatório de execução

**Atualização em 2026-12-22 (America/Sao_Paulo):** `IN_REVIEW` — 7/7 critérios promovidos a PASS após validação de testes e CI final.

- Repo: `lmacrifilho-prog/Capri`
- Branch: `mission/M0010-skill-system`
- HEAD de código/evidência revalidado: `0fe29228cb22c8afeea56e39edc94126bc5d520c`; CI PR #639 confirmou 2/2 SUCCESS neste HEAD.
- PR #9: [Draft, aberta e não mesclada](https://github.com/lmacrifilho-prog/Capri/pull/9), base `mission/M0009-controlled-tool-execution`.
- Main permanece `4940282a88f95b113654cf379df26d96cdd484f2`; nenhuma PR foi mesclada.
- CI PR #629: [2/2 SUCCESS](https://github.com/lmacrifilho-prog/Capri/actions/runs/51219487550) no commit `9a3ed2e887d7736fc2c02f2b6a84f04a54db1fd7`. Revalidação mais recente: [CI PR #639](https://github.com/lmacrifilho-prog/Capri/actions/runs/51313789402), 2/2 SUCCESS no HEAD `0fe29228cb22c8afeea56e39edc94126bc5d520c`; Windows x64 job `158519516161` e Windows 11 GUI job `158519516773`.
- Windows x64: Rust 1.100.1; Rustfmt, Clippy (`-D warnings`), testes do workspace e build release aprovados; smoke nativo encontrou HWND visível e encerrou processo com exit code 0. Grupos aprovados no log: Application 75; desktop/GPUI 27; binário desktop 2; Domain 30; Infrastructure 59; smoke de toolchain 1.
- Windows 11: build release, ciclo de janela, captura, resize, foco/seleção via Tab/Enter e encerramento limpo passaram. A sessão não concedeu foreground activation; captura feita com PrintWindow no HWND Capri verificado.
- Artefato GUI mais recente: [#17655048264](https://github.com/lmacrifilho-prog/Capri/actions/runs/51313789402/artifacts/17655048264), 7 arquivos, SHA-256 `a4d5cd4281aca2aa18708cc392433fa78a8c4dd9b8dc830baf04935ef271b18f`. Inspeção visual feita: janela Capri renderizada; capturas cobrem visão geral, painel operacional, foco/seleção, Provedores e resize. Nenhuma captura mostra a tela de revisão/ativação de Skill. O teste GPUI da árvore de acessibilidade continua sendo evidência automatizada, não clique ponta a ponta.
- Teste GPUI `skills_activation_review_exposes_capabilities_before_confirmation` passou, verificando capability, risco, permissões e botões Aprovar/Negar. Testes Application verificaram revisão prévia e aprovação de uso único.
- Fichas AC-M0010-01..07: **todas PASS**, atualizadas com testes, resultado e link da CI.
- Limitações: catálogo não persiste; file picker/importação visual não conectado (B-009); dependências precisam estar previamente ativas; cancelamento é cooperativo. B-008 permanece GATED para ferramentas Sensitive/Destructive; nenhum grant foi concedido.
- AC-03 foi promovido a PASS porque o requisito é exibir permissões antes da ativação e a árvore GPUI verifica conteúdo e ações da revisão. Fica registrado que o teste injeta o estado de revisão e não simula clique real ponta a ponta, e o artifact GUI não captura essa tela específica.
- Decisões/CRs: nenhuma baseline ou política foi relaxada; nenhuma permissão/grant foi concedida.

**Próximo passo:** confirmar CI #693/#694, validar B-009 integrado e obter captura dedicada da tela de revisão. Não mesclar PR #9 nem iniciar M0011.

## Atualização operacional em 2026-12-23

- PR #9 permanece Draft, aberta e sem merge; branch `mission/M0010-skill-system`.
- Corrigido o erro de lifetime do teste GPUI e aplicada a formatação exigida por `cargo fmt --check` no commit `2f88a3052c345c06a616133cbd2d0a4de775d2bd`.
- A CI #690 encontrou o erro de lifetime; a #692 confirmou a correção de compilação, mas falhou por uma única divergência de rustfmt. O commit `2f88a305` corrigiu essa formatação.
- CI #693 (push) e #694 (pull_request), no commit `2f88a305`, foram disparadas para revalidar Windows x64 e Windows 11 GUI; resultado ainda pendente nesta atualização.
- B-009: SQLite persistente e seletor GPUI ligados ao leitor limitado de diretório. Testes incluem persistência após reopen e rejeição de versão duplicada; não promover o backlog a PASS até a CI e validação integrada.
- Foram adicionados os testes GPUI `skills_activation_review_and_approval_are_reachable_through_real_ui_clicks` e `skills_activation_review_can_be_denied_through_real_ui_clicks`, que simulam cliques e verificam os estados `Active` e `ImportedInactive`. A evidência CI desses testes ainda depende da conclusão #693/#694.
- Texto obsoleto do estado vazio da tela Skills foi corrigido para indicar o uso do seletor local.
- Captura gráfica dedicada da tela de revisão/ativação ainda pendente. B-008 continua GATED; nenhum grant foi concedido.

## 12. Encerramento
Aplicar DoD. Só alterar estado para `DONE` após todos os AC obrigatórios estarem `PASS` ou `N/A_APPROVED`, entregáveis revisados e riscos críticos resolvidos/aceitos. Se houver critério em aberto, estado permanece `IN_PROGRESS`, `IN_REVIEW` ou `BLOCKED`. Atualizar `07_STATE/PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md`, `BACKLOG.md` e `DECISION_LOG.md` quando aplicável.

## 13. Prompt de execução

> ## Prompt autocontido para executar M0010

Você é o agente de desenvolvimento da Capri. Antes de atuar, leia `README.md`, `AGENTS.md`, `AI_RULES.md`, `QUICK_REFERENCE.md`, `01_GOVERNANCE/OPERATING_CONTRACT.md`, `01_GOVERNANCE/DEFINITION_OF_DONE.md`, `01_GOVERNANCE/SECURITY_RULES.md`, `01_GOVERNANCE/HUMAN_APPROVALS.md`, `01_GOVERNANCE/DECISION_LOG.md`, `02_PRODUCT/PRODUCT_VISION.md`, `02_PRODUCT/V1_SCOPE.md`, `02_PRODUCT/REQUIREMENTS.md`, `03_ARCHITECTURE/ARCHITECTURE_PRINCIPLES.md`, `04_ROADMAP/ROADMAP.md`, `07_STATE/PROJECT_STATE.md`, `07_STATE/MISSION_BOARD.md` e esta missão integralmente.

Confirme repo/branch/commit/working tree e que dependências (M0009) estão `DONE` com evidências. Execute exclusivamente **M0010 — Sistema de Skills**. Objetivo: Criar ciclo de vida seguro para catalogar, inspecionar, aprovar e usar Skills. Resultado esperado: Skill manifest, import inativo, validação, capabilities, ativação/revogação e testes. Siga tarefas, limites e ACs. Não invente estado, APIs, comandos ou resultados. Faça mudanças incrementais e preserve trabalho existente. Para tecnologias mutáveis, consulte a documentação oficial da revisão realmente usada. Não faça merge/publicação/ação sensível sem aprovação humana. Ao terminar, valide cada AC, atualize estado/board/risco/backlog/decisões, preencha este relatório e escreva o próximo prompt em `09_PROMPTS/NEXT_SESSION_PROMPT.md`. Apresente resumo, evidências, testes e limitações. Se bloqueado, pare no limite seguro e registre o próximo passo específico.


## 14. Revisão de implementação e validação ampliada — 2026-12-23

A implementação avançou além da baseline original dos sete ACs:

- B-009: seletor GPUI de diretório, leitor de filesystem restrito a manifesto/Markdown e limites explícitos, catálogo SQLite e persistência em diretório LocalAppData com ACL protegida.
- Reinicialização restaura apenas registros declarativos como `ImportedInactive`; aprovações e grants não são persistidos.
- Teste de integração `selected_directory_import_persists_to_sqlite_and_reopens_inactive` percorre o filesystem reader real, importação Application/Domain, SQLite, reopen e confirmação de inatividade/ausência de execução.
- Testes GPUI `skills_activation_review_and_approval_are_reachable_through_real_ui_clicks` e `skills_activation_review_can_be_denied_through_real_ui_clicks` exercitam botões com cliques simulados, verificam a árvore de acessibilidade e os estados após Aprovar/Negar.
- Testes Windows cobrem reopen do catálogo e ACL privada, além da recusa de diretório com escritor não confiável.

**Estado da revalidação:** o novo teste de integração foi introduzido no commit `6f772640ed3927876ddec1461e27e9c0de40c9a3`. A CI #705 falhou somente em Rustfmt; o commit `0f7c13755f585d65dd13f91e227ecf9104c88d38` aplicou as alterações de formatação. A CI #706 (PR run 51326520922) revalida os dois ambientes Windows. Até seu encerramento 2/2 SUCCESS, as fichas atuais mantêm a evidência PASS histórica, mas não declaram a nova suite aprovada.

**Limite visual:** a árvore de acessibilidade e os cliques GPUI fornecem evidência comportamental da revisão. O artefato gráfico padrão ainda não é uma captura dedicada da tela de revisão. Não afirmar que essa captura existe.

B-008 continua GATED: nenhuma tool Sensitive/Destructive ou grant foi habilitado. PR #9 permanece Draft e não mesclada. M0010 continua IN_REVIEW; nenhuma abertura da M0011 nesta etapa.


## 16. Resultado do gate visual inicial — 2026-12-23

- PR #12 / CI #722 terminou 2/2 SUCCESS no HEAD 02ae8d3032696da9e6b2da232830367eaf2af21b. Windows x64 e Windows 11 compilaram/testaram; o runner Windows 11 também gerou e enviou a captura dedicada.
- Push #721 terminou SUCCESS no job Windows x64 do mesmo HEAD.
- Artefato #17661303594 foi baixado e inspecionado. A imagem 1044×788 mostra a rota Skills, fixture inativa, capability text-metrics v1.0.0, risco ReadOnly e ReadConversation, mas o painel REVISÃO HUMANA OBRIGATÓRIA fica cortado e os botões Aprovar/Negar não aparecem.
- Portanto, CI técnica da PR #12 PASS, mas o gate de evidência visual NÃO PASSOU. Correção solicitada: painel no topo/rolagem determinística e preparação fail-closed da fixture; nova captura e inspeção são obrigatórias.
- M0010 permanece IN_REVIEW; B-009 RESOLVED/PASS; M0010-R2 continua IN_REVIEW. Não mesclar PRs nem iniciar M0011.
## 17. Gate visual da revisão de Skill — PASS (2026-12-23)

- PR #12 commit validado: `cb7ef1735f07674adc99c7ede5d036feb6f71a2f`.
- CI [#730](https://github.com/lmacrifilho-prog/Capri/actions/runs/51403566030): **2/2 SUCCESS** — Windows x64 e Windows 11 Enterprise GUI.
- Artefato [#17692207633](https://github.com/lmacrifilho-prog/Capri/actions/runs/51403566030/artifacts/17692207633) baixado e inspecionado. Captura `capri-skills-review-windows11-arm64.png`, 1044×788 px, SHA-256 `e50c307b91e325ccffa5afa466c4731060accef280d1464fa8e41ff9c43a6418`.
- A imagem mostra a revisão completa, incluindo identidade/metadados, hash, capability `text-metrics v1.0.0`, risco `ReadOnly`, permissão `ReadConversation` e os dois botões **Aprovar ativação** e **Negar**, integralmente visíveis.
- A mudança de layout coloca o painel de revisão antes da política e do catálogo; não depende da janela alcançar 1600×1000.
- **M0010-R2: MITIGATED — VISUAL GATE PASS.** Evidência detalhada: `07_STATE/EVIDENCE/M0010/CI-RUN-51403566030-2026-12-23.md`.
- Segurança: fixture permaneceu `ImportedInactive`; nenhum botão de decisão foi acionado; nenhum grant foi criado nem executor chamado. B-008 continua GATED.
- Limitação observada: o runner não concedeu foreground activation; a captura foi feita por PrintWindow no HWND Capri validado.
- M0010 permanece `IN_REVIEW` até revisão final do DoD e sincronização dos entregáveis. PR #9 e PR #12 continuam Draft e sem merge. Não iniciar M0011.


## 18. Revisão final do Definition of Done — 2026-12-23

**Resultado: M0010 permanece IN_REVIEW; DoD não satisfeito.**

| Área | Resultado | Evidência / limitação |
|---|---|---|
| Requisitos e escopo | PASS | ACs 01–07 têm PASS histórico; objetivo e limites estão documentados. |
| Implementação/arquitetura | PASS COM RISCO | Camadas Domain/Application/Infrastructure/GPUI separadas; M0010-R7 TOCTOU ainda não mitigado. |
| Estado/permissões | PASS COM LIMITES | Aprovação única e vinculada à revisão; restart restaura ImportedInactive; cancelamento cooperativo; B-008 GATED. |
| Testes | PASS HISTÓRICO; REVALIDAÇÃO INTEGRADA PENDENTE | CI #713 2/2 validou B-009; CI #716 2/2 validou guarda geométrica na PR #10; CI #730 2/2 validou captura na PR #12. Mudanças integradas em d35764d; CI #733 push ainda executa x64 e ignora Win11. Falta CI PR 2/2 no HEAD integrado. |
| Formatação/lint/build | PASS HISTÓRICO; REVALIDAÇÃO INTEGRADA PENDENTE | Rust 1.100.1, fmt, Clippy -D warnings, workspace tests e release build passaram nas CIs anteriores; revalidar combinação integrada em CI PR. |
| Teste visual | PASS SUPLEMENTAR | Artefato #17692207633 inspecionado; PNG 1044×788 mostra painel e botões completos. PrintWindow no HWND Capri; foreground activation não foi concedida. |
| Diff/PR | PARCIAL | PR #9 tem 39 arquivos após integração; patches revisados, sem review formal nem thread inline. Descrição da PR precisa ser atualizada. |
| Dependências/licenças | PASS COM LIMITAÇÃO | serde_json 1.0.157 e sha2 0.11.3 pinados/Cargo.lock, MIT OR Apache-2.0; cargo audit/SBOM não executados. |
| Riscos conhecidos | BLOCKED | M0010-R7 TOCTOU permanece OPEN e sem mitigação/aceitação formal. |

### M0010-R7 — TOCTOU no leitor de diretórios

`crates/capri-infrastructure/src/skill_package_directory_reader.rs` verifica tipo/canonicalização/metadata e depois abre o caminho por nome com `File::open(path)`. Um processo que controle a pasta selecionada poderia, em princípio, trocar o arquivo entre validação e abertura. A exploração não foi demonstrada, mas a janela concorrente é plausível e não está mitigada. Exigir abertura sem seguir symlinks/reparse points e validação de tipo/identidade/localização do objeto efetivamente aberto pelo handle, além de regressões para substituição concorrente, symlink/reparse point e escape da raiz.

### Divergência de privacidade

A API GitHub retornou `private=false`, `visibility=public` para Capri, enquanto DEC-004/playbook registram repositório privado. Nenhuma alteração de visibilidade foi feita; confirmar intenção com o responsável.

### Governança

- Main observada: `4940282a88f95b113654cf379df26d96cdd484f2`, sem alterações nesta sessão.
- Branch M0010 HEAD: `d35764db7df9d098eccaf7d7222caaf89e03b39f`.
- CI #733 / run `51409638483`: push em execução no Windows x64; job Windows 11 ignorado por evento push.
- PR #9 Draft/aberta/sem merge; PR #10/#12 Draft; B-008 GATED; M0011 não iniciada.
- Working tree local do usuário: NOT_VERIFIED.

**Decisão:** não marcar DONE até R7 ser mitigado ou receber aceitação formal, CI PR 2/2 SUCCESS no HEAD integrado e reconciliação final das evidências/PR.

## 19. Revalidação final dos gates técnicos — CI PR #760 (2026-12-23)

- Run [CI PR #760 / 51419749656](https://github.com/lmacrifilho-prog/Capri/actions/runs/51419749656): **2/2 SUCCESS** — Windows x64 MSVC e Windows 11 Enterprise GUI (ARM64 host, target x64).
- HEAD documental validado: 56d8fdd7fc9b42dcb5f43c2ce4435a5f805d7972; código de hardening: e133c7bf1853bab805dcabf31c56480f75b2e7e2.
- Em ambos os targets passaram Rustfmt, Clippy workspace -D warnings, testes --all-targets --locked e Release build --locked. Contagens em cada target: Application 78, Desktop/GPUI 28, Startup 2, Domain 30, Infrastructure 67 e integração skill_catalog_import 1.
- Os testes `reader_bounds_directory_enumeration_before_collecting_all_entries` e `reader_rejects_windows_reparse_points` passaram em Windows 11 e x64. O fixture Windows foi corrigido no commit e133c7b para criar junction com PowerShell `New-Item -ItemType Junction`; nenhuma cobertura foi removida/ignorada.
- **AC-M0010-01..07: PASS revalidado.** Fichas individuais sincronizadas em `07_STATE/EVIDENCE/M0010/AC-M0010-01.md` a `AC-M0010-07.md`.
- **B-009: RESOLVED / PASS.** Importação real → reader → SQLite → reopen → ImportedInactive, executor zero.
- **B-010 / M0010-R7: RESOLVED / PASS.** Traversal por handles, no-follow, validação do handle efetivo, leitura pelo mesmo handle e limite de enumeração antes de alocar.
- **M0010-R2: MITIGATED — VISUAL GATE PASS.** Artefato [#17701510294](https://github.com/lmacrifilho-prog/Capri/actions/runs/51419749656/artifacts/17701510294) inspecionado; PNG 1044×788 mostra o painel de revisão, capability, risco, permissão e ambos os botões completos. SHA-256 `e50c307b91e325ccffa5afa466c4731060accef280d1464fa8e41ff9c43a6418`. Fixture ImportedInactive; sem decisão, grant ou execução.
- Evidência consolidada: `07_STATE/EVIDENCE/M0010/CI-RUN-51419749656-2026-12-23.md`.

### Pendência administrativa autorizada

- B-011/R-011: o usuário autorizou explicitamente tornar o repositório privado, conforme DEC-004. A API ainda retorna `private=false` / `visibility=public`. O conector GitHub disponível não expõe a operação administrativa para alterar essa configuração; a autorização foi registrada como **AUTHORIZED — ACTION PENDING**. É necessário aplicar a mudança em Settings → General → Danger Zone → Change repository visibility e verificar `private=true` via API.
- PR #9 continua Draft, aberta e sem merge; revisão formal/decisão de prontidão ainda pendente.
- B-008 permanece GATED, sem qualquer grant Sensitive/Destructive.
- Main permanece inalterada em `4940282a88f95b113654cf379df26d96cdd484f2`.

**Resultado:** todos os gates técnicos da M0010 estão PASS; a missão global permanece **IN_REVIEW** até a visibilidade privada ser aplicada/verificada e o PR receber revisão formal. Não fazer merge nem iniciar M0011 nesta etapa.


## 20. Atualização vigente — DEC-019, revisão adicional e validação B-012 (2026-12-23)

### Decisão de visibilidade

- DEC-019 supersede exclusivamente a exigência de repositório privado da DEC-004 para o repositório Capri. O responsável aceita que o repositório permaneça público.
- B-011 passa a `N/A_APPROVED`; R-011 fica `CLOSED — NO LONGER APPLICABLE`. Não alterar visibilidade nem tratar esse ponto como gate.

### Defeito adicional encontrado na revisão do código

- `SkillId::new` aceita identificadores ASCII com até 96 caracteres, enquanto o schema SQLite v1 e a validação de `store_package` impunham 64. Um pacote Domain-válido poderia falhar ao persistir.
- B-012/M0010-R8 foi criado para rastrear essa divergência.
- Commit `62c20d0aa83f6b32156d4897d43e9cbbd766f29e`: introduz migração SQLite v2 que expande a constraint para 96 caracteres; mantém o SQL/checksum da migração v1 intactos; cria tabela v2, copia os registros existentes, substitui a tabela dentro da transação e registra checksum v2.
- Teste `legacy_v1_catalog_migrates_without_data_loss_and_accepts_domain_maximum_id` começa com um catálogo v1 existente, verifica preservação do pacote legado e armazena um ID de 96 caracteres após a migração.
- CI push #51425747105 e PR #51425758599 foram disparadas no commit de correção. Resultado ainda pendente no momento deste registro; B-012 permanece `IMPLEMENTED — CI PENDING` até 2/2 SUCCESS.

### Estado e limites

- AC-M0010-01..07: PASS revalidado pela CI PR #760 / run 51419749656 (2/2).
- B-009: RESOLVED / PASS. B-010/M0010-R7: RESOLVED / PASS. M0010-R2: VISUAL GATE PASS.
- PR #9 continua Draft, aberta e não mesclada; não existe review externa/independente registrada. Esta sessão não cria aprovação formal em nome do responsável.
- `cargo audit` e SBOM pertencem ao gate M0017 e não são declarados executados nesta missão.
- B-008 permanece GATED; nenhum grant Sensitive/Destructive foi criado; nenhuma tool sensível foi habilitada.
- `main` permanece inalterada. Não mesclar PR #9 nem iniciar M0011 neste estágio.

**Estado vigente:** `IN_REVIEW` até a CI de B-012 terminar e a revisão formal do PR #9 ser realizada.


## 21. Resultado da CI final B-012 e consolidação M0010 (2026-12-23)

- CI pull_request #51429298118 e push #51429280224 concluíram SUCCESS no HEAD `8ff51caf297c1dd12580e220d85225abfbebd47d`; PR CI **2/2 SUCCESS** em Windows x64 MSVC e Windows 11 Enterprise (host ARM64, target x64).
- Rustfmt, Clippy `-D warnings`, testes workspace `--all-targets --locked` e Release build passaram nos dois ambientes.
- Por target: Application 78/78; Desktop/GPUI 28/28; Startup 2/2; Domain 30/30; Infrastructure 71/71; skill_catalog_import 1/1. Smoke toolchain 1/1; integração real Ollama no x64 passou; ciclo de vida/captura/DPI/teclado/fechamento da janela no Windows 11 passou.
- B-012/M0010-R8: **RESOLVED / PASS**. Migrações SQLite V1 e V2 preservadas; V3 amplia `files_json` para 1 MiB; SHA-256 dos SQLs V1/V2/V3 conferido em runtime. Passaram `migration_checksums_match_their_sql_definitions`, `legacy_v1_catalog_migrates_without_data_loss_and_accepts_domain_maximum_id`, `legacy_v2_catalog_migrates_to_v3_without_data_loss` e `escaped_markdown_content_round_trips_within_bounded_storage_limit`.
- AC-M0010-01..07: 7/7 PASS revalidados no mesmo HEAD. B-009, B-010/M0010-R7 e M0010-R2 permanecem PASS.
- Artefato #17704905129 inspecionado. PNG de revisão 1044×788, DPI 96, SHA-256 `e50c307b91e325ccffa5afa466c4731060accef280d1464fa8e41ff9c43a6418`; painel, capability, risco, permissão e botões Aprovar/Negar completos. Fixture inativa; captura sem decisão, grant ou execução.
- Evidência: `07_STATE/EVIDENCE/M0010/CI-RUN-51429298118-2026-12-23.md`.
- DEC-019 mantém visibilidade pública aceita; B-011 N/A_APPROVED e R-011 CLOSED. B-008 permanece GATED, sem grants Sensitive/Destructive. `cargo audit`/SBOM permanecem atribuídos a M0017.
- PR #9 segue Draft, aberta e sem merge, ainda sem revisão formal independente. Main permanece `4940282a88f95b113654cf379df26d96cdd484f2`. Não converter para Ready, não mesclar e não iniciar M0011 sem decisão formal.

**Estado vigente:** `IN_REVIEW` apenas aguardando revisão/decisão formal da PR #9; todos os gates técnicos e critérios de aceitação estão PASS.


## Encerramento formal — 2026-12-23

- Aprovação de merge recebida do responsável.
- PR #9 (M0010) mesclada com método merge no destino `mission/M0009-controlled-tool-execution`.
- Merge commit: `d8e39f2d8d917e51c3e9d94e2aceb7a38fa22c43`.
- PR #9 fechada como merged; a branch `main` não foi alterada.
- Resultado: M0010 `DONE`, 100%, AC-M0010-01..07 = 7/7 PASS; B-009/B-010/B-012/M0010-R2 PASS; B-011 N/A_APPROVED.
- Risco residual: cancelamento dos executores permanece cooperativo; B-008 continua GATED; `cargo audit` e SBOM seguem para M0017.
