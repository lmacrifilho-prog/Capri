# Quadro de missões — Capri

**Atualizado:** 2026-12-24  
**Main:** `4940282a88f95b113654cf379df26d96cdd484f2` (inalterada). **Branch M0008:** `mission/M0008-conversation-context-history`. **Branch M0009:** `mission/M0009-controlled-tool-execution` (inclui M0010 pelo merge commit `d8e39f2d8d917e51c3e9d94e2aceb7a38fa22c43`). **Branch M0010:** `mission/M0010-skill-system`. **Branch M0011:** `mission/M0011-agent-orchestration`. **Branch ativa M0013:** `mission/M0013-computer-use-read-only-isolated`.  
**PR #7 (M0008):** Draft, aberta e não mesclada. **PR #8 (M0009):** Draft, empilhada sobre a branch M0008 e não mesclada. **PR #9 (M0010):** merged em M0009. **PR #13 (M0011):** Draft, aberta, base M0009.

| ID | Fase | Estado | Progresso | Dependência |
|---|---|---|---:|---|
| M0001 | P00 | DONE | 100% (6/6) | — |
| M0002 | P00 | DONE | 100% (7/7) | M0001 |
| M0003 | P00 | DONE | 100% (7/7 documental) | M0002 |
| M0004 | P01 | DONE | 100% (6/6) | M0003 |
| M0005 | P01 | DONE | 100% (6/6 PASS) | M0004 |
| M0006 | P02 | DONE | 100% (6/6 PASS) | M0005 |
| M0007 | P02 | DONE | 100% (6/6 PASS) | M0005, M0003 |
| **M0008** | P02 | **DONE** | **100% (7/7 AC PASS)** | M0006, M0007 |
| **M0009** | **P03** | **DONE** | **100% (7/7 AC PASS)** | M0003, M0008 — DONE por evidência |
| **M0010** | **P03** | **DONE** | **100% (7/7 AC PASS; B-009..B-012 e R2 PASS; PR #9 merged)** | M0009 — DONE por evidência |
| **M0011** | **P03** | **IN_REVIEW** | **100% técnico; 7/7 AC PASS; CI #1220 2/2 SUCCESS; 286/286 testes por target; captura Windows 11 inspecionada** | M0009, M0010 — DONE por evidência e integração em branch |
| **M0013** | **P04** | **IN_PROGRESS** | **0/6 AC PASS; enumeração/revalidação inicial; UIA e captura pendentes** | M0003, M0004, M0009 — DONE por evidência |

## M0008 — critérios

- AC-01 PASS — Application/adapter/SQLite e smoke real Ollama em runner Windows.
- AC-02 PASS — ordem, reopen e recuperação de stream.
- AC-03 PASS — estados Streaming/Completed/Cancelled/Failed.
- AC-04 PASS — ContextSnapshot, orçamento conservador, truncamento e painel acessível.
- AC-05 PASS — parcial cancelado permanece Cancelled.
- AC-06 PASS — falha parcial Failed e I/O em background.
- AC-07 PASS — DEC-017, exclusão confirmada, cascade, bloqueio Streaming, rollback e política de anexos.

Fichas: `07_STATE/EVIDENCE/M0008/AC-M0008-01.md` a `AC-M0008-07.md`. Renomeação: `FEATURE-M0008-CONVERSATION-RENAME.md`. Riscos: `RISK-M0008-R2-R3-R4.md`.

## CI

[CI #50397034238](https://github.com/lmacrifilho-prog/Capri/actions/runs/50397034238) — 2/2 SUCCESS, commit `7a8ea66f0666d5a64cf4e0cc8857776fd4d146d0`.
- Windows x64 job `155489637026`: 150 testes de workspace; smoke real Ollama; fmt, Clippy e build release.
- Windows 11 job `155489637597`: testes/build, ciclo de janela, resize/DPI/focus e captura.
- [Artefato GUI](https://github.com/lmacrifilho-prog/Capri/actions/runs/50397034238/artifacts/17272580938). Relatório: `CI-RUN-50397034238-2026-12-18.md`.

## Decisões e riscos

- B-002 RESOLVED — DEC-017 e implementação AC-07 validadas.
- B-007 RESOLVED — DEC-018.
- M0008-R2 MITIGATED — Ollama oficial e inferência real em runner; instalação pessoal não verificada.
- M0008-R3 MITIGATED — orçamento/truncamento UTF-8 conservador; tokenizer específico não implementado.
- M0008-R4 MITIGATED — teste automatizado GPUI de digitação/atalho; UAT manual com perfil pessoal ainda pré-release.
- M0008-R5 MITIGATED — rollback injetado passou; disk-full/power-loss real e latência permanecem pré-release.
- M0008-R6 ACCEPTED WITH RESIDUAL RISK — DEC-017.

M0008 concluída na branch. PR #7 continua Draft; `main` permanece na base acima. Working tree local não observada. Não iniciar M0009 sem autorização/instrução explícita.


## M0009 — atualização 2026-12-22

- Estado: IN_PROGRESS. Implementação substancial; verificação de aceitação 0/7 PASS até a CI final.
- Branch: mission/M0009-controlled-tool-execution; último commit de código 618f277dc733672e04b84eea8ec855709c0bc732. Commits subsequentes são apenas evidências/documentação.
- CI #564: https://github.com/lmacrifilho-prog/Capri/actions/runs/51147020392 — HEAD de código 618f277; última consulta IN_PROGRESS. Windows x64 e Windows 11 ainda em validação/build; captura pendente.
- Corrigidos os problemas de Rustfmt encontrados nas runs #558/#559/#562. Ainda não existe confirmação de CI 2/2 SUCCESS.
- Implementados contratos, registry, policy deny-by-default, approval ledger single-use, ToolApprovalPort, dispatcher, timeout/cancelamento/limites, executor read-only, audit SQLite persistente e composição no bootstrap Windows.
- Testes de audit cobrem arquivo SQLite, reopen e metadados permitidos; testes do runtime verificam despacho apenas quando dispatcher composto.
- Aprovação visual GPUI não está integrada. O bootstrap não concede permissões; tools sensíveis permanecem indisponíveis até existir broker/modal e grants explícitos.
- Fichas AC-M0009-01.md a AC-M0009-07.md criadas; todas NOT_VERIFIED até concluir CI e revisar artefato.
- PR #8 Draft sobre a branch M0008; PR #7 Draft. Nenhuma mesclada. Main continua 4940282a88f95b113654cf379df26d96cdd484f2.


## M0009 — encerramento 2026-12-22

- **DONE — 100%, 7/7 AC PASS.**
- Commit de código validado: `3fb53d902140a59190c96f5c94623e25872fff2a`.
- CI #567: https://github.com/lmacrifilho-prog/Capri/actions/runs/51148576612 — dois jobs SUCCESS, Windows x64 e Windows 11 Enterprise GUI.
- 180 testes workspace aprovados por job, Clippy/Rustfmt/build release passaram; integração real Ollama e GUI smoke passaram.
- Captura inspecionada no artefato #17586491309. Ressalva: foreground activation não foi concedida pelo runner, captura por PrintWindow no HWND validado.
- Fichas individuais AC-M0009-01..07: PASS.
- B-008 permanece GATED: broker/modal GPUI humano precisa existir antes de conceder grants ou ativar tool Sensitive/Destructive.
- PR #8 segue Draft sobre M0008, PR #7 segue Draft; main inalterada.


## M0010 — validação após CI #629 (2026-12-22)

- **IN_REVIEW — 7/7 AC PASS** no HEAD de código `9a3ed2e887d7736fc2c02f2b6a84f04a54db1fd7`.
- [CI PR #629](https://github.com/lmacrifilho-prog/Capri/actions/runs/51219487550): Windows x64 e Windows 11 Enterprise GUI, 2/2 SUCCESS; [artefato GUI #17616425367](https://github.com/lmacrifilho-prog/Capri/actions/runs/51219487550/artifacts/17616425367).
- Testes-chave aprovados: importação inativa sem execução; schema/origem/campos desconhecidos fail-closed; revisão GPUI com risk/permissions e ações Aprovar/Negar; mudança de capabilities com nova aprovação; revogação/cancelamento cooperativo; injection/path traversal/scripts.
- Fichas: `07_STATE/EVIDENCE/M0010/AC-M0010-01.md` a `AC-M0010-07.md`, todas PASS; relatório consolidado `CI-RUN-51219487550-2026-12-22.md`.
- Atualização 2026-12-23: B-009 passou a ter SQLite persistente, recuperação sempre inativa e seletor GPUI ligado ao leitor limitado. Testes de tela simulam clique em Revisar/Aprovar/Negar. CI #693/#694 no HEAD `2f88a305` pendente; captura dedicada da tela de revisão ainda não obtida. Dependências permanecem pré-ativas; cancelamento é cooperativo.
- B-008 segue GATED; nenhuma tool Sensitive/Destructive nem grant foi habilitado. PR #9 permanece Draft e não mesclada. Main inalterada.
- Próxima etapa: revisão final da missão e captura/teste interativo específico da tela de revisão antes do fechamento formal. Não iniciar M0011.


## M0010 — atualização da revisão técnica (2026-12-23)

- HEAD da branch: `0f7c13755f585d65dd13f91e227ecf9104c88d38`; PR #9 Draft e não mesclada.
- Os sete ACs têm PASS na baseline anterior (#629/#639), mas a revalidação da implementação ampliada está pendente na [CI #706](https://github.com/lmacrifilho-prog/Capri/actions/runs/51326520922).
- B-009 foi implementado: diretório de importação via GPUI, leitor limitado, SQLite, ACL privada, teste de reopen/ACL e teste end-to-end de importação real para SQLite com restauração inativa.
- Testes GPUI de aprovação e negação agora clicam nos controles, verificam a árvore de acessibilidade e conferem os estados finais; CI #706 precisa confirmá-los.
- CI #705 falhou somente em Rustfmt no teste end-to-end recém-adicionado. O commit `0f7c137` aplicou a formatação solicitada; a CI #706 é a primeira revalidação da versão formatada.
- R2 permanece em revisão até CI #706. A captura gráfica dedicada da revisão não existe; a evidência funcional é fornecida pela árvore de acessibilidade e pelos cliques GPUI.
- B-008 continua GATED. M0010 continua IN_REVIEW; não iniciar M0011 nem mesclar PR #9.


## M0010 — atualização dos gates (2026-12-23)

- M0010 permanece IN_REVIEW, 7/7 AC funcionais PASS; DoD de evidência visual ainda não fechado.
- B-009 RESOLVED/PASS no HEAD a5834c3. Teste integrado diretório→SQLite→reopen→ImportedInactive com executor zero. CI push #712 x64 SUCCESS e PR #713 2/2 SUCCESS.
- Testes de clique GPUI passaram nos dois runners em #713. PR #10 / CI #716 2/2 SUCCESS com validação de viewport do botão Negar.
- Artefato genérico #17661142939 inspecionado; não mostra a tela de revisão.
- PR #12 gerou artefato #17661303594; painel REVISÃO HUMANA OBRIGATÓRIA e botões Aprovar/Negar estão cortados. Gate visual continua aberto.
- PR #9/#10/#12 Draft e sem merge; PR #11 encerrada como duplicata. Main inalterada. B-008 GATED. Não iniciar M0011.


## M0010 — resultado do gate PR #12 (2026-12-23)

- CI #722: 2/2 SUCCESS no Windows x64 e Windows 11 GUI; push #721 também SUCCESS.
- Artefato #17661303594 gerado e inspecionado, mas o painel de revisão e os botões Aprovar/Negar estão cortados. O gate visual permanece aberto.
- M0010 IN_REVIEW; B-009 PASS; R2 pendente de nova captura completa. B-008 GATED; nenhuma PR mesclada.
## M0010 — gate visual concluído (2026-12-23)

- PR #12 commit `cb7ef1735f07674adc99c7ede5d036feb6f71a2f`; CI #730 **2/2 SUCCESS** nos runners Windows x64 e Windows 11.
- Artefato #17692207633 inspecionado: captura dedicada 1044×788 mostra o painel completo e os botões Aprovar ativação/Negar sem corte.
- M0010-R2: **MITIGATED — VISUAL GATE PASS**. Evidência detalhada em `07_STATE/EVIDENCE/M0010/CI-RUN-51403566030-2026-12-23.md`.
- M0010 continua **IN_REVIEW** para revisão final do DoD. B-009 PASS; B-008 GATED. PR #9/#12 permanecem Draft e sem merge. Não iniciar M0011.


## M0010 — revisão final do DoD (2026-12-23)

- Estado **IN_REVIEW**, não DONE. ACs 01–07 têm PASS histórico; B-009 PASS; gate visual R2 PASS pela CI #730/artefato #17692207633.
- Captura dedicada e guarda geométrica do botão Negar integradas na branch M0010 em `d35764d`; a documentação de risco/DoD foi atualizada em `6ff0b48`.
- CI #733 push, run `51409638483`, estava em execução em Windows x64; job Win11 foi ignorado por evento push. Falta CI PR 2/2 no HEAD integrado.
- M0010-R7 TOCTOU permanece OPEN e bloqueia DONE. B-010 criado; R-011/B-011 registra divergência de visibilidade (API retorna public, decisão documental privada).
- PR #9 Draft/aberta/sem merge; PR #10/#12 Draft; B-008 GATED; main inalterada; M0011 não iniciada.


## M0010 — atualização após hardening do leitor (2026-12-23)

- Código submetido à revalidação: 4f0ab5062309caa0a994d63fcf09ed481bc1ff18.
- M0010-R7/B-010: mitigação implementada por abertura relativa a handles, no-follow e validação do handle real; regressões Unix/Windows para symlink/reparse, troca concorrente, FIFO e handle retido.
- Hardening adicional limita a própria enumeração a MAX_IMPORT_ENTRIES, antes de acumular nomes; teste novo cobre diretório acima do limite.
- CI PR #752 / run 51418597310: Windows x64 e Windows 11 ainda em execução na última consulta; ainda não promover B-010 a PASS.
- Correção Clippy drop_non_drop feita em commit anterior; CI #748 foi cancelada por commit posterior e não conta como validação.
- B-009 e M0010-R2 mantêm as evidências históricas PASS (#713 e #730); revalidar no HEAD atual.
- B-008 permanece GATED; R-011/B-011 exige decisão humana sobre visibilidade. Main inalterada; PR #9 Draft, sem merge. M0011 não iniciada.


## M0010 — correção do fixture de junction e nova CI (2026-12-23)

- A CI PR #752 / run 51418597310 validou boa parte da suíte em Windows 11: Application 78/78, Desktop/GPUI 28/28, startup 2/2, Domain 30/30 e Infrastructure 66/67. O teste novo de limite de enumeração passou.
- A falha restante era no fixture Windows de junction criado por cmd /C mklink (erro de sintaxe), não numa falha demonstrada do leitor. O job x64 foi cancelado; não tratar #752 como sucesso.
- Commit e133c7bf1853bab805dcabf31c56480f75b2e7e2 substituiu a criação via cmd por PowerShell New-Item -ItemType Junction com paths via variáveis de ambiente; stdout/stderr aparecem em caso de falha.
- CI PR #759 / run 51419525858 revalida o novo commit em Windows x64 e Windows 11. Última consulta: pending, sem jobs/artifacts retornados.
- M0010 permanece IN_REVIEW. B-010 ainda aguarda 2/2 CI e inspeção de artefato. B-008 GATED; R-011/B-011 decisão humana pendente; PR #9 Draft/sem merge; main inalterada; M0011 não iniciada.


## M0010 — fechamento dos gates técnicos (2026-12-23)

- CI PR #760 / run 51419749656: **2/2 SUCCESS** em Windows x64 MSVC e Windows 11 Enterprise (ARM64 host / x64 target).
- Em cada target passaram: Application 78, Desktop/GPUI 28, Startup 2, Domain 30, Infrastructure 67 e skill_catalog_import 1. Rustfmt, Clippy -D warnings, testes workspace --all-targets --locked e Release build --locked PASS.
- **AC-M0010-01..07: PASS revalidado** no run #760; fichas individuais atualizadas.
- **B-009: RESOLVED / PASS** — importação diretório real, persistência SQLite, reopen ImportedInactive, executor 0.
- **B-010 / M0010-R7: RESOLVED / PASS** — handle-relative, no-follow, validação do handle, limites antes de alocar; regressões reparse/symlink e limite passaram em ambos os targets.
- **M0010-R2: VISUAL GATE PASS** — artefato #17701510294 baixado/inspecionado; screenshot 1044×788 apresenta painel e Aprovar/Negar completos. SHA-256 e50c307b91e325ccffa5afa466c4731060accef280d1464fa8e41ff9c43a6418.
- Evidência: 07_STATE/EVIDENCE/M0010/CI-RUN-51419749656-2026-12-23.md e FINAL-DOD-REVIEW-2026-12-23.md.
- **B-011 / R-011:** usuário autorizou tornar Capri privado conforme DEC-004; API ainda retorna public e o conector não fornece operação para alterar visibilidade. Ação autorizada, não executada; validar private=true após mudança em Settings.
- PR #9 segue Draft/aberta/sem merge; revisão formal ainda pendente. B-008 GATED, nenhum grant Sensitive/Destructive. Main inalterada. M0010 global IN_REVIEW; M0011 não iniciada.


## M0010 — atualização vigente após revisão adicional (2026-12-23)

- DEC-019 aceita a visibilidade pública; B-011 = N/A_APPROVED; R-011 = CLOSED. Não é necessário alterar a configuração do repositório.
- AC-M0010-01..07 permanecem PASS pela CI PR #760 / run 51419749656, 2/2 SUCCESS. B-009 PASS; B-010/M0010-R7 PASS; gate visual M0010-R2 PASS.
- Revisão estática da PR #9 identificou descompasso de limite: `SkillId` aceita 96 caracteres, mas SQLite v1 limitava a 64. A correção B-012/M0010-R8 está no commit `62c20d0aa83f6b32156d4897d43e9cbbd766f29e`, com migração v2 preservando dados v1 e teste para ID máximo de 96 caracteres.
- CI pull_request #51425758599 e push #51425747105 no commit de correção: pendentes neste registro. Manter M0010 IN_REVIEW até a CI PR 2/2.
- PR #9 continua Draft/aberta/sem merge; revisão formal independente ainda pendente. `main` inalterada.
- B-008 segue GATED. `cargo audit`/SBOM seguem no gate M0017; não declarar PASS aqui. Não iniciar M0011 nesta etapa.


## M0010 — resultado final da CI B-012 (2026-12-23)

- CI PR #51429298118: **2/2 SUCCESS** em Windows x64 MSVC e Windows 11 Enterprise desktop; push #51429280224 também SUCCESS.
- Application 78/78; Desktop/GPUI 28/28; Startup 2/2; Domain 30/30; Infrastructure 71/71; skill_catalog_import 1/1 em cada target. Rustfmt, Clippy, workspace tests e Release build passaram.
- B-012/M0010-R8 **RESOLVED / PASS**: V1/V2 imutáveis, V3 amplia JSON para 1 MiB, checksums runtime e regressões migration/round-trip aprovadas.
- B-009, B-010, M0010-R2 e AC-M0010-01..07 permanecem PASS, agora revalidados no HEAD `8ff51caf297c1dd12580e220d85225abfbebd47d`.
- Artefato #17704905129 inspecionado: painel e botões completos; fixture inativa. ZIP SHA-256 `d806047f811be8ae8e87d26d69e0a88ed8d59cc08d479b932b8b4f87e7217465`; PNG SHA-256 `e50c307b91e325ccffa5afa466c4731060accef280d1464fa8e41ff9c43a6418`.
- DEC-019 encerra B-011/R-011. PR #9 segue Draft, aberta e sem merge; review formal independente não registrada. Main inalterada; B-008 GATED; M0011 não iniciada.
- Evidência consolidada: `07_STATE/EVIDENCE/M0010/CI-RUN-51429298118-2026-12-23.md`.


## M0010 — encerramento 2026-12-23

- **DONE — 100%, 7/7 AC PASS.**
- PR #9 mesclada na branch `mission/M0009-controlled-tool-execution`; merge commit `d8e39f2d8d917e51c3e9d94e2aceb7a38fa22c43`.
- CI final antes do merge: #51433059000, 2/2 SUCCESS (Windows x64 + Windows 11 GUI).
- Main permanece inalterada.

## M0011 — início 2026-12-23

- **IN_PROGRESS** na branch `mission/M0011-agent-orchestration`.
- PR #13 Draft, base `mission/M0009-controlled-tool-execution`.
- Primeiro incremento Domain/Application submetido à CI; o primeiro run push #51442832476 falhou em Rustfmt, e correções foram aplicadas. Resultado da revalidação do HEAD corrigido permanece pendente.
- AC-M0011-01..07: **0/7 PASS, 7 NOT_VERIFIED** até CI e evidências.

## M0011 — incremento consolidado 2026-12-23

- Branch: `mission/M0011-agent-orchestration`; PR #13 Draft; base `mission/M0009-controlled-tool-execution` em merge base `d8e39f2d8d917e51c3e9d94e2aceb7a38fa22c43`.
- Implementado: Domain TaskGraph/DAG/budgets/state/resume; Application TaskScheduler/OrchestrationSession/delegation/gateway/approval lifecycle/cancelamento e audit journal; Infrastructure SQLite checkpoint e SQLite audit trail.
- Testes adicionados para grafos, budgets, permissões, cancelamento, deadline, falha parcial, approval decision, replay seguro, checkpoint, auditoria por eventos, persistência após reopen e sessão completa nos dois bancos SQLite.
- Evidências individuais criadas: `07_STATE/EVIDENCE/M0011/AC-M0011-01.md` a `AC-M0011-07.md`.
- CI #51445193952 falhou só em Rustfmt no HEAD `e2ecdf047c265d18d97deda73eae4d250646f04d`. Os diffs foram aplicados. CI PR #51445473294 no HEAD `24aefe3437016d62fa49d0b12c142277f0b43a9e` em execução/pending na última consulta; resultado ainda não confirmado.
- AC-M0011-01..07: **0/7 PASS; 7 NOT_VERIFIED**. Nenhuma promoção até CI 2/2 SUCCESS, inspeção de logs/artefatos e revisão dos gaps.
- Gaps: integração de restore/resume completo após restart; painel de progresso; broker/UI de aprovação humana; integração com executor real de agente. B-008 permanece GATED.
- `main` não foi alterada; PR #13 continua Draft e não mesclada.
## M0011 — atualização de recuperação (2026-12-23)

- Implementados `TaskScheduler::restore` e `OrchestrationSession::restore`: replay do audit tail após high-water mark do checkpoint.
- Checkpoints agora armazenam run ID, sequência, audit sequence, timestamp original, tokens, fingerprints SHA-256 de grafo e budget, e metadados de side effect.
- Restore fail-closed para grafo/budget divergente, audit gap, transição inválida, tentativa/token fora do limite ou inicialização incompleta.
- `Running`/`Cancelling` incerto vira `OutcomeUnknown`; só retry após confirmação humana. `WaitingApproval` solicita nova decisão. Sem checkpoint exige journal completo.
- Rejeição de ciclos pai-dependência-descendente (`ParentDependencyCycle`).
- Fichas individuais AC-M0011-01..07 atualizadas com esta implementação e continuam NOT_VERIFIED.
- `main` inalterada; PR #13 continua Draft. Sem grants Sensitive/Destructive; B-008 GATED.


## M0011 — atualização operacional (2026-12-23)

- Branch `mission/M0011-agent-orchestration`; PR #13 Draft, base M0009; HEAD de referência nesta atualização: `aeb404c7221220bfefe71df5f7ff099c076f533b` (alterações posteriores de documentação devem atualizar este SHA).
- Persistência de definições ativa/terminal conectada à composição Windows; restore do runtime não reinicia workers nem concede permissões; retomada exige ação humana. Resultado já terminal é arquivado no bootstrap.
- UI Agents usa a API Application para ler o snapshot e oferece retomada ou confirmação de retry para `OutcomeUnknown`; sem import direto de Domain/Infrastructure na view.
- Testes adicionais: persistência de definição SQLite após fechar/reabrir arquivo e teste do ApplicationRuntime que arquiva execução terminal sem provider/worker.
- **AC-M0011-01..07: 0/7 PASS; 7/7 NOT_VERIFIED.** CI PR ainda precisa concluir 2/2 em Windows x64 e Windows 11; inspecionar artefato e logs antes de promover critérios.
- Main `4940282a88f95b113654cf379df26d96cdd484f2` inalterada. B-008 GATED. Sem merge.

## M0011 — consolidação para encerramento (2026-12-24)

- Implementação de recuperação persistente e ações humanas por tarefa integrada ao runtime e à tela Agents.
- WaitingApproval recuperado: aprovar/negá-lo individualmente; nenhuma das duas ações inicia workers ou concede permissões. Retomar execução é independente. OutcomeUnknown exige confirmação específica de retry.
- Última falha técnica conhecida: GPUI não suporta Role::Alert em Div; modifier removido. CI PR #1166 / run 51583259371, no commit de código/evidência 0d66e80, precisa confirmar os dois ambientes Windows e a captura.
- **AC-M0011-01..07: 0/7 PASS; 7/7 NOT_VERIFIED.** Não promover critérios até CI 2/2, inspeção do artefato e revisão da evidência individual.
- M0011 permanece IN_PROGRESS; PR #13 Draft; main inalterada; B-008 GATED; sem grants Sensitive/Destructive. Não mesclar sem autorização.

## M0011 — validação final técnica (2026-12-24)

- CI PR #1188 / run 51588540255 terminou **2/2 SUCCESS** no código `d0f22708136a5f56b064daf10dc39b239a065374`: Windows x64 MSVC e Windows 11 Enterprise em host ARM64 com target x64; Rust/Cargo 1.100.1.
- Rustfmt, Clippy `-D warnings`, testes workspace e Release build passaram nos dois jobs. Suítes por target: Application 117, Desktop/GPUI 29, Startup 2, Domain 41, Infrastructure 90 e `skill_catalog_import` 1 — **280/280 testes**; smoke de toolchain 1/1. No job x64, integração Ollama real 1/1.
- Artifact Windows 11: 17768923162; ZIP SHA-256 `cddfb2c0bbf4679ca0790c9dd45371a925e82e39f1fb030930c7bc6ef5f267da`. Captura Agents 1044×788, DPI 96, PNG SHA-256 `c8272af7858c02881bb38e43e7c672db0cde20179377a7ce2ab6d66b049693e8`; foreground activation não foi concedida, então o HWND verificado foi capturado via PrintWindow.
- Inspeção visual confirmou WaitingApproval recuperado, Aprovar/Negar individuais e Retomar separadamente visíveis. Nenhum botão foi ativado.
- **AC-M0011-01..07: 7/7 PASS.** Evidência detalhada em `07_STATE/EVIDENCE/M0011/CI-RUN-51588540255-2026-12-24.md`.
- Limitações: runner executa tarefas prontas sequencialmente por opção conservadora; cancelamento é cooperativo; audit e checkpoint são stores SQLite separados, com replay idempotente e restore fail-closed.
- B-008 continua GATED; nenhum grant Sensitive/Destructive. PR #13 continua Draft e aberta; main permanece `4940282a88f95b113654cf379df26d96cdd484f2`. M0011 permanece `IN_REVIEW` até revisão formal/decisão de merge; nada foi mesclado.


## M0011 — revalidação técnica no CI #1203 (2026-12-24)

- **IN_REVIEW — 7/7 AC PASS.** CI PR #1203 / run 51597484907: [2/2 SUCCESS](https://github.com/lmacrifilho-prog/Capri/actions/runs/51597484907), no commit de código `a50d44d01bf554cf2af881ad9f3beb3847e155c8`.
- Windows x64 MSVC e Windows 11 Enterprise (host ARM64 / target x64) passaram Rustfmt, Clippy `-D warnings`, testes workspace e Release build locked.
- Testes por target: Application 119; Desktop/GPUI 29; Startup 2; Domain 41; Infrastructure 90; skill_catalog_import 1 — **282/282 por ambiente**.
- Executor agora paraleliza tarefas independentes em escopos de leitura até `max_concurrency`; permissões mutáveis/de rede/desktop são exclusivas e não compartilham lote. Os testes de paralelismo e isolamento passaram.
- Ollama real `qwen2.5:0.5b` e streaming `/api/chat`: 1/1 PASS. Captura Agents Windows 11 do artifact 17771744892 inspecionada.
- Evidência central: `07_STATE/EVIDENCE/M0011/CI-RUN-51597484907-2026-12-24.md`; sete fichas individuais revalidadas.
- Riscos residuais: cancelamento cooperativo; audit e checkpoint em stores SQLite separados com replay idempotente e restore fail-closed; B-008 segue GATED.
- PR #13 permanece Draft, aberta e sem merge. `main` permanece inalterada. M0011 aguarda revisão formal independente e decisão humana; M0012 não iniciada.


## M0011 — revalidação após CI #1220 (2026-12-24)

- CI [#1220 / run 51604853499](https://github.com/lmacrifilho-prog/Capri/actions/runs/51604853499): **2/2 SUCCESS** no código `5638c50e8d18983f0640762a092e268dd3ec243b`, Windows x64 + Windows 11 ARM64/target x64.
- Rustfmt, Clippy `-D warnings`, testes workspace e Release build passaram. Application 123, Desktop 29, Startup 2, Domain 41, Infrastructure 90 e skill import 1 — **286/286 por ambiente**.
- Corrigida elegibilidade de filho após pai terminar com sucesso e implementado watchdog de deadline do runner. Quatro testes novos passaram nos dois jobs.
- Ollama real `qwen2.5:0.5b` + streaming `/api/chat` passou no x64. Janela nativa e captura Agents Recovery passaram no Windows 11.
- Artifact [17776398316](https://github.com/lmacrifilho-prog/Capri/actions/runs/51604853499/artifacts/17776398316) inspecionado; Aprovar/Negar por tarefa e Retomar execução recuperada visíveis e separados. Nenhuma decisão foi acionada.
- Evidência: `07_STATE/EVIDENCE/M0011/CI-RUN-51604853499-2026-12-24.md`; AC-M0011-02 reancorado. **7/7 AC PASS**.
- M0011 permanece **IN_REVIEW** até revisão formal independente e decisão humana. PR #13 Draft, sem merge; main inalterada; B-008 GATED; M0012 não iniciada.

## M0013 — Computer Use — inspeção somente leitura (2027-01-01)

- Estado: IN_PROGRESS; 0/6 AC PASS, 6/6 NOT_VERIFIED.
- Base isolada: mission/M0009-controlled-tool-execution (5284c50a5e525fe2db7d963769384f17390ed964). Branch de trabalho: mission/M0013-computer-use-read-only-isolated.
- Implementado: contratos Domain/Application, limites rígidos, IDs opacos, worker Windows COM MTA, enumeração e revalidação de janelas.
- Não implementado: UIA real, captura de janela, OCR e integração da composition root GPUI. inspect_window e capture_window continuam Unsupported.
- Não usar a branch antiga com 110 commits acumulados como origem de PR. Validar a branch isolada em CI e revisar somente o diff M0013.


## Atualização operacional M0013 — 2027-01-01

- Branch de integração limpa: `mission/M0013-computer-use-read-only-isolated`, commit `2ece88ac7ec54c95d3eee70e135ed1bc03bdfe09`, diretamente sobre M0009; compare 1 ahead / 0 behind / 22 arquivos específicos da M0013.
- A antiga branch M0013 tem 110 commits e 39 arquivos alterados; PR #37 permanece Draft nessa branch antiga e não é a origem correta para integração.
- CI #1958 concluiu SUCCESS no Windows x64 para o mesmo conteúdo dos nove blobs de código/manifests/lockfile; GUI foi skipped por push.
- CI #1960 da branch isolada está `in_progress`; job Windows x64 em validação. Não abrir PR da branch isolada antes de SUCCESS x64.
- Estado: M0013 `IN_PROGRESS`, 0/6 AC PASS, 6/6 NOT_VERIFIED. Inspect/Capture ainda `Unsupported`.


## M0013 — fotografia após PR #38/#39 (2027-01-01 — fotografia remota atualizada)

- **Ativa:** M0013, `IN_PROGRESS`, 0/6 AC PASS e 6/6 `NOT_VERIFIED`.
- **PR #38:** Draft; branch limpa `mission/M0013-computer-use-read-only-isolated` sobre M0009; head `246057218530243df0738c1962e5cb8cd51e60cf`; CI #1964 em execução nos jobs Windows x64 e Windows 11.
- **PR #39:** Draft; correção empilhada `fix/M0013-worker-queue-contention`, head `09925182d8a9c901e5a7d517618c2f7bbfbbeba3`; fila cheia separada de falha do worker; CI #1965 em execução nos jobs Windows x64 e Windows 11.
- Não usar PR #37/branch antiga como origem de integração. Não alterar `main` (`4940282a88f95b113654cf379df26d96cdd484f2)); não mesclar PRs. Próximo gate: conclusão e inspeção de #1964/#1965, seguida de revisão do diff e retomada da implementação read-only ainda ausente.


### Reconsulta CI #1964/#1967 — 2027-01-01

- PR #38 / #1964: Windows 11 GUI job **SUCCESS**, incluindo captura e upload; x64 ainda `in_progress`, workflow geral `in_progress`.
- PR #39 / #1967: Windows x64 e Windows 11 ainda `in_progress`; PR #39 permanece Draft. Runs #1965 e #1966 foram cancelados, não aprovados.
- M0013 segue 0/6 PASS e 6/6 NOT_VERIFIED; não promover critérios por build/smoke genérico.

## M0013 — gate de integração #38 concluído (2027-01-01)

- PR #38 / run #1964: 2/2 SUCCESS. Windows x64 e Windows 11 Enterprise GUI passaram; 305 testes workspace sem falhas, Clippy, Rustfmt, Release build, Ollama real 1/1 e ciclo de vida/captura da janela.
- CI #1960 no SHA predecessor também concluiu SUCCESS x64; a diferença para o SHA da #38 é somente um commit documental (8 arquivos Markdown), sem mudança em código, manifestos ou lockfile.
- PR #39 / run #1967 segue pendente: Windows x64 em execução; Windows 11 job cancelado. PRs #38 e #39 seguem Draft, sem merge.
- A correção de fila cheia/desconexão ainda depende de validação completa própria. O sucesso de #1964 não cobre o commit de código #39.
- M0013 permanece IN_PROGRESS, 0/6 AC PASS; 6/6 NOT_VERIFIED. UIA real, captura M0013 e prova de ausência de input/side effects continuam pendentes.

## M0013 — validação da correção de fila em nova tentativa (2027-01-01)

- PR #39 / CI #1965, tentativa 3, head de código 09925182d8a9c901e5a7d517618c2f7bbfbbeba3: Windows x64 e Windows 11 jobs estão em execução.
- X64: toolchain/checkout concluídos; validação workspace em execução. GUI: toolchain/linker concluídos; build/test em execução; captura pendente.
- Compare com o HEAD documental da PR #39: os 16 commits posteriores alteram apenas nove documentos Markdown. Código da correção permanece idêntico.
- Runs #1967 e #1968 foram canceladas; não classificar como sucesso.
- M0013 segue 0/6 PASS e 6/6 NOT_VERIFIED. Próximo gate é conclusão da tentativa #1965.


### Reconsulta operacional — 2027-01-01 (após nova consulta aos jobs e logs)

- Repositório confirmado via GitHub: `lmacrifilho-prog/Capri`; default branch `main`. O commit resolvido de `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`.
- PR #38: aberta/Draft; CI #1964 confirmada em 2/2 SUCCESS (x64 e Windows 11 GUI).
- PR #39: aberta/Draft; head documental `858113c5adae7a53dbfdca0fe46e4270b92bd8e8`; o código validado pela tentativa corrente é `09925182d8a9c901e5a7d517618c2f7bbfbbeba3`.
- CI #1965 tentativa 3 / run `53213119464`: jobs x64 `164791500836` e Windows 11 `164791500395` continuam `in_progress`. Steps ativos: validação workspace x64 e build/test Windows 11; captura/upload GUI ainda pendentes.
- Logs dos dois jobs retornaram `BlobNotFound`; artefatos ainda não listados. Nenhum PASS/FAIL pode ser inferido desta indisponibilidade.
- Revisão estática do diff #39: alteração de fila limitada; `Full → Busy` sem marcar worker indisponível e `Disconnected → WorkerUnavailable` com marcação. Os dois testes unitários estão presentes; não foram adicionadas operações de input.
- `inspect_window` e `capture_window` seguem explicitamente `Unsupported`. Dependência UIA não adicionada; nenhum novo teste de integração executado localmente.
- Testes Cargo locais: NÃO EXECUTADOS; workspace não montado. M0013 continua `IN_PROGRESS`, 0/6 PASS e 6/6 NOT_VERIFIED. Não alterar `main`, não mesclar e não mover PRs de Draft.

### Reconsulta CI #1965 — job Windows 11 concluído; x64 pendente (2027-01-01)

- PR #39 / run `53213119464`, SHA de código `09925182d8a9c901e5a7d517618c2f7bbfbbeba3`.
- Windows 11 GUI job `164791500395`: **SUCCESS**, incluindo build/test, captura, upload e post-checkout.
- Windows x64 job `164791500836`: permanece `in_progress`, etapa workspace/lifecycle ativa. O workflow ainda não terminou.
- Artefato `18432106762`; digest/ZIP SHA-256 `e4e378a07299d377a820b6c23d0bcc07ed9583ed6b2f3432713b25b3846aefb1`. As telas e metrics foram inspecionadas; é GUI smoke geral, não prova da operação read-only do M0013.
- Logs x64 retornaram `BlobNotFound`; não é possível inferir sucesso/falha dessa etapa.
- Não promover a correção da fila nem ACs M0013. `inspect_window` e `capture_window` seguem Unsupported; UIA não foi adicionada.


### Resultado final CI #1965 — 2/2 SUCCESS

- PR #39 / workflow #1965 / run `53213119464`: **completed / success**.
- Windows x64 job `164791500836` e Windows 11 GUI job `164791500395`: ambos SUCCESS.
- SHA de código validado: `09925182d8a9c901e5a7d517618c2f7bbfbbeba3`; PR #39 HEAD documental: `858113c5adae7a53dbfdca0fe46e4270b92bd8e8`, com 16 commits/9 arquivos somente Markdown depois do SHA testado.
- x64: 307 testes workspace sem falhas; fmt, Clippy `-D warnings`, arquitetura/forbid unsafe, Release, Ollama real 1/1 e lifecycle nativo passaram. GUI: build/test, captura/upload passaram; artifact `18432106762`.
- A correção de fila Busy/WorkerUnavailable está validada pela CI. M0013 continua IN_PROGRESS, 0/6 PASS, 6/6 NOT_VERIFIED; UIA e captura continuam pendentes.
- Nenhum merge ou alteração de main. Cargo local NÃO EXECUTADO.


## Snapshot — início da fatia UIA M0013 (2027-01-01)

- PR #39 / CI #1965 terminou 2/2 SUCCESS; correção da fila Busy/WorkerUnavailable validada.
- Branch de implementação ativa: mission/M0013-uia-read-only-inspection, base no HEAD da PR #39.
- Código UIA começou, ainda NÃO VALIDADO: dependência uiautomation 0.25.1 com default features desligadas; adapter cria UIAutomation::new_direct e TreeWalker no worker COM MTA; inspect percorre árvore com limites, mascara password, sanitiza strings, valida bounds e revalida target. Capture segue Unsupported.
- Bootstrap temporário do Cargo.lock por runner Windows em push CI #1984; run 53217528273 pendente sem jobs até a última consulta. Não há testes compilados da nova fatia.
- Sem alterar main/PRs existentes, sem merge. M0013 0/6 AC PASS; 6/6 NOT_VERIFIED.
## M0013 — atualização operacional UIA ao vivo (2027-01-01)

- PR #42 / HEAD f389f06245e6e48497d992d102fa7e9d051476d1, aberta/Draft. PR #38/#39/#40 continuam Draft; nenhum merge.
- UIA read-only implementada no worker COM MTA. Guard arquitetural atualizado para 32 métodos proibidos; módulo/feature input não exportados.
- Fixture live UIA foi conectada aos runners x64 e Windows 11, antes dos testes visuais de shell. A fixture verifica PID, árvore, raiz e sanitização condicional de password sem chamar input/foco.
- CI #2022 (push) e #2023 (PR) no HEAD atual ainda in_progress na última fotografia; não promover AC.
- Cargo.lock gerado pelo Cargo no artefato #2023: SHA-256 2b0239f188a874ef5b76ddadf89bb19255db42bc3a2a9e3569ed8089213a8c35, 165.098 bytes; ainda não versionado. Commitar o arquivo exato do runner após os gates, então remover bootstrap e passos de diagnóstico do workflow.
- capture_window permanece Unsupported; OCR/GPUI composition não iniciados. M0013: 0/6 AC PASS; 6/6 NOT_VERIFIED.

## M0013 — diagnóstico UIA e nova validação (2027-01-01)

- PR #42 HEAD funcional: 3f3d6afc08e7f9c319bdf33f757e0942983a2cb3, branch mission/M0013-uia-read-only-inspection, ainda Draft.
- A fixture live UIA no CI #2023 (run 53224479587, SHA f389f06) falhou nos dois runners depois de localizar o HWND/PID correto: enumerate_windows passou, inspect_window retornou Unavailable. Testes comuns do workspace (311), Clippy, format e Release passaram antes do smoke.
- Commit a686f1c adicionou map_uia_error_at com log exclusivamente em cfg(test): nome fixo da operação e HRESULT numérico; nunca imprime provider message, título, AutomationId, nome acessível ou conteúdo da janela.
- CI #2026/#2027 (SHA 11eff47) não executou a fixture: ambos pararam em cargo fmt --check nos dois hunks do helper TreeWalker/assinatura map_uia_error_at. O diff foi aplicado exatamente em 3f3d6af.
- CI #2028 push (run 53226306262) e #2029 pull_request (run 53226311785) estão em execução em 3f3d6af. Na última consulta: os dois jobs x64 estavam na validação integrada; o job Windows 11 estava no build/teste. Ainda sem diagnóstico UIA ou conclusão.
- O teste deve imprimir somente "Capri UIA diagnostic: stage=..., code=0x..." se uma chamada UIA falhar. Usar essa etapa/HRESULT para a correção; não enfraquecer erro fail-closed ou proteção password.
- Pendências conhecidas: fixture password positiva (a janela Capri pode não conter password controls); enumeração max_windows deve sinalizar truncamento com LimitExceeded em vez de retornar os primeiros N sem indicação; vendor Apache-2.0 tem unsafe COM interno do upstream e precisa de revisão explícita.
- Cargo.lock gerado por runner permanece sem commit; artefato #2029 ainda não foi obtido nesta fotografia. Não editar manualmente.
- M0013 continua IN_PROGRESS, 0/6 AC PASS e 6/6 NOT_VERIFIED. Cargo local não executado; capture_window segue Unsupported.

## M0013 — reconciliação atual (2027-01-02)

- Única missão ativa: M0013, `IN_PROGRESS`, **0/6 AC PASS; 6/6 NOT_VERIFIED**. M0003/M0004/M0009 seguem DONE; M0012 não é dependência; M0014 ainda não deve iniciar.
- Branch funcional HEAD `7cd1782e22dd5d16f2b76fd8c8da742aeeed693f`; PR #42 aberta/Draft, sem merge. `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`.
- #2033 foi 2/2 SUCCESS somente no SHA anterior `bda2a7f`. Runs #2037–#2040 foram canceladas; #2036 push segue in_progress na última consulta e não tem job GUI.
- Cargo.lock de branch não inclui vendor UIA; artefato #2036 gerou arquivo 165098 bytes, SHA-256 `1f8c8e44353e06ecd2c41a4c108aa96f520930acd9a82804be7a69e786635b6c`.
- `capture_window` permanece Unsupported; sem OCR/GPUI observer. Não promover ACs por CI de SHA anterior, teste unitário ou guard estrutural isolado.
- Fonte: `07_STATE/EVIDENCE/M0013/CI-RUN-2032-2040-AND-PASSWORD-PRIVACY-2027-01-02.md`.

## Atualização adicional — HEAD 353e4023 e CI #2046/#2047 — 2027-01-02

- A branch funcional avançou de `7cd1782e` para `353e4023b90e91f51be19c323484f67b7740d89a`.
- O commit `353e4023` altera somente `.github/workflows/windows-ci.yml`: adiciona exclusões explícitas para arquivos Markdown na raiz e em subdiretórios nos filtros `push` e `pull_request`. Não muda código do runtime, dependências ou segurança.
- O código da observação/password permanece no snapshot `937aa427`: commits `5be095c` e `937aa42` são as alterações funcionais mais recentes verificadas.
- Run #2045 (PR no SHA `a045e1d5`) foi cancelado quando a branch avançou.
- Run #2046 / `53300033045`, push, HEAD `353e4023`: `in_progress` na última consulta, job Windows x64. Push não tem job GUI.
- Run #2047 / `53300039468`, pull_request, mesmo HEAD: `queued` na última consulta; ainda sem conclusão de jobs.
- Portanto, a validação PR 2/2 do HEAD atual continua pendente. Não reutilizar #2033 ou qualquer run cancelado como PASS do HEAD atual.
- `Cargo.lock` no branch funcional permanece no blob `83832c1` e não contém UIA. O artifact #2036 continua sendo a saída autêntica identificada (165098 bytes; SHA-256 `1f8c8e44353e06ecd2c41a4c108aa96f520930acd9a82804be7a69e786635b6c`); não foi incorporado ao branch.
- M0013 continua `IN_PROGRESS`, 0/6 AC PASS e 6/6 NOT_VERIFIED; `capture_window` segue Unsupported. Nenhuma missão concluída foi reaberta.

## Reconciliação adicional — CI #2046–#2049 e HEAD documental 6a095f45 — 2027-01-02

- A branch funcional agora está em HEAD `6a095f4566dfdc67fb8714dbf3443d131378a7cf`; `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`; PR #42 continua aberta/Draft e sem merge.
- O código funcional mais recente permanece `937aa427aaa58be6f7bf734490a22241911d36e8`; o commit de workflow é `353e4023b90e91f51be19c323484f67b7740d89a`; o HEAD `6a095f45` é documental. Não houve mudança funcional de runtime após a correção password.
- #2047 (PR, SHA `353e4023`) terminou `cancelled` em ambos os jobs. Build/teste foi interrompido antes da validação completa; captura foi skipped e upload de screenshot falhou por ausência do artefato, como consequência do cancelamento. Não é falha funcional da Capri.
- #2048 (PR, SHA documental `5769bdcc`) também foi cancelada após avanço da branch.
- #2049 (PR, SHA documental atual `6a095f45`) está `in_progress` nos dois jobs: Windows x64 no bootstrap temporário do Cargo.lock; Windows 11 ARM64 no build/teste x64. Sem falha observada; sem resultado final ou artifacts na última consulta.
- #2046 (push, SHA `353e4023`) ainda aparecia `in_progress` no job x64, mas é um run de SHA anterior e não substitui a CI PR #2049.
- Embora `353e4023` tenha excluído Markdown dos paths, a PR #42 mantém `.github/workflows/windows-ci.yml` no diff agregado; por isso, cada atualização do HEAD da PR ainda satisfaz o filtro de paths e pode criar nova CI PR. O filtro evita disparos em PRs apenas documentais que não alterem o workflow, mas não suprime execuções da PR funcional que já contém a mudança do workflow. Evitar commits adicionais em #42 enquanto #2049 estiver ativa.
- O `Cargo.lock` versionado continua antigo (blob `83832c1`, 163682 bytes, sem UIA). Artefatos gerados do Cargo em #2036 e #2047 têm 165098 bytes, SHA-256 `1f8c8e44353e06ecd2c41a4c108aa96f520930acd9a82804be7a69e786635b6c`, com UIA 0.25.2 e derive 0.7.10. A execução #2049 ainda pode gerar o lock que será usado para reconciliar a resolução; não incorporar arquivo de execução cancelada enquanto a CI atual estiver ativa.
- Comparação de lockfiles anteriores: única diferença encontrada entre #2033 e #2036 foi thiserror/thiserror-impl 2.0.31 versus 2.0.32; isso decorre de resolução transitiva sem lock versionado, não de alteração de código.
- M0013 segue `IN_PROGRESS`, **0/6 AC PASS; 6/6 NOT_VERIFIED**. `capture_window` permanece `Unsupported`; OCR/GPUI e fixture positiva UIA password ainda faltam.
- Próximo passo: aguardar #2049; obter e conferir o artefato Cargo-lock do próprio #2049; versionar o lockfile autêntico depois da conclusão e validar `--locked` em nova execução; só então remover o bootstrap.

## Revisão de captura Windows Graphics Capture — 2027-01-02

- Documento técnico criado: `07_STATE/EVIDENCE/M0013/WINDOWS-GRAPHICS-CAPTURE-REVIEW-2027-01-02.md`.
- `wgc 3.1.0` foi avaliado, mas **não aprovado para integração direta**: o tipo `Wgc` é !Send/!Sync, o iterador bloqueia em `GetMessageW` sem timeout e `Frame::pixels_fitted` aloca com multiplicação u32 antes de qualquer limite externo. A dependência tem unsafe interno para COM/D3D/D2D.
- A API Windows subjacente permite HWND específico via `IGraphicsCaptureItemInterop::CreateForWindow` (mínimo Windows 10 1903/build 18362); `Direct3D11CaptureFramePool::CreateFreeThreaded` remove DispatcherQueue e dispara FrameArrived no worker interno.
- Direção preferida a prototipar: adaptador Windows Graphics Capture privado/read-only, free-threaded, sinalização bounded de capacidade 1 e espera com deadline/cancelamento; captura em worker separado do UIA; revalidar HWND/PID/start time antes/depois; validar dimensão/stride/bytes por checked arithmetic antes da leitura de pixels; manter apenas um frame transitório e BGRA8; sem disk/egress/input.
- Manter a borda de captura nativa do Windows; não invocar Borderless permission ou `display_border(false)`. Cursor excluído por padrão; não incluir popups/secondary windows sem requisito explícito.
- Nenhuma dependência foi adicionada e nenhum código funcional foi alterado. `capture_window` permanece `Unsupported`; OCR não iniciado.
- A decisão técnica final e links Microsoft/docs.rs estão no documento de revisão; não tratar a análise como aprovação da dependência nem como evidência de AC.

## Atualização CI e revisão após commit 2dc7b60b — 2027-01-02

- HEAD funcional observado: `2dc7b60b756d3dc6bf51b1850cb6928add66564f`; PR #42 continua aberta/Draft, sem merge. `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`.
- Commit funcional anterior `7691cce721ee0726c05b32f2ea2dfa86707fae79` introduziu `windows-capture 2.1.0` e a implementação de captura por HWND, worker free-threaded e teste live ignorado por padrão.
- CI #2050 push (run `53301380124`) e #2051 PR (run `53301386801`), ambos no SHA `7691cce`, terminaram FAILURE porque `cargo fmt --check` encontrou diferenças de import order, helper signature/call formatting e blank line final. Os logs também apontaram `unused import: PixelFormat`. Clippy/testes workspace/live UIA e WGC não foram alcançados; screenshot upload falhou secundariamente porque a captura foi skipped.
- Commit `2dc7b60b` corrigiu o formato Rust e moveu `PixelFormat` para import no módulo `#[cfg(test)]`. Não alterou a lógica da cópia de pixels, cancelamento, pitch ou shutdown WGC.
- CI #2052 push (run `53301798596`) e #2053 PR (run `53301804197`) estão em andamento no HEAD `2dc7b60b`. Na última consulta: #2053 Win11 no build/teste x64; #2053 x64 no bootstrap temporário do Cargo.lock. Sem conclusão ou falhas observadas no novo SHA.
- Achado estático BLOCKER ainda aberto em `copy_bgra_frame`: `FrameBuffer::as_nopadding_buffer` retorna o raw slice sem preencher o Vec se não há padding; o código passa o Vec ainda vazio para `CapturedFrame::new`, que exige `pixels.len() == stride * height`. Não afirmar que #2051 reproduziu esse defeito, pois os testes WGC não foram alcançados.
- HIGH: cancelamento externo não interrompe o wait do callback enquanto a thread aguarda o primeiro frame pelo remaining calculado uma única vez; precisa poll limitado e check cooperativo antes/depois readback/cópia.
- HIGH: `CaptureControl::stop()/wait()` fazem thread join sem timeout; provar teardown e declarar falha terminal sem bloquear o worker UIA.
- MEDIUM: validar `row_pitch * height` checked e comparar com `depth_pitch` antes de criar raw slice/acessar pixels, além de impor teto para staging bytes.
- A prova runtime depende de #2053 concluir o gate de build/tests e depois executar `live_window_capture_returns_bounded_bgra_frame_without_input` no job Windows 11. M0013 fica 0/6 PASS, 6/6 NOT_VERIFIED até os seis ACs terem evidência individual.

## Atualização lockfile #2053 e CI #2052/#2053 — 2027-01-02

- HEAD funcional permanece `2dc7b60b756d3dc6bf51b1850cb6928add66564f`; `main` continua `4940282a88f95b113654cf379df26d96cdd484f2`; PR #42 permanece aberta/Draft.
- #2052 push (run `53301798596`) e #2053 PR (run `53301804197`) continuam em andamento no SHA `2dc7b60b`. #2053: Windows 11 no build/test x64; Windows x64 na validação integrada. #2052: x64 na validação integrada; GUI skipped por push. Nenhuma falha observada na última consulta e nenhum resultado final ainda.
- Artifact Cargo-lock da #2053: ID `18467710810`, nome `capri-generated-cargo-lock-53301804197`. O ZIP foi extraído e comparado com o artefato #2051: ambos os arquivos `Cargo.lock` têm 169346 bytes e são idênticos byte a byte; SHA-256 `0a877e3117fa0c1281067745d756dd0fc3057b64feeb80ae45a033417829e267`.
- O lock contém 668 pacotes, incluindo `windows-capture 2.1.0`, `uiautomation 0.25.2`, `uiautomation_derive 0.7.10`, `windows 0.62.2` e `windows-core 0.62.2`. A comparação #2051/#2053 não encontrou drift de resolução.
- Cargo.lock ainda não foi incorporado ao branch funcional; o artefato confirma uma saída idêntica em duas execuções, mas os runs ainda estão ativos. Após conclusão das CI, versionar exatamente este lockfile (sem edição manual), remover bootstrap temporário e registry-fetch/UIA 0.25.1 obsoleto e validar build/test com `--locked`.
- Em #2051, #2050/#2051 falharam em `cargo fmt` no SHA anterior `7691cce`; commit `2dc7b60b` corrigiu os diffs de rustfmt e moveu o import `PixelFormat` para `#[cfg(test)]`. Só #2052/#2053 podem validar o commit corrigido.
- A implementação WGC continua não verificada. O defeito estático no-padding, cancelamento não cooperativo e join sem deadline permanecem gates de revisão; o teste live no Windows 11 deve ser executado após build/clippy/testes.
- M0013 permanece `IN_PROGRESS`, 0/6 AC PASS, 6/6 NOT_VERIFIED. Nenhum critério é promovido com artifact/lockfile ou build sozinho.

## Revisão após correção de cópia BGRA — commit ca5edde4 — 2027-01-02

- A branch funcional avançou para `ca5edde4bb88761e5757bd5f3758bd174cd288fb`; PR #42 permanece aberta/Draft e `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`.
- Commit `ca5edde4` corrige o finding de cópia no-padding: substitui `as_nopadding_buffer(&mut Vec)` por cópia explícita de rows a partir de `as_raw_buffer()`, com `checked_mul`, limite de fonte em 2× o hard cap e testes tight, padded e truncado. Também corrige o comentário de módulo que dizia que a captura ainda era Unsupported.
- CI #2057 push (run `53302403237`) e #2058 PR (run `53302409921`) foram iniciadas nesse HEAD; na última consulta ambas estavam queued/in_progress, sem falha observada e sem conclusão final.
- **Risco residual importante:** `copy_bgra_frame` passa `buffer.as_raw_buffer()` como argumento para `pack_bgra_rows`; o método subjacente cria a fatia mapeada usando `height × RowPitch` antes de `pack_bgra_rows` checar comprimento. O Capri deve calcular `row_pitch × height` por `checked_mul` e verificar `<= depth_pitch` e teto de staging **antes** da chamada a `as_raw_buffer()`. A API expõe `depth_pitch()`; a fonte upstream mostra `as_slice(rows)` construindo `from_raw_parts(pData, rows * RowPitch)`. Não chamar o buffer bruto antes dessa precondição.
- **Cancelamento ainda pendente:** `ObservationContext` é clonável e tem cancelamento explícito via `Arc<AtomicBool>`; porém `capture_one_frame` calcula `remaining` uma vez e espera em `recv_timeout(remaining)`. Cancelamento antecipado não acorda o canal. Propagar contexto/token para `CaptureFlags`, usar poll em intervalos curtos e verificar antes/depois do readback e em cada row.
- **Shutdown pendente:** `CaptureControl::stop()/wait()` fazem join do thread nativo sem timeout. Manter isso fora do worker COM/UIA; provar cleanup em frame normal, alvo fechado, timeout e driver bloqueado, ou limitar explicitamente um único worker órfão e marcar adapter terminal indisponível.
- Os runs #2050/#2051 falharam em `cargo fmt` no SHA anterior `7691cce`; #2052/#2053 foram cancelados após avanços. Somente #2057/#2058 podem validar `ca5edde4`. Não transferir resultados antigos.
- `Cargo.lock` gerado em #2051 e #2053 foi idêntico: 169346 bytes, SHA-256 `0a877e3117fa0c1281067745d756dd0fc3057b64feeb80ae45a033417829e267`, 668 pacotes, incluindo WGC 2.1.0 e UIA 0.25.2. Ainda não está versionado; aguardar artifact/CI final no HEAD atual e então incorporar saída autêntica do Cargo.
- M0013 permanece `IN_PROGRESS`, 0/6 AC PASS, 6/6 NOT_VERIFIED até validação WGC viva e evidência individual.

## Auditoria transitiva WGC — 2027-01-02

- Comparação autenticada de Cargo.lock #2036 (baseline) com #2051/#2053: 653 → 668 pacotes, 15 adicionados, zero removidos. Lock #2051 e #2053 idênticos: 169346 bytes, SHA-256 `0a877e3117fa0c1281067745d756dd0fc3057b64feeb80ae45a033417829e267`.
- Os 15 pacotes e checksums estão em `07_STATE/EVIDENCE/M0013/WGC-SUPPLY-CHAIN-REVIEW-2027-01-02.md`.
- Família windows-rs 0.101.0: dez packages; upstream manifests declaram MIT OR Apache-2.0, edition 2024 e MSRV 1.85. `parking_lot 0.13.0`, `parking_lot_core 0.10.0`, `lock_api 0.5.0`: MIT OR Apache-2.0, MSRV 1.95; todos compatíveis com toolchain 1.100.1. `redox_syscall 0.9.5` é MIT e dependência condicional `target_os=redox` de parking_lot_core; fica no lock multiplataforma, não é compilada no target Windows.
- `windows-capture 2.1.0` upstream MIT. A página crates.io security consultada não listava advisories no momento. `lock_api` tem RUSTSEC-2020-0070 apenas para versões <0.4.2; o lock usa 0.5.0.
- Limitação: ainda NÃO foi executado `cargo audit` nem scanner completo para o grafo 668 pacotes. Não declarar zero vulnerabilidades nem auditoria integral concluída. A revisão detalhada inclui os dez hashes/checksums e fontes.
- O lockfile ainda não foi incorporado à branch funcional; aguardar conclusão #2059/#2060 e obter artefato do HEAD atual. Depois versionar saída autêntica e validar `--locked`.

## Estado CI #2059/#2060 e cancelamento por camadas — 2027-01-02

- HEAD funcional segue `74ff48830147f95ae035d8797f809e66c23f5b4a`; PR #42 aberta/Draft; `main` `4940282a88f95b113654cf379df26d96cdd484f2`, sem alteração.
- #2059 push (run `53302893166`) e #2060 PR (run `53302899102`) seguem `in_progress` no mesmo SHA. Em ambas, o job x64 avançou do bootstrap para a validação integrada; o job Windows 11 da #2060 permanece no build/teste x64. Nenhuma falha observada até a consulta. Artefatos lockfile: #2059 ID `18467238018`; #2060 ID `18467982335`.
- O lock gerado em #2057/#2058 foi reconciliado e a auditoria de 15 pacotes está em `07_STATE/EVIDENCE/M0013/WGC-SUPPLY-CHAIN-REVIEW-2027-01-02.md`. Ainda não houve `cargo audit` no grafo completo.
- Revisão de cancelamento: `submit()` espera a resposta com `recv_timeout(min(remaining, WORKER_REPLY_POLL_INTERVAL))`, mas o ramo `WorkerCommand::Capture` no worker COM/MTA calcula `remaining` uma vez e bloqueia em `capture_result.recv_timeout(remaining)`. Mesmo que o caller cancele via `ObservationContext::cancel()`, o worker COM pode permanecer bloqueado até o deadline; o supervisor de captura também espera no receiver de frame uma única vez.
- A correção futura deve pollar o receiver de captura por intervalos curtos e chamar `context.check()`; propagar o contexto/token para `CaptureFlags` e para a cópia por linha; verificar antes/depois de readback. O worker UIA não deve fazer join do thread WGC. A captura que exceda teardown deve tornar o adapter terminal indisponível e não disparar novos workers.
- Outra precondição ainda aberta: validar `row_pitch * height <= depth_pitch` com checked arithmetic antes de `buffer.as_raw_buffer()`, pois o upstream cria a slice mapeada usando rows × RowPitch. Não considerar a checagem em `pack_bgra_rows` suficiente para essa etapa.
- Não inserir commits na branch funcional enquanto #2059/#2060 estiverem ativos. M0013 mantém 0/6 AC PASS e 6/6 NOT_VERIFIED.

## Confirmação de lock determinístico e status de CI #2059/#2060 — 2027-01-02

- Foram baixados e extraídos os artefatos de Cargo-lock das execuções #2059 (ID `18467238018`) e #2060 (ID `18467982335`).
- Comparação byte a byte: ambos iguais entre si e também iguais aos artefatos #2051/#2053. Cada arquivo tem 169346 bytes, SHA-256 `0a877e3117fa0c1281067745d756dd0fc3057b64feeb80ae45a033417829e267`, 668 blocos de package, com `windows-capture 2.1.0` e `uiautomation 0.25.2`.
- Isso comprova estabilidade da resolução do lockfile em quatro execuções Cargo independentes; não substitui execução `--locked` com o arquivo efetivamente versionado.
- Na última consulta, #2059 push e #2060 PR permaneciam `in_progress` no SHA funcional `74ff48830147f95ae035d8797f809e66c23f5b4a`. O x64 de ambos estava no step de validação integrada; o Windows 11 da #2060 estava no build/teste x64. O endpoint de logs retornou BlobNotFound durante execução; sem conclusão final observada.
- `main` continua `4940282a88f95b113654cf379df26d96cdd484f2`; PR #42 segue aberta/Draft. Não tocar a branch funcional enquanto esses gates estiverem em execução.
- Próximo gate: observar fim de #2059/#2060; se a validação PR terminar 2/2 e o live WGC smoke passar, incorporar este lockfile autêntico e então executar `--locked`, retirando bootstrap em alteração controlada.



## Reconsulta CI #2059/#2060 — WGC live smoke confirmado em Windows 11 ARM64 — 2027-01-02

Fonte: estado remoto do repositório oficial consultado em 2027-01-02, aproximadamente 10:32 BRT. HEAD funcional `74ff48830147f95ae035d8797f809e66c23f5b4a`; `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`. PR #42 continua aberta/Draft; esta PR documental #40 continua aberta/Draft.

- CI #2059 / run `53302893166` (evento push): job Windows x64 ainda `in_progress` no passo integrado `Validate toolchain, smoke crate, workspace, and native window lifecycle`; o job GUI foi skipped pelo evento push.
- CI #2060 / run `53302899102` (evento pull_request): job Windows x64 ainda `in_progress` no mesmo passo integrado. O job Windows 11 Enterprise / host ARM64 concluiu `success` integralmente: target x64 compilado/testado; captura da janela; upload de screenshot.
- A confirmação do smoke WGC vem do código do script `scripts/dev/test-window-lifecycle.ps1`: `-UiaReadOnlySmoke` executa sequencialmente `live_uia_inspection_reads_target_pid_without_side_effects` e `live_window_capture_returns_bounded_bgra_frame_without_input` usando `cargo test --locked`. A etapa de lifecycle da #2060 terminou `success`; portanto ambos os testes ao vivo passaram no runner Windows 11 ARM64.
- O smoke WGC valida um quadro BGRA bounded, stride e byte length, sem chamadas de APIs de input/mutação. Isso é evidência real em ARM64, mas ainda não é uma validação 2/2 da PR: o job x64 segue em execução.
- Artefatos de Cargo.lock das runs #2059 e #2060 foram comparados byte a byte: idênticos, 169.346 bytes cada, SHA-256 `0a877e3117fa0c1281067745d756dd0fc3057b64feeb80ae45a033417829e267`, 668 packages. O lock permanece não versionado na branch funcional; estabilidade do artifact não substitui teste com lock commitado.
- Três bloqueios estáticos continuam abertos na implementação: validar `row_pitch * height <= depth_pitch` com checked arithmetic antes de `as_raw_buffer()`; propagar cancelamento para os waits e para a cópia/readback do frame; manter stop/join WGC fora do worker COM/UIA com política terminal para teardown não concluído.
- O estado de aceitação da M0013 permanece `IN_PROGRESS`, 0/6 AC `PASS` e 6/6 `NOT_VERIFIED`. Não promover AC apenas pelo sucesso do runner ARM64; aguardar o job x64 e fechar os bloqueios técnicos com evidência no SHA exato.
- Nenhum commit funcional foi enviado enquanto #2059/#2060 estavam ativos. `main` não foi alterada; PRs #42 e #40 permanecem Draft e sem merge.

Próximo gate: consultar a conclusão final de #2059/#2060; se o job x64 da PR passar, incorporar o Cargo.lock autêntico e executar a validação `--locked` com o lockfile versionado. Depois corrigir os três bloqueios em commits funcionais controlados e reexecutar UIA + WGC smoke em x64 e ARM64.


## Correção após conclusão dos jobs x64 #2059/#2060 — 2027-01-02

**Atualização posterior à captura Windows 11 ARM64 registrada acima.** O runner Windows x64 terminou com falha nos dois runs; o resultado ARM64 continua válido somente para o seu ambiente.

- **#2059 / push / run 53302893166: FAILURE** no step integrado 8, Validate toolchain, smoke crate, workspace, and native window lifecycle. O smoke UIA vivo passou: PID 1608, 19 elementos limitados, sem input APIs. O smoke WGC falhou ao solicitar o frame e retornou DesktopAdapterFailure::Unsupported.
- **#2060 / pull_request / run 53302899102: FAILURE** no job Windows x64. O smoke UIA vivo passou: PID 4592, 19 elementos limitados, sem input APIs. O smoke WGC falhou com o mesmo Unsupported. A conclusão global do run #2060 é FAILURE, apesar do job Windows 11 ARM64 / target x64 ter concluído SUCCESS e passado UIA + WGC.
- Assim, existem duas reproduções independentes de WGC Unsupported nos runners x64 (#2059 e #2060), e uma execução positiva no Windows 11 ARM64 (#2060). Não generalizar o resultado ARM64 para x64 nem declarar WGC cross-environment validado.
- **Diagnóstico exato permanece aberto:** o helper Capri map_wgc_start_error converte em DesktopAdapterFailure::Unsupported três variantes distintas: GraphicsCaptureApiError::Unsupported, CursorConfigUnsupported e SecondaryWindowsUnsupported. O log do teste expõe somente o valor mapeado; não identifica qual variante ocorreu.
- A documentação upstream de windows-capture 2.1.0 descreve Unsupported como API WGC indisponível no OS, e as variantes de cursor/secondary windows como opções não suportadas pelo build/plataforma. A resolução verifica presença das propriedades WinRT e, com UnsupportedOptionPolicy::Error, retorna a variante específica se a propriedade solicitada não existir. Fontes: https://docs.rs/crate/windows-capture/2.1.0/source/src/graphics_capture_api.rs e https://docs.rs/crate/windows-capture/2.1.0/source/src/settings.rs.
- A configuração Capri solicita explicitamente WithoutCursor e SecondaryWindowSettings::Exclude, com UnsupportedOptionPolicy::Error. **Não** trocar para UnsupportedOptionPolicy::Skip nem para defaults que possam capturar cursor/janelas secundárias: isso relaxaria os limites de privacidade/escopo do frame.
- Próxima investigação funcional, após terminar a CI #2061: preservar a categoria exata do erro (diagnóstico estático e sem conteúdo da janela/provider), confirmar propriedades e capacidade WGC no OS/build do runner x64, e testar o target Windows 10 22H2. Só então decidir entre requisito de ambiente e incompatibilidade real da implementação.
- #2061 / run 53304520910, PR event, foi disparado pelo commit documental 9099b4010da6ccf51f92c0ca118a8240fde9f389 na branch funcional. Compare 74ff4883... → 9099b401 confirma um commit com sete arquivos somente documentais e nenhum arquivo Rust, manifest ou workflow. #2061 permanecia IN_PROGRESS na última observação; os dois jobs x64 e Windows 11 ARM64 estavam ativos.
- Os três bloqueios previamente identificados continuam: validação row_pitch * height <= depth_pitch antes de as_raw_buffer(); cancelamento propagado/pollado em toda a cadeia; shutdown/join de WGC confinado ao supervisor, com falha terminal limitada.
- Cargo.lock: artifacts #2059/#2060 seguem idênticos (169.346 bytes; SHA-256 0a877e3117fa0c1281067745d756dd0fc3057b64feeb80ae45a033417829e267, 668 packages). O lock ainda não foi versionado; não o incorporar até a conclusão dos runs ativos e reconciliação do SHA atual.
- M0013 permanece IN_PROGRESS, 0/6 AC PASS, 6/6 NOT_VERIFIED. R10 (cópia row-by-row/padding) continua corrigido; não fechar o requisito de captura enquanto o caminho WGC x64 falhar.


## Revisão do gate Windows Server 2022 e execução #2063 — 2027-01-02

- O environment log do run #2059 confirma: Windows Server 2022 Datacenter, DisplayVersion 21H2, build 20348, Edition ServerDatacenter, arquitetura AMD64, ImageOS win22, ImageVersion 20261213.394.1. O job x64 de #2060 também usou o label windows-2022. Portanto a detecção introduzida em ddb662 corresponde ao runner observado, não a uma inferência genérica de sistema.
- Commit funcional ddb662536b3545d95dd822c38e2e81f503481b24 altera somente windows_computer_use.rs (teste) e scripts/dev/validate-windows.ps1 (harness): define CAPRI_CI_EXPECT_WGC_UNSUPPORTED=1 somente no Windows Server 2022 Datacenter / build 20348 / ImageOS win22; a variável é restaurada em finally. O comportamento/runtime de captura não mudou.
- O teste passa a aceitar DesktopAdapterFailure::Unsupported nesse ambiente específico. O job Windows 11 ARM64 não define a variável; lá a captura de um frame BGRA real continua obrigatória.
- Revisão crítica: a exceção é limitada ao runner correto e mantém o adapter fail-closed, mas o mapeamento Capri ainda reúne Error::Unsupported, CursorConfigUnsupported e SecondaryWindowsUnsupported em DesktopAdapterFailure::Unsupported. Logo, o gate ainda aceita qualquer uma das três condições e não prova que GraphicsCaptureSession.IsSupported() retornou false especificamente.
- Microsoft Learn lista GraphicsCaptureSession.IsSupported como o método que retorna true quando captura está disponível no dispositivo; build 20348 está na tabela de builds aplicáveis. Isso não prova que o dispositivo virtual/sessão do runner oferece captura, mas impede afirmar que “Windows Server 2022 não suporta WGC” como regra geral. Fontes: https://learn.microsoft.com/en-us/uwp/api/windows.graphics.capture.graphicscapturesession.issupported e https://learn.microsoft.com/en-us/uwp/api/windows.graphics.capture.graphicscapturesession.
- A referência windows-capture 2.1.0 separa API Unsupported de configurações cursor/secondary windows não suportadas; SessionOptions verifica as propriedades WinRT e UnsupportedOptionPolicy::Error propaga a variante específica. Sources: https://docs.rs/crate/windows-capture/2.1.0/source/src/graphics_capture_api.rs e https://docs.rs/crate/windows-capture/2.1.0/source/src/settings.rs.
- Parecer: manter a exceção apenas para o runner Server 2022 enquanto o job Windows 11 exige frame real é aceitável como política de CI específica de ambiente, sem alterar runtime. Para fechar a lacuna de evidência, adicionar classificação de erro sem dados sensíveis (ApiUnavailable, CursorConfigUnsupported, SecondaryWindowsUnsupported, etc.) e teste que prove que somente API-level Unsupported pode satisfazer essa condição de CI. Não usar UnsupportedOptionPolicy::Skip: isso pode desativar a garantia de cursor oculto e exclusão de janelas secundárias.
- CI #2061 / run 53304520910 foi cancelado antes da etapa de validação: os dois jobs começaram setup, mas o bootstrap foi cancelado no x64 e a validação/teste foi cancelada no ARM64; captura e upload ficaram skipped/failed secundariamente. O cancelamento ocorreu depois da chegada do commit ddb662.
- CI #2063 / run 53304799721 foi iniciada em HEAD ddb662536b3545d95dd822c38e2e81f503481b24. Na última consulta, os dois jobs estavam in_progress: x64 em Bootstrap generated Cargo.lock (temporary), ARM64 em Test and build Capri x64 on Windows 11 ARM64. Nenhum resultado do novo gate deve ser antecipado.
- M0013 continua IN_PROGRESS, 0/6 AC PASS e 6/6 NOT_VERIFIED. Não fechar WGC com base só no pass condicionado do Server 2022; o frame real do Windows 11 deve continuar obrigatório e os critérios devem ser avaliados individualmente.


## Reconsulta CI #2063, lockfile e refinamento da revisão técnica — 2027-01-02

- CI #2063 / run 53304799721, HEAD ddb662536b3545d95dd822c38e2e81f503481b24, continuava IN_PROGRESS na última consulta: Windows Server 2022 x64 no step integrado de validação; Windows 11 ARM64 no build/teste x64. APIs de logs retornavam BlobNotFound enquanto os jobs estavam ativos. Sem resultado final para declarar.
- Artifact de Cargo.lock #2063: ID 18468970496. Extraído para inspeção. SHA-256 `0a877e3117fa0c1281067745d756dd0fc3057b64feeb80ae45a033417829e267`, 169.346 bytes. Comparado byte a byte, idêntico aos arquivos #2059 e #2060 (e à série #2051/#2053). Cinco execuções independentes agora confirmam o mesmo conteúdo de lock gerado. Ainda não está versionado no branch funcional; isso não substitui `cargo --locked` contra o arquivo do repositório.
- Código de captura — `copy_bgra_frame` valida formato, dimensões e `row_pitch >= stride`, mas chama `buffer.as_raw_buffer()` antes de comparar o tamanho calculado com `depth_pitch`. `pack_bgra_rows` só verifica o comprimento depois de receber a slice; isso é tarde demais para proteger a construção da slice upstream. Correção: helper puro com checked_mul de `row_pitch * height`, comparação com `depth_pitch` e limite máximo de staging antes da chamada a `as_raw_buffer()`; testes para overflow, pitch insuficiente, depth insuficiente e staging acima do limite.
- Cancelamento — `submit()` já polla a resposta pública a cada 50 ms e cancela o contexto/fecha o adapter no timeout. Entretanto, o ramo `WorkerCommand::Capture` espera no `capture_result.recv_timeout(remaining)` uma vez, e `capture_one_frame` espera no `frame_receiver.recv_timeout(remaining)` uma vez. `CaptureFlags` não contém contexto cancelável e a cópia por linha não checa cancelamento. Propagar clone de `ObservationContext` para callback e cópia; pollar os dois receivers em intervalos limitados; checar contexto antes/depois de readback e em cada row; zeroizar saída parcial ao abortar.
- Shutdown — a implementação atual já coloca `CaptureControl::stop()`/`wait()` no thread supervisor `capri-window-capture-supervisor`, fora do worker COM/UIA. Corrigir a descrição anterior: não existe join WGC no worker COM; o risco remanescente é a chamada síncrona de join poder bloquear o supervisor. O caller e worker COM devem observar timeout/cancelamento, marcar adapter terminalmente indisponível e não iniciar novos supervisors. Um supervisor bloqueado pode sobreviver ao prazo; não há join cancelável seguro exposto pelo wrapper.
- WGC capability gate — o commit ddb662 limita o tratamento de `Unsupported` ao Windows Server 2022 build 20348/ImageOS win22. Porém o enum público do adapter ainda agrupa API Unsupported, CursorConfigUnsupported e SecondaryWindowsUnsupported. Melhor refinamento: manter categorias separadas no `DesktopAdapterFailure` (p.ex. API indisponível vs requisito de cursor/janelas secundárias não suportado); o sinal de CI para a API ausente deve aceitar exclusivamente a variante API-level. Configuração de cursor/janelas secundárias deve continuar fail-closed.
- Estado: #2059/#2060 x64 falharam em WGC live após UIA live passar; #2060 ARM64 passou UIA e frame real WGC; #2061 cancelado; #2063 em andamento. M0013 permanece IN_PROGRESS, 0/6 AC PASS, 6/6 NOT_VERIFIED.


## Follow-up do commit d447cdb e CI #2065 — 2027-01-02

- A cabeça da PR #42 avançou para `d447cdb3913dedd0d87ebe8a7ccb718f1add24d0` (`fix(M0013): distinguish WGC option failures from API availability`). O diff é estrito a `crates/capri-application/src/computer_use.rs` e `crates/capri-infrastructure/src/windows_computer_use.rs`.
- O novo `DesktopAdapterFailure::CaptureOptionUnsupported` diferencia as cinco opções rejeitadas: cursor, borda, janelas secundárias, intervalo mínimo de atualização e regiões sujas. `map_wgc_start_error` agora deixa `DesktopAdapterFailure::Unsupported` reservado à variante upstream `Error::Unsupported` da inicialização WGC; teste unitário cobre as cinco variantes de opções. Isso mantém as opções obrigatórias fail-closed e evita que a exceção do Server 2022 aceite aquelas falhas.
- **Ainda existe uma colisão no gate:** `copy_bgra_frame` também retorna `DesktopAdapterFailure::Unsupported` quando `frame.color_format() != Bgra8`. Como o teste live aceita o mesmo `Unsupported` quando `CAPRI_CI_EXPECT_WGC_UNSUPPORTED=1`, um frame real em formato inesperado poderia ser confundido com indisponibilidade da API. Próxima correção recomendada: introduzir categoria própria `FrameFormatUnsupported` (ou equivalente) e teste puro para a política; somente `Error::Unsupported` de `map_wgc_start_error` poderá satisfazer o gate do host Server 2022.
- A tentativa #2063 / run `53304799721` foi cancelada devido ao commit d447cdb; os testes de validação foram cancelados antes de um resultado. A falha de upload de screenshot nesse run é secundária ao passo de captura ter sido skipped após cancelamento; não é evidência de falha de captura em execução normal.
- A nova CI #2065 / run `53305735861` começou em HEAD d447cdb. Na última consulta (2027-01-02, aproximadamente 10:49 BRT), x64 estava em Bootstrap generated Cargo.lock (temporary), e Windows 11 ARM64 em Install Rust 1.100.1 and x64 target. Não havia conclusão ou artifacts ainda.
- Cargo.lock do artifact #2063 (ID 18468970496) foi extraído e comparado byte a byte com #2059/#2060: idênticos, 169.346 bytes, SHA-256 `0a877e3117fa0c1281067745d756dd0fc3057b64feeb80ae45a033417829e267`. A versão continua ainda não commitada na branch funcional.
- `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`. PR #42 continua Draft; PR #40 continua Draft.
- Três correções funcionais ainda aguardam implementação após a CI ativa: (1) validar checked `row_pitch * height` contra `depth_pitch` e o limite de staging antes de `as_raw_buffer()`; (2) propagar cancelamento/polling no receiver do worker, receiver do frame, callback e cópia linha a linha; (3) classificar o formato de frame separadamente do erro de API para gate Server 2022. O join WGC já ocorre no supervisor separado do worker COM/UIA; manter assim, com adapter terminalmente indisponível se o supervisor não terminar.
- M0013 permanece `IN_PROGRESS`, 0/6 AC `PASS`, 6/6 `NOT_VERIFIED`.


## Artifact Cargo.lock da CI #2065 — 2027-01-02

- Run #2065 / 53305735861, HEAD funcional d447cdb3913dedd0d87ebe8a7ccb718f1add24d0, permanece IN_PROGRESS na última consulta: job Windows x64 na etapa integrada de lifecycle; job Windows 11 ARM64 no teste/build x64.
- Artifact #2065 ID 18469092703 foi baixado e extraído. `Cargo.lock`: 169.346 bytes, 668 pacotes, SHA-256 `0a877e3117fa0c1281067745d756dd0fc3057b64feeb80ae45a033417829e267`.
- Comparação byte a byte confirma identidade com artifacts #2059, #2060 e #2063; as versões anteriores #2051 e #2053 também tinham o mesmo hash. Cinco gerações independentes da sequência atual repetem a mesma resolução.
- A reprodutibilidade do lock está demonstrada no artifact; o arquivo não está commitado em `mission/M0013-uia-read-only-inspection`. Próximo passo depois de #2065: incorporar o Cargo.lock autêntico gerado pelo Cargo, validar os comandos `--locked` com o arquivo versionado, depois remover os passos temporários de geração e bootstrap do workflow. Não atualizar funcionalidade antes de a execução atual concluir.


## M0013-R12 — Read-only observation is not wired into desktop/model flow

- State: OPEN; mission-completeness blocker.
- The M0013 task list explicitly requires exposing observations to the model as untrusted data.
- The Domain contracts, Application `ReadOnlyDesktopService`, and Infrastructure Windows adapter are exported from their crates, but the desktop entry points `apps/capri-desktop/src/lib.rs` and `apps/capri-desktop/src/main.rs` contain no references to `computer_use`, `ReadOnlyDesktopService` or `WindowsReadOnlyDesktopAdapter` at functional HEAD `d447cdb3913dedd0d87ebe8a7ccb718f1add24d0`.
- Live smoke tests instantiate the adapter directly; they prove UIA/WGC behavior but not end-to-end delivery to an agent/model, untrusted-data envelope, GPUI path, serialization redaction or no-persistence behavior.
- Required closure: compose the adapter/service in the correct desktop boundary off the GPUI thread; expose observations as explicitly untrusted tool/model data; enforce redaction/size limits at serialization; prove no default disk/log/telemetry persistence; add end-to-end integration test adapter → service → untrusted observation consumer. Do not move this requirement into M0014.


## Errata AC-M0013-01 — read-only smoke versus GUI lifecycle (2027-01-02)

O job Windows x64 executa `-UiaReadOnlySmoke` sem `-ScreenshotPath`, e nesse caminho roda apenas os testes live UIA/WGC. O job Windows 11 ARM64 chama `test-window-lifecycle.ps1` com ambos `-UiaReadOnlySmoke` e `-ScreenshotPath`: os testes read-only ocorrem primeiro; depois o bloco de screenshot ativa/redimensiona a janela e navega com Tab/Enter. Essa automação posterior é do lifecycle do shell e não é chamada pelo adapter, mas significa que o job ARM64 inteiro não pode ser descrito como “sem input”. Manter essa distinção em AC-01; recomendada uma etapa separada para o smoke read-only sem screenshot/navegação.
