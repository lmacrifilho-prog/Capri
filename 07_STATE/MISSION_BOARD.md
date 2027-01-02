# Quadro de missões — Capri

**Atualizado:** 2027-01-02 (America/Sao_Paulo)  
**Main:** `4940282a88f95b113654cf379df26d96cdd484f2` (inalterada). **Branch M0008:** `mission/M0008-conversation-context-history`. **Branch M0009:** `mission/M0009-controlled-tool-execution` (inclui M0010 pelo merge commit `d8e39f2d8d917e51c3e9d94e2aceb7a38fa22c43`). **Branch M0010:** `mission/M0010-skill-system`. **Branch M0011:** `mission/M0011-agent-orchestration`. **Branch ativa M0013:** `mission/M0013-uia-read-only-inspection` (PR #42, Draft; empilhada na integração limpa M0013/M0009).  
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
| **M0013** | **P04** | **IN_PROGRESS** | **4/6 AC PASS; 2/6 NOT_VERIFIED; CI #2066/#2067 2/2 SUCCESS; R5/R7/R9/R11 pendentes; PR #42 Draft** | M0003, M0004, M0009 — DONE por evidência |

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


## M0013 — fotografia após correção da dependência UIA (2027-01-01)

- **Ativa:** M0013, `IN_PROGRESS`, 0/6 AC PASS e 6/6 NOT_VERIFIED. Dependências M0003, M0004 e M0009 permanecem concluídas; M0012 não é dependência e não foi reaberta.
- **Branch:** `mission/M0013-uia-read-only-inspection`; código HEAD validado pela CI em curso: `a2ad3e611dc80e57732e24240ef2fd39512d88f2`. PR #42 permanece aberta e Draft, base `mission/M0013-computer-use-read-only-isolated`.
- **CI #1986:** FAILURE 2/2 no SHA anterior `695ffeb4bb97c86d084feec2026eaff3af9ced2e`; ambos os jobs falharam em `uiautomation 0.25.1` com `E0432 unresolved import crate::inputs`. Nenhum teste de workspace, Clippy ou captura foi concluído nesse run.
- Errata: o SHA `a2ad3e6` NÃO habilitou a feature `input`; o manifesto continuou com `default-features = false`. O erro `crate::inputs` levou à migração para `vendor/uiautomation 0.25.2`, subconjunto read-only sem feature `input` e sem módulo público `inputs`.
- **Risco de segurança:** o vendor local mantém módulos de input/pattern/eventos e métodos de foco/mutação compilados fora; a nova guarda PowerShell de arquitetura valida essa restrição. O vendor contém internals `unsafe` de COM herdados do upstream e permanece isolado na Infrastructure.
- Evidência detalhada: `07_STATE/EVIDENCE/M0013/CI-RUN-1986-AND-1989-STATUS-2027-01-01.md`. CI anteriores #1964 e #1965 são válidas somente para seus SHAs anteriores; não validam UIA atual.


## Atualização após correção estrutural do adapter — 2027-01-01

**Código/CI observado:** branch `mission/M0013-uia-read-only-inspection`; código `a1e68a02963f33dc831c06a52119ee69b3044c9e`; HEAD da branch incluindo ajuste do workflow `43a7a9b6f1537dd411b2effa025985563953abcf`. PR #42 permanece aberta e Draft, base `mission/M0013-computer-use-read-only-isolated`. `main` não foi alterada e permanece `4940282a88f95b113654cf379df26d96cdd484f2`.

- CI #1988 / run `53218273215`, no SHA `a2ad3e611dc80e57732e24240ef2fd39512d88f2`, falhou no `cargo check` por 26 erros em `windows_computer_use.rs`: helpers UIA estavam posicionados dentro do `impl ReadOnlyDesktopPort`, criando itens sem correspondência no trait e duplicando `inspect_window`. Esse erro antecede o commit de correção.
- Correção em `a1e68a0`: helpers movidos para escopo de módulo; o impl contém somente os três métodos definidos pelo port. Comentário de topo atualizado para refletir a inspeção UIA implementada e a captura ainda Unsupported.
- Ainda em `a1e68a0`, a leitura de metadados agora consulta `is_password()` antes de AutomationId e Name; em controles password ambos são omitidos, e erro do provider encerra a inspeção sem consultar esses valores.
- Ajuste de workflow em `43a7a9b`: remove a emissão de Base64 grande no log e publica `Cargo.lock` gerado como artefato `capri-generated-cargo-lock-<run_id>` após bootstrap. Não há Cargo.lock versionado confirmado neste snapshot.
- CI #2001 / run `53218800697`, evento pull_request, SHA `43a7a9b`: **in_progress** na última consulta. Windows 11 ARM64 job `164804342574` estava em `Test and build Capri x64 on Windows 11 ARM64`; Windows x64 job `164804343100` estava em `Bootstrap generated Cargo.lock (temporary)`. Conclusões dos jobs: ainda inexistentes. Nenhum artefato havia sido listado.
- CI #2000 / run `53218795182`, evento push, mesmo SHA: job x64 `164804395039` em bootstrap do lockfile; job Windows GUI foi skipped por evento push. Não tratar o run push como validação GUI.
- PR #42 continua Draft. Testes Cargo locais: **NÃO EXECUTADOS**; workspace não está montado. Não declarar testes, compilação ou GUI smoke PASS neste snapshot.
- Risco residual: confirmar a API pública do vendor por testes e manter a guarda arquitetural automatizada. O vendor ainda contém `unsafe` COM interop interno; não confundir `forbid(unsafe_code)` dos crates Capri com ausência de unsafe na dependência.
- Estado de M0013: `IN_PROGRESS`, **0/6 AC PASS; 6/6 NOT_VERIFIED**. Não mesclar, não alterar `main`, não promover PR Draft e não reabrir missões concluídas.


## Estado operacional atualizado — CI #2006 a #2010 (2027-01-01)

- HEAD consultado: `aa14cb3ff65a9b2775b74bcb0c5f30564636d9a8`; PR #42 permanece aberta/Draft, base `mission/M0013-computer-use-read-only-isolated`. `main` continua `4940282a88f95b113654cf379df26d96cdd484f2`, sem alteração.
- O vendor atual é `vendor/uiautomation 0.25.2`, path dependency de `capri-infrastructure`, excluído do workspace root. A feature upstream `input` não está declarada nem habilitada; `lib.rs` publica apenas `core`, `errors`, `filters`, `types` e `variants`. 27 métodos mutáveis/foco/eventos permanecem sob `#[cfg(any())]`.
- CI #2006 / run `53219462136`, SHA `5f3d5b8a2a74b92ed0878c8f9a6ad428cd7c7fd2`: `cargo check --workspace --all-targets --locked` passou no Windows x64; o run falhou em `cargo fmt --all -- --check` ao formatar fonte upstream do vendor. Clippy e testes workspace não foram alcançados. Toolchain smoke isolado passou 1/1.
- CI #2008 / run `53220008611`, SHA `09bf32d1141bec084b09fe93beaa1508f4946383`: falhou 2/2 no mesmo `cargo fmt --all`, com diffs em `vendor/uiautomation/src/variants.rs`. O step de GUI/build falhou antes da captura; screenshot não foi gerado.
- Commit `aa14cb3ff65a9b2775b74bcb0c5f30564636d9a8` adicionou `#[rustfmt::skip]` aos módulos do vendor para preservar o formato upstream. CI #2009 (push, run `53220501018`) e #2010 (PR, run `53220506364`) estão em andamento nesse SHA; x64 ainda no bootstrap do Cargo.lock e job GUI instalando toolchain na última consulta.
- Um guard PowerShell de arquitetura está preparado para verificar que módulos de input não sejam exportados e que os 27 métodos mutáveis/foco/eventos continuem compilados fora; a validação do guard depende de commit e CI posterior.
- O vendor contém `unsafe` interno de COM herdado do upstream; os crates Capri mantêm `forbid(unsafe_code)`. Não descrever o repositório inteiro como sem `unsafe`; manter a dependência isolada e revisada.
- Testes Cargo locais NÃO EXECUTADOS; workspace não montado. M0013 continua `IN_PROGRESS`, **0/6 AC PASS, 6/6 NOT_VERIFIED**.

## Atualização operacional — CI #2015/#2016 Windows (2027-01-01)

- Snapshot validado: `ef22da26320a66c538889427577f93fc976c091a`, branch `mission/M0013-uia-read-only-inspection`, PR #42 aberta/Draft.
- CI #2016: job GUI Windows 11 ARM64 SUCCESS. Formatação, Clippy com `-D warnings`, testes workspace e build Release passaram no step de build. Total reportado: 311 testes aprovados, 0 falhas. Smoke nativo de três cenários (shell, Skills review, Agents recovery) e upload de capturas passaram.
- Evidência: `07_STATE/EVIDENCE/M0013/CI-RUN-2015-2016-WINDOWS-2027-01-01.md`, artifact 18434457735.
- Job Windows x64 independente da #2016 ainda estava em andamento na última consulta; CI global não declarada verde.
- O smoke GUI não comprova a capability de inspeção UIA em janela externa; `capture_window` continua `Unsupported`. Foreground activation foi negada pelo runner, mas a captura do HWND validado via PrintWindow passou.
- M0013 continua `IN_PROGRESS`, **0/6 AC PASS; 6/6 NOT_VERIFIED**. Não alterar `main`, não mesclar e não reabrir missões concluídas.

## M0013 — fotografia remota reconciliada (2027-01-02)

- HEAD de código na branch ativa: `937aa427aaa58be6f7bf734490a22241911d36e8`; `main` continua `4940282a88f95b113654cf379df26d96cdd484f2`.
- PR #42 aberta/Draft, base `mission/M0013-computer-use-read-only-isolated`; não alterar estado Draft e não mesclar.
- CI #2033 / run `53227960587`: 2/2 SUCCESS no HEAD anterior `bda2a7f`; validação inclui build/testes e smoke UIA no Windows 11.
- CI #2036 / push no HEAD `937aa42` permanecia em andamento no job x64. #2037 / PR tentativa 1 foi cancelada durante compilação sem erro de compilador observado; tentativa 2 reiniciou o job Windows 11 GUI ID `165062815702`, enquanto o job x64 `165062817358` permaneceu cancelled. Aguardar os estados finais.
- Commits novos: `5be095c` amplia invariantes de snapshot password; `937aa42` testa que os getters de AutomationId/Name não são invocados para password.
- Cargo.lock versionado não inclui `uiautomation 0.25.2`; CI o regenera temporariamente. Risco M0013-R7 aberto.
- `capture_window` continua `Unsupported`; OCR e UI GPUI do observer permanecem pendentes. M0013 continua 0/6 AC PASS e 6/6 NOT_VERIFIED. Evidência: `07_STATE/EVIDENCE/M0013/CI-RUN-2032-2037-AND-PASSWORD-PRIVACY-2027-01-02.md`.



## Errata operacional — concorrência CI e filtros Markdown (2027-01-02)

- Os commits Markdown de continuidade dispararam sucessivos eventos PR (#2038–#2045), pois o filtro antigo !**.md não excluía todos os caminhos aninhados. O grupo com cancel-in-progress: true cancelou/substituiu as execuções anteriores; isso também substituiu o push #2036. Não houve erro de compilador observado nesses cancelamentos.
- Corrigido em .github/workflows/windows-ci.yml, commit 353e4023b90e91f51be19c323484f67b7740d89a: exclusões !*.md e !**/*.md adicionadas para push/PR; docs/UI_DESIGN_SYSTEM.md continua explicitamente incluído.
- Branch HEAD 353e402; código Capri 937aa42; main inalterada; PR #42 Draft.
- #2046 push e #2047 PR estavam in_progress na última consulta. #2047 inclui Windows 11 GUI; consultar resultados finais.


## Fechamento de CI desta sessão — atualização final 2027-01-02

- Branch HEAD documental: 5769bdccd2c4f79b1e9b98c1c9aa5ab277cfc896. O código Capri continua em 937aa427aaa58be6f7bf734490a22241911d36e8; workflow atualizado em 353e4023b90e91f51be19c323484f67b7740d89a.
- CI #2047 / run 53300039468, PR event, HEAD 353e402: terminou cancelled em ambos os jobs. A compilação/teste foi cancelada antes da validação do workspace; captura ficou skipped; upload reportou ausência do artefato como consequência. Nenhum erro de compilador/teste foi observado antes da interrupção.
- CI #2046 / run 53300033045, push event, HEAD 353e402: continuava in_progress no job Windows x64, na etapa “Validate toolchain, smoke crate, workspace, and native window lifecycle”; job GUI skipped pelo evento push. Não há resultado final para registrar.
- Commit documental 5769bdc, feito após a correção dos paths, não gerou novo workflow. Isso confirma que as exclusões !*.md e !**/*.md corrigiram os disparos por Markdown aninhado.
- Resultado global: a CI do código 937aa42 permanece NOT_VERIFIED neste ciclo; #2033 anterior (bda2a7f) passou 2/2, mas não cobre os dois commits de privacidade. Não classificar os runs cancelados como falha do código nem como sucesso.


## M0013 — atualização de execução / CI #2060 (2027-01-02)

- O job Windows 11 ARM64/x64 do run #2060 foi concluído SUCCESS no SHA de código `74ff48830147f95ae035d8797f809e66c23f5b4a`; evidência detalhada em `07_STATE/EVIDENCE/M0013/CI-RUN-2060-WIN11-UIA-WGC-2027-01-02.md`.
- Validações aprovadas: check, fmt, Clippy `-D warnings`, 317 testes workspace sem falhas (2 ignored), build Release; ambos os testes vivos Computer Use executados separadamente passaram.
- UIA inspecionou 19 elementos no alvo vivo. WGC devolveu 1 frame BGRA8 1026×752 com 3.086.208 bytes. O processo encerrou limpo com ExitCode=0.
- O primeiro screenshot usa PrintWindow porque o runner recusou foreground activation. O harness de UIA/WGC executa antes do teste de navegação de shell; Tab/Enter posteriores pertencem à verificação de navegação, não ao adapter.
- CI #2060 ainda não concluiu porque o job Windows x64 permanece in_progress; #2059 push também aguarda x64. Não registrar CI global como SUCCESS.
- O defeito R10 da cópia BGRA sem padding está corrigido: helper row-by-row com checked arithmetic, validação do row pitch/buffer e testes de entrada tight, padded e truncated; unitários e live WGC passaram. Estado: CLOSED.
- R1 permanece OPEN até validação x64 e conclusão da integração/capability; R2 permanece OPEN até relatório direto de ausência de side effects; R7 continua OPEN até versão lockfile; R9 continua OPEN até revisão completa de dependências.
- Estado da missão: IN_PROGRESS, 0/6 AC PASS, 6/6 NOT_VERIFIED.


## M0013 — atualização após CI #2064/#2065 (2027-01-02)

- HEAD de código: d447cdb3913dedd0d87ebe8a7ccb718f1add24d0; PR #42 aberta/Draft. main inalterada: 4940282a88f95b113654cf379df26d96cdd484f2.
- CI #2065 Windows 11 ARM64: SUCCESS. Build, Clippy, fmt, testes e smoke vivo UIA/WGC passaram; UIA observou 19 elementos e WGC devolveu frame 1026×752 BGRA8 (3.086.208 bytes). Screenshot/resize/DPI e encerramento limpo também passaram. Artefato GUI 18469855207.
- CI #2064 e job x64 de #2065: FAILURE porque o runner Windows Server 2022 executou WGC e a API recusou opções obrigatórias (CaptureOptionUnsupported). Não houve falha de Rust compile, Clippy ou testes workspace antes do smoke.
- Corrigir divisão de ambiente: x64 Server 2022 executa UIA somente; Windows 11 executa UIA+WGC num processo sem screenshot/input harness e navegação/screenshots em processos separados.
- Workflow corrige coleta do vendor UIA para copiar vendor/uiautomation 0.25.2, não procurar cache 0.25.1.
- R10 fechado. R7 permanece aberto até versionar Cargo.lock e validar --locked; R9 supply chain transitive audit aberta; R11 aberto por recriação interna do WGC FramePool em resize.
- M0013 continua IN_PROGRESS, 0/6 AC PASS, 6/6 NOT_VERIFIED. Nenhuma alteração em main, merge ou promoção da PR.


## M0013 — reconciliação vigente após CI #2066/#2067 (2027-01-02)

- Evidência autoritativa: `07_STATE/EVIDENCE/M0013/CI-RUN-2066-2067-2027-01-02.md`; handoff correspondente em `07_STATE/HANDOFFS/HANDOFF_M0013_CI_2066_2067_2027-01-02.md`.
- Código validado no SHA `d9eb02b087f00cc87e6946ae8254b692e7a89b9b`; `main` segue `4940282a88f95b113654cf379df26d96cdd484f2`; PR #42 aberta/Draft e não mesclada.
- #2066 push Windows x64 SUCCESS; #2067 PR Windows x64 + Windows 11 GUI SUCCESS. 320 testes pass, 0 fail, 2 ignored, em cada matriz principal; WGC live executado separadamente no Windows 11 e passou.
- UIA live retornou 19 elementos; WGC live retornou 1 frame BGRA8 1026×752 / 3.086.208 bytes. Observer separado de screenshot/navegação e sem input API.
- Guard arquitetural passou, incluindo fronteiras em camadas, view GPUI sem I/O direto, crates first-party `forbid(unsafe_code)`, UIA vendor sem export de módulos input e 32 métodos mutáveis/foco/eventos compilados fora.
- Lockfile gerado por Cargo reproduzido em #2066/#2067: 169.346 bytes, SHA-256 `0a877e3117fa0c1281067745d756dd0fc3057b64feeb80ae45a033417829e267`; ainda não versionado.
- Estado de risco atualizado: R1 CLOSED; R2 CLOSED; R6 CLOSED; R10 CLOSED. R5 permanece mitigado aguardando fixture password real; R7 OPEN (lockfile), R9 OPEN (auditoria supply-chain), R11 OPEN (recriação interna do WGC FramePool sem teto imposto antes da alocação).
- M0013 mantém IN_PROGRESS, 0/6 AC PASS e 6/6 NOT_VERIFIED. Não converter sucesso do CI geral em aprovação automática dos critérios; produzir evidências individuais AC-01..06.
- Próximas prioridades: R11 primeiro; depois versionar lockfile exato do Cargo e validar `--locked`; concluir R9; fixture password e matriz individual dos ACs.


## M0013 — decisão individual dos ACs (2027-01-02)

- Resultado: **4/6 PASS, 0 FAIL, 2 NOT_VERIFIED**.
- PASS: AC-02 (identidade/revalidação de alvos), AC-03 (falhas explícitas), AC-05 (capability sem mutação) e AC-06 (testes/guard de inacessibilidade).
- NOT_VERIFIED: AC-01 (falta medição before/after independente do estado externo da fixture) e AC-04 (retenção, ausência de egress/persistência e integração GPUI/model sem prova end-to-end).
- Fichas individuais: `07_STATE/EVIDENCE/M0013/AC-M0013-01.md` a `07_STATE/EVIDENCE/M0013/AC-M0013-06.md`.
- M0013 permanece IN_PROGRESS. R5/R7/R9/R11 continuam pendentes. Nenhuma missão concluída foi reaberta.


## Retomada operacional — CI #2077 e CR-0001 (2027-01-02)

- Repositório oficial: `lmacrifilho-prog/Capri`. Branch M0013: `mission/M0013-uia-read-only-inspection`; HEAD documental: `948c5399d2d3add9b92cae9b7f4b55ab4a09bb9e`. `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`, sem alteração.
- PR #42 permanece aberta/Draft, base `mission/M0013-computer-use-read-only-isolated`, sem merge.
- CI #2077 / run `53312682477`, evento `pull_request`, HEAD `948c5399d2d3add9b92cae9b7f4b55ab4a09bb9e`: no snapshot de 2027-01-02 14:46:20 UTC, status `in_progress`, sem conclusão. Windows x64 job `165103195112`: bootstrap de Cargo.lock e upload do artefato concluídos; validação de toolchain/workspace/lifecycle em andamento. Windows 11 GUI job `165103195405`: toolchain e cross-linker configurados; teste/build em andamento; smoke UIA/WGC e screenshots ainda pendentes.
- Não classificar #2077 como PASS/FAIL enquanto a execução não terminar. CI #2066/#2067 continua sendo evidência válida apenas para o SHA de código `d9eb02b087f00cc87e6946ae8254b692e7a89b9b`; #2077 é a validação corrente do HEAD documental.
- M0013 permanece `IN_PROGRESS`, **4/6 AC PASS, 0 FAIL, 2 NOT_VERIFIED**. AC-01 aguarda fingerprint externo before/after e contador/event log; AC-04 aguarda prova de ciclo de vida efêmero, ausência de persistência/egress e contrato GPUI/model. R5 (fixture password real), R7 (Cargo.lock versionado), R9 (auditoria transitiva/SBOM) e R11 (limite antes de recriação interna do WGC FramePool) seguem abertos.
- CR-0001 — bounded WGC FramePool: proposta documental isolada em `change/CR-0001-bounded-wgc-framepool`, commit `6f26c79c715b01c7a4b566d6ca6fcac97b1b8071`, baseada no HEAD M0013 acima. É somente proposta; não contém implementação, não foi mesclada e aguarda aprovação humana explícita. Nenhuma mudança crítica de dependência será implementada sem essa aprovação.
- Esta atualização contém somente documentação Markdown; nenhum código, dependência, workflow ou configuração de acesso foi alterado. O workflow exclui Markdown dos gatilhos push/PR, exceto `docs/UI_DESIGN_SYSTEM.md`.
- Evidência detalhada do CI: `07_STATE/EVIDENCE/M0013/CI-RUN-2077-STATUS-2027-01-02.md`.


## Errata operacional — reconciliação CI #2077/#2078 e prompt (2027-01-02)

- Consulta remota após o commit documental `3a6c3286f9207c187236a1545420d935adff3d9d`: branch M0013 avançou apenas em `09_PROMPTS/M0013_NEXT_SESSION_PROMPT.md`; último código validado continua `d9eb02b087f00cc87e6946ae8254b692e7a89b9b`. Compare confirma que os commits desde esse SHA são somente Markdown/evidências.
- `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`. PR #42 continua aberta, Draft, sem merge, base `mission/M0013-computer-use-read-only-isolated`.
- CI #2077 / run `53312682477` (HEAD `948c539`) terminou CANCELLED antes do smoke UIA/WGC final; não é evidência PASS. CI #2078 / run `53313570815` (HEAD `ebc1903`) foi observada IN_PROGRESS às 14:54:32 UTC; reconsultar resultado e jobs antes de concluir. O prompt de continuidade foi corrigido para refletir essa diferença.
- M0013 permanece `IN_PROGRESS`, 4/6 AC PASS, 0 FAIL, 2 NOT_VERIFIED (AC-01 e AC-04). R5, R7, R9 e R11 permanecem abertos.
- CR-0001 permanece PROPOSED e aguarda aprovação humana. Não implementar vendor/fork nem alterar dependência WGC antes dessa aprovação. Em particular, a validação da Capri no callback não intercepta a chamada upstream `FramePool::Recreate` que precede o callback.
- Esta errata é documental. Não alterou código, Cargo manifests/lock, workflow, permissões, branch protection, `main` ou estado Draft; não reabriu missões concluídas.


## Errata — conclusão da CI #2078 (2027-01-02)

- A consulta final ao GitHub confirmou que PR CI #2078 / run `53313570815`, no HEAD `ebc190314e58fa2b5d05981c1ec83b263809aca8`, terminou **CANCELLED** em 14:56:46 UTC.
- Windows x64 foi cancelado durante o bootstrap temporário do Cargo.lock; a validação posterior de workspace/lifecycle foi pulada. Windows 11 foi cancelado durante build/test; o smoke UIA/WGC foi **skipped**. O erro de upload do screenshot é consequência de o artefato não ter sido produzido; não classificar o run como falha de código nem como sucesso.
- #2077 também permanece CANCELLED. A última CI completa 2/2 continua sendo #2067 / run `53309162611`, SHA de código `d9eb02b087f00cc87e6946ae8254b692e7a89b9b`.
- Estado remoto desta errata: branch M0013 em `93f7f6809ba8d738fab5dc06fe84d8ecda5da7c6`; `main` em `4940282a88f95b113654cf379df26d96cdd484f2`; PR #42 aberta/Draft, sem merge. Commits após `d9eb02b` são apenas Markdown/evidências; o código validado permanece idêntico, mas é necessária nova CI completa para confirmar o HEAD de PR depois da sequência de cancelamentos.
- M0013 continua `IN_PROGRESS`, 4/6 AC PASS, 0 FAIL, 2 NOT_VERIFIED. CR-0001 continua PROPOSED, sem aprovação; R5/R7/R9/R11 permanecem abertos.
- Nenhum código, dependência, workflow, acesso, branch protection, `main` ou estado Draft foi alterado por esta errata.


## M0013 — integração GPUI read-only e CI #2101/#2102 (2027-01-02)

- Código no HEAD 59f85629f408e668f04b04831e92424cdc4737db; PR #42 continua aberta/Draft, base mission/M0013-computer-use-read-only-isolated; main permanece 4940282a88f95b113654cf379df26d96cdd484f2.
- A rota Computer Use no GPUI agora compõe enumeração e inspeção UIA sob ação explícita, com execução em background, timeout de 10 s, cancelamento do contexto anterior, validação por request ID/rota e limpeza ao limpar a tela ou navegar para outra rota.
- A tela declara que observações ficam temporariamente na própria tela e não são anexadas à conversa, histórico ou provider. Não há chamada GPUI a capture_window, preview visual ou handoff de dados ao modelo nesta implementação.
- AC-02/03/05/06 continuam PASS; AC-01 e AC-04 permanecem NOT_VERIFIED. A integração não altera o placar: **4/6 PASS, 0 FAIL, 2 NOT_VERIFIED**.
- AC-04 foi atualizada com controles GPUI e lacunas: ausência de teste específico de lifecycle/egress, ausência de Drop cancelando worker, snapshot em memória até clear/route exit e ausência de captura visual integrada.
- CI #2101 push (run 53315843647) e #2102 PR (run 53315849790) no SHA acima estavam in_progress na última consulta. Os runs #2099/#2100 falharam em Rustfmt no SHA anterior ba8771b; o patch mecânico de imports/assinaturas foi aplicado em 59f8562. Não considerar #2101/#2102 aprovados até os jobs e smokes finais terminarem.
- R5 (fixture password), R7 (Cargo.lock versionado/CI --locked), R9 (auditoria transitiva completa/SBOM) e R11 (WGC FramePool pré-alocação) continuam abertos. CR-0001 continua PROPOSED e sem aprovação humana.
- Esta seção é documental e não altera código, dependências, workflow, main, permissões ou estado Draft.


## M0013 — teardown do observer, zeroização e CI #2107/#2108 (2027-01-02)

- Estado remoto observado: branch `mission/M0013-uia-read-only-inspection` em `5180eefca0fcfab56f1a1bce0571f3cdd0715b31`; `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`. PR #42 aberta/Draft, sem merge.
- O commit `5180eef` adiciona `Drop for CapriRootView` para sinalizar cancelamento ao `ObservationContext` pendente; a operação continua cooperativa e não interrompe forçosamente chamadas COM/UIA bloqueadas. Também compõe o observer read-only mesmo quando o armazenamento de perfis do provider está indisponível e zera os buffers String próprios dos snapshots UIA/Window. Zeroização não cobre clones/cópias GPUI, COM, WGC, logs ou provider e não é garantia forense.
- AC-M0013-02/03/05/06 permanecem PASS; AC-M0013-01 e AC-M0013-04 permanecem NOT_VERIFIED. Placar: **4/6 PASS, 0 FAIL, 2 NOT_VERIFIED**. Para AC-04 ainda faltam teste GPUI destruindo a view com operação em voo, prova independente de descarte/cópias e instrumentação de ausência de logs/persistência/egress. A tela não chama `capture_window`, não tem preview visual e não realiza handoff ao modelo/provider.
- CI #2107 / run `53316483180` (push, SHA `5180eef`) e #2108 / run `53316489068` (pull_request, mesmo SHA) foram observados **IN_PROGRESS**. Nos dois, Windows x64 permanecia em `Bootstrap generated Cargo.lock (temporary)`; no #2108, Windows 11 já havia concluído a configuração do cross-linker e estava no build/teste; o smoke UIA/WGC ainda estava pendente. O job Windows 11 do push é skipped por desenho. Não considerar o HEAD validado até conclusão dos dois jobs necessários e execução efetiva do smoke Windows 11 no #2108.
- Runs #2104/#2105 no SHA `f47114c` terminaram CANCELLED após novo push. #2101 no SHA `59f8562` falhou no teste de fronteira arquitetural por referência `capri_domain::` direta na view; #2102/#2103 foram cancelados. A fachada Application em `f47114c` retirou essa referência da view; validar no CI #2107/#2108.
- PR #43 e #44 continuam Draft e empilhadas sobre bases antigas: #43 observada com HEAD `acedfceef5c44908871164395ff483657c87e80e`, base `9846554e643945c2d8ae6787c4048920c69c5ad7` e estado dirty; #44 observada com HEAD `d4797cfa38eeae809c2c497107ce1c546fb1f672`, base `e004f188a6718003aa61ce51f0a1c61e23760c8c`. Não mesclar, rebasear, retargetear nem fechar automaticamente.
- O SBOM CycloneDX 1.5 no HEAD possui 33 componentes, 34 nós no grafo, 57 arestas, zero referências não resolvidas e zero `bom-ref` duplicados; cobre apenas o subgrafo transitivo de `windows-capture 2.1.0`. Não inclui metadados de licenças e não resulta de `cargo-audit`; R9 continua OPEN. PR #44 conserva o mesmo grafo e acrescenta apenas metadado descritivo sobre a estrutura.
- R5 (fixture password real), R7 (Cargo.lock versionado e workflow com `--locked` sem geração temporária), R9 (auditoria completa/licenças/SBOM workspace) e R11 (limite antes de `FramePool::Recreate`) continuam OPEN. CR-0001 permanece PROPOSED e aguarda aprovação humana; não implementar vendor/fork/substituição WGC sem aprovação.
- Esta atualização sincroniza apenas Markdown e não altera código, dependências, workflow, permissões, branch protection, `main` ou estado Draft.


## M0013 — revalidação completa no SHA 23eeb3d / CI #2120–#2121 (2027-01-02)

- HEAD da branch `mission/M0013-uia-read-only-inspection`: `23eeb3d99b6cb2f47d4d1cb0bb0f19d53df6ede8`. PR #42 permanece aberta/Draft, sem merge; base `mission/M0013-computer-use-read-only-isolated`. `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`.
- CI push #2120 / run `53319410787`: SUCCESS (Windows x64). CI PR #2121 / run `53319415178`: **2/2 SUCCESS** (Windows x64 + Windows 11 ARM64).
- No Windows x64, Rustfmt, Clippy, Release build e testes passaram. Suites: Application 135/135; Desktop/GPUI 32/32; Desktop binary 2/2; Domain 48/48; Infrastructure 107 passed / 2 ignored / 0 failed; skill catalog integration 1/1. O teste real de Ollama e o smoke UIA também passaram.
- No Windows 11 ARM64, o smoke isolado UIA observou 19 elementos limitados e o WGC retornou um frame BGRA8 1026×752 / 3.086.208 bytes. Sem chamadas de input no processo observer. Screenshot, resize, DPI e navegação foram feitos em processos distintos. O runner negou foreground activation; screenshot do HWND validado foi capturado via PrintWindow. Artefato: `18475530641`, 640.228 bytes, SHA-256 `7ddecbeeacd75a0da39f545387256dc1e0cc7279c4ad849c8d99b3da036d1c56`.
- A suíte GPUI confirmou limpeza explícita, saída da rota e destruição da root view cancelando o ObservationContext.
- Critérios permanecem **4/6 PASS, 0 FAIL, 2 NOT_VERIFIED**: AC-02/03/05/06 PASS; AC-01 e AC-04 permanecem NOT_VERIFIED pelas lacunas descritas nas fichas individuais. Não promover critérios com base apenas no smoke.
- R5 (fixture password real), R7 (Cargo.lock versionado e CI sem bootstrap temporário), R9 (auditoria completa de transitivas/licenças/advisories/SBOM) e R11 (limite antes da recriação interna do WGC FramePool) continuam OPEN. CR-0001 segue PROPOSED, sem aprovação humana para alteração do backend/dependência.
- Nenhuma alteração em `main`, permissões, branch protection ou status Draft. Esta sincronização é documental.
