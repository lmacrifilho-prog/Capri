# Quadro de missões — Capri
**Atualizado:** 2027-01-01 (America/Sao_Paulo)
**Branch ativa M0013:** `mission/M0013-computer-use-read-only-independent-base`; baseline funcional restaurado de #1963 `6475fe5021972446b05c72ed499b34151320e284`; experimento UIA retirado após CI #1976/#1977 falhar no upstream (E0432).  
**Repositório oficial:** https://github.com/lmacrifilho-prog/Capri  
**Main:** `4940282a88f95b113654cf379df26d96cdd484f2` (inalterada).  
**Missão ativa:** M0013 IN_PROGRESS; adapter enumera/revalida janelas; inspect/capture Unsupported; UIA bloqueada por import upstream incondicional de input; 0/6 AC PASS, 6/6 NOT_VERIFIED.  
**Dependências M0013:** M0003/M0004/M0009 DONE por evidência; M0012 não é dependência.  
**M0012:** DONE apenas FR-014-MCP (7/7 PASS) por DEC-022; nunca reabrir. FR-014-BROWSER continua Must em M0017A/fail-closed.  
**PR M0013:** #37 aberta, Draft, unmerged; base `mission/M0009-controlled-tool-execution`. Não promover nem mesclar.  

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
| **M0011** | **P03** | **DONE** | **100%; 7/7 AC PASS; CI #1221 2/2 SUCCESS; review APPROVED; PR #13 merged em M0009** | M0009, M0010 — DONE por evidência e merge |
| **M0012** | **P03** | **DONE** | **100% (7/7 AC PASS) — FR-014-MCP exclusivamente; DEC-022 proíbe reabertura** | M0009, M0011 — DONE por evidência |
| M0013 | P04 | IN_PROGRESS | Baseline #1963 restaurado; UIA upstream 0.26.0 bloqueada (E0432 input import); inspect/capture Unsupported; 0/6 AC PASS, 6/6 NOT_VERIFIED | M0003, M0004, M0009 — DONE por evidência |
| M0014 | P04 | BLOCKED | 0% | M0013, M0011 |
| M0015 | P04 | BLOCKED | 0% | M0006, M0011, M0013 |
| M0016 | P05 | BLOCKED | 0% | M0002, M0007, M0008 |
| M0017A | P06 | BLOCKED | 0% | M0003, M0004, M0009, M0012 (DONE MCP) |
| M0017 | P06 | BLOCKED | 0% | M0012, M0014, M0015, M0016, M0017A |
| M0018 | P06 | BLOCKED | 0% | M0004, M0005, M0017 |
| M0019 | P06 | BLOCKED | 0% | M0018 |



## Atualização M0013 — bloqueio UIA upstream / baseline restaurado

- CI #1976 push e #1977 PR no HEAD experimental `53696749f0df8795c10cbcc8a985156a74d6631c`: FAILURE ao compilar `uiautomation 0.26.0` por import incondicional de `crate::inputs::MouseButton` sem feature `input`.
- Cargo lock parse / tree e arquitetura passaram; Clippy interrompeu a compilação upstream. Sem testes workspace, build Release ou screenshot nestas tentativas.
- A feature `input` não será ativada. Código/manifesto/lockfile voltaram ao snapshot funcional de #1963 `6475fe5021972446b05c72ed499b34151320e284`.
- Evidência: `07_STATE/EVIDENCE/M0013/UIA-UPSTREAM-COMPATIBILITY-BLOCKER-2027-01-01.md`.
- M0013 segue 0/6 AC PASS, 6/6 NOT_VERIFIED. PR #37 Draft, sem merge; main permanece intacta.

## Evidência atual M0013 — CI #1963

- Run `53212173715`: SUCCESS 2/2 (Windows x64 + Windows 11 ARM64), snapshot `7e34af00f2eb1a23b43ac8693b6d7c981d106ae6`.
- 305 testes workspace passaram em cada target; integração real Ollama no x64: 1 passed / 91 filtered; Release e lifecycle GUI passaram.
- Artifact #18430589251 foi inspecionado; relatório em `07_STATE/EVIDENCE/M0013/CI-RUN-1963-PR37-2027-01-01.md`.
- Esta CI não valida as funções UIA/capture do adapter; 0/6 AC PASS permanece.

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


## M0011 — encerramento formal (2026-12-24)

- AC-M0011-01..07: **7/7 PASS**. CI #1221 (run 51618731401) 2/2 SUCCESS no HEAD documental final `21a1a265281c8c63082b4bedebd2bf11fb19a952`.
- Review `APPROVED` pela identidade GitHub `macrifilho13-netizen`.
- PR #13 merged em `mission/M0009-controlled-tool-execution`; merge commit `5284c50a5e525fe2db7d963769384f17390ed964`.
- Riscos residuais cooperativos/SQLite documentados; B-008 GATED. `main` não foi alterada.

## M0012 — início (2026-12-24)

- Branch `mission/M0012-external-browser-mcp`, base `mission/M0009-controlled-tool-execution`, commit de partida `5284c50a5e525fe2db7d963769384f17390ed964`.
- Pesquisa inicial em `07_STATE/EVIDENCE/M0012/SCOPE-AND-THREAT-REVIEW-2026-12-24.md`; FR-014 e PD-M0002-05 são baseline/decisão governante.
- 7 ACs `NOT_VERIFIED`; nenhuma implementação nem conexão externa declarada.


## M0012 — primeiro slice de registry (2026-12-24)

- Code commit `18129e2200aa6e86cc034cb3cdbda98cf15751dc`; servidores somente Disabled/Revoked, sem transporte nem conexão.
- PR #14 Draft, head validado no momento da atualização; main inalterada.
- CI PR #1227 2 jobs ainda IN_PROGRESS; CI push #1226 x64 IN_PROGRESS. 0/7 AC PASS, 7 NOT_VERIFIED.
- Evidência técnica/ameaças: `07_STATE/EVIDENCE/M0012/SCOPE-AND-THREAT-REVIEW-2026-12-24.md`.


## M0012 — CI #1228 / run 51631009468 (2026-12-24)

- CI do primeiro slice: **2/2 SUCCESS** (Windows x64 e Windows 11 ARM64/target x64); Rustfmt, Clippy, workspace tests, Release build, smoke Ollama real e smoke gráfico passaram.
- Relatório: `07_STATE/EVIDENCE/M0012/CI-RUN-51631009468-2026-12-24.md`.
- **M0012 permanece IN_PROGRESS, 0/7 AC PASS e 7 NOT_VERIFIED.** O run valida apenas o registry local, a suíte existente e o lifecycle geral do desktop; não valida conexão MCP/browser.
- PR #14 continua Draft e aberta; `main` inalterada. Próximo gate: decidir e implementar o transporte Streamable HTTP com resolução/revalidação de destino e TLS, sem ativação automática ou credenciais compartilhadas.

## M0012 — atualização de transporte e DNS/IP (2026-12-24)

- Snapshot: HEAD 206a02d2c1c37c5758eca0a52cbc9ac826350b24; PR #14 continua Draft/aberta e empilhada em M0009.
- A política DNS/IP rejeita resultados vazios, faixas especiais e conjuntos mistos, mas ainda é helper de domínio e não está ligada ao conector HTTP.
- Decisão técnica registrada em 07_STATE/EVIDENCE/M0012/STREAMABLE-HTTP-TRANSPORT-DESIGN-2026-12-24.md: RMCP 3.17.0 em modo client-only, Streamable HTTP com reqwest customizado, DNS pinning via resolve_to_addrs, sem redirects/proxy, com TLS/timeouts/limites explícitos.
- Runtime Tokio no desktop, lockfile e adaptador HTTP ainda não implementados; não declarar transporte funcional.
- CI #1237 falhou somente em Rustfmt; correção aplicada em 6890b60. CI #1240 cancelada; PR CI #1241 foi enfileirada no commit documental anterior.
- Critérios: 0/7 PASS, 7/7 NOT_VERIFIED. B-008 GATED. Main inalterada.

## M0012 — atualização operacional 2026-12-28

- Missão permanece **IN_PROGRESS / NOT_READY_FOR_DONE**.
- PR #32 Draft/open, branch `integration/M0012-browser-supply-chain`; HEAD atual deve ser consultado antes de qualquer escrita concorrente.
- CI #1714: Windows x64 PASS; RustSec/SBOM PASS; Windows 11 GUI FAIL no gate de file chooser.
- Browser WebView2 Evergreen 159.0.4402.78 emitiu evento legado `Page.fileChooserOpened` com `backendNodeId`, sem `type`; o runtime não provou browser-process cancellation. Navegação foi bloqueada fail-closed.
- Evidência: `07_STATE/EVIDENCE/M0012/WEBVIEW2-FILE-CHOOSER-RUNTIME-BLOCKER-2026-12-28.md`.
- ACs MCP 01–07 permanecem PASS apenas no escopo delimitado; Browser FR-014 Must, R5 license review e residual DNS R2/R8 impedem DONE. CR-0001 continua sem aprovação humana registrada. B-008 GATED; `main` inalterada.


## M0012 — atualização 2026-12-28: handshake CDP e candidatura DNS

- M0012 continua IN_PROGRESS / NOT_READY_FOR_DONE.
- PR #32 Draft/open; novo commit `706995e` adiciona handshake de capability para o parâmetro CDP `mode`, exigindo erro `InvalidParams/-32602` de valor deliberadamente inválido com `enabled=false` antes de ativar modo `cancel`. CI Windows ainda precisa confirmar compilação e comportamento.
- Runtime da CI #1714 `159.0.4402.78` era Stable mais recente em 21/12/2026; não é correto inferir que ele é antigo a partir de `cdproto v0.161.4`, que é versão de bindings Go. Causa do evento legado segue não verificada.
- Rama DNS 0.5.0 avaliado como candidato nativo Windows DnsQueryEx; não foi integrado. Dependências adicionais são substanciais e `BoundedDnsResolver` não limita a alocação interna do parser. R2/R8 permanecem com residual.
- Evidências: `07_STATE/EVIDENCE/M0012/WEBVIEW2-FILE-CHOOSER-RUNTIME-BLOCKER-2026-12-28.md`; `07_STATE/EVIDENCE/M0012/WINDOWS-NATIVE-DNS-RESOLVER-REVIEW-2026-12-28.md`.
- R6 Browser segue OPEN; R5 revisão de licenças aberta; B-008 GATED; `main` inalterada. Nenhum merge realizado.


## M0012 — atualização vigente após CI #1741 (2026-12-28)

- Repositório `lmacrifilho-prog/Capri`; branch `integration/M0012-browser-supply-chain`; HEAD `796b0715772c07461497fe0cd7f623f937e1fb29`; PR #32 Draft/open, sem merge.
- CI #1741: Windows x64 PASS, RustSec/SBOM PASS, Windows 11 GUI FAIL no file chooser; feature graph #48 SUCCESS.
- R6: Runtime 159.0.4402.78 aceitou comando CDP, mas emitiu evento legado com backendNodeId e sem type; policy false; navegação bloqueada.
- R5: cargo audit passou; quatro SBOMs válidas; 25 ocorrências não-SPDX e quatro crates internas sem licença; revisão OPEN.
- R2/R8 com residual DNS; Rama DNS não integrado. MCP slice 7/7 PASS apenas no escopo delimitado.
- M0012 IN_PROGRESS / NOT_READY_FOR_DONE; B-008 GATED; CR-0001 sem aprovação; main inalterada.


## M0012 — atualização de Browser e SBOM (2026-12-28, pós-CI #1742)

- PR #32 segue **Draft / OPEN / não mesclada**; integração de código/evidência: `75861da675477885aee91e7bce6b3fea721869d4`. `main` não foi alterada.
- CI #1742 / run `52358759883`: Windows x64 **SUCCESS**; RustSec/SBOM **SUCCESS**; Windows 11 GUI **FAIL** no gate de file chooser. Evergreen Runtime `159.0.4402.78` emitiu evento legado com `backendNodeId`, sem `type`; policy manteve `enabled=false` e a navegação inicial não foi liberada.
- Experimento Beta 160 isolado: run `52359689173`, runtime `160.0.4443.35`, artefato `18077622280`. Build x64 e pré-requisitos passaram; o evento continuou legado, com `backendNodeId`, sem `type`; gate permaneceu **FAIL-CLOSED**. Beta 160 não resolve R6.
- Experimento Edge Dev 161 isolado: branch `research/M0012-webview2-runtime161-filechooser`, commit `eb0ab62b652973945b5d11fc456ae2c5df36b800`, run `52365912504`. MSI `161.0.4465.0` validado pelo feed oficial, SHA-256 e assinatura Microsoft. No último snapshot, build/testes x64 ainda estavam em execução; nenhum resultado de file chooser foi observado. Não foi promovido à branch de integração.
- R5: quatro SBOMs CycloneDX 1.6 e `cargo audit --deny warnings` **PASS** no run #1742. Foram identificadas 22 tuplas de terceiros com labels não-SPDX (25 ocorrências). A PR agora inclui allowlist estrita e script de normalização para expressões SPDX, evidência upstream por versão e validação fail-closed do inventário. A execução local sobre o artefato #1742 normalizou 25/25 entradas e deixou zero `license.name` de terceiros.
- **Pendência R5:** os quatro pacotes do próprio Capri (`capri-desktop`, `capri-domain`, `capri-application`, `capri-infrastructure`) continuam sem `license`/`license-file`. Nenhuma licença foi inferida ou acrescentada. R5 fica **PARTIAL / OPEN** até decisão explícita do titular. A nova CI para o HEAD com o normalizador é run `52367043850`; no registro, ainda em andamento.
- M0012 continua **IN_PROGRESS / NOT_READY_FOR_DONE**; R6 Browser aberto; R2/R8 com residual DNS; B-008 GATED; CR-0001 sem aprovação registrada. Nenhum merge, bypass de segurança ou alteração de `main` foi realizado.


## M0012 — atualização integrada após CI #52367131459 (2026-12-28)

- PR #32 permanece **Draft / OPEN / não mesclada**; branch `integration/M0012-browser-supply-chain`, HEAD validado pela CI `139d34ed6c3c7dd25c4fdad48b9be5278ba08261`. `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`.
- CI #52367131459: Windows x64 **SUCCESS** (385 testes, Rustfmt, Clippy, Release, smoke real Ollama); RustSec/SBOM **SUCCESS**; Windows 11 GUI **FAIL** apenas no gate file chooser. Artefatos #18080347124 (SBOM) e #18079414766 (GUI) inspecionados.
- R5: normalizador integrado passou 25/25 ocorrências de licenças de terceiros nos quatro SBOMs; `cargo audit --deny warnings` passou sobre 679 dependências. Quatro pacotes internos do Capri permanecem sem licença declarada; nenhuma licença foi presumida. R5 **PARTIAL / OPEN** aguardando decisão do titular.
- R6: runtimes Stable 159, Beta 160, Dev 161 e Canary 162 emitiram o evento legado de file chooser (com `backendNodeId`, sem `type`); policy `enabled=false`, sem navegação inicial. Não atribuir causalidade apenas à versão.
- Canary 162 foi validado em Windows x64 nativo e compilou o Capri; o teste de seletor sem handshake falhou no mesmo contrato legado. Artefato #18080094059 inspecionado.
- O diagnóstico de handshake está em branch isolada `research/M0012-webview2-mode-handshake`, commit `6ecdc7eaf30f91b9c185d212d17e01d1bfd6a8fd`, CI #52373501371. A CI anterior #52372920295 parou somente no rustfmt, antes da compilação e do probe. No último registro, a nova execução estava em checkout/Rust setup; nenhum resultado do handshake está disponível. Não integrar até prova e CI.
- O código Browser já contém perfil efêmero com ACL auditada, modo privado, SSO/extensões desativadas, permissões/pop-ups/downloads bloqueados e proxy obrigatório. Isso corrige a descrição histórica de que não existia perfil isolado, mas não satisfaz aceite: file chooser não provado e FSA pickers não testados.
- CR-0001 foi atualizada somente factual; continua `DRAFT — AWAITING HUMAN DECISION`. Nenhuma aprovação de mudança de escopo, FR-014 ou fechamento foi presumida.
- R2/R8 continuam com residual DNS; B-008 GATED; M0012 **IN_PROGRESS / NOT_READY_FOR_DONE**. Nenhum bypass, merge ou alteração de `main`.


## Atualização factual — Canary 162 / CI #52383561174 (2026-12-28)

- Branch de pesquisa isolada: `research/M0012-webview2-mode-handshake`; commit validado `6426ced30758ae7819e60ce1625ca05a8f3cc01d`.
- Runner Windows Server 2022 x64: Rust 1.100.1, MSVC x64 e Microsoft Edge Canary / WebView2 Preview Runtime `162.0.4482.0` instalados; assinatura Authenticode Microsoft validada. `cargo fmt --check`, Clippy `-D warnings`, testes do workspace e build Release passaram.
- O diagnóstico foi simplificado: não usa mais handshake com parâmetro inválido; envia o comando real `Page.setInterceptFileChooserDialog {"enabled":true,"mode":"cancel"}` e aciona um `input[type=file]` sintético.
- Marcador de capability: `page-enable=accepted`, `mode-cancel=accepted`, `probe=triggered`. Isso prova somente aceitação do comando e disparo do probe, não a aplicação do modo.
- Evento observado: `{"backendNodeId":2,"frameId":"AFDE141D3B49CC34A54A4E2FADD611CA","mode":"selectSingle"}`. O evento não contém `type` nem `requestId`, e contém `backendNodeId`; portanto permanece renderer/legado e não prova interceptação browser-process.
- Policy marker: `enabled=false`; trigger: `triggered=true`. O harness falhou deliberadamente em `scripts/dev/test-window-lifecycle.ps1:542`, encerrou o processo e não iniciou navegação ao destino. O screenshot mostra a shell Capri; o proxy só registrou tráfego de configuração `config.edge.skype.com:443`.
- Artefato CI: [capri-browser-mode-handshake-canary162 #18087646814](https://github.com/lmacrifilho-prog/Capri/actions/runs/52383561174/artifacts/18087646814), SHA-256 `d5be5e57113d369c1b1c43d6d2b1a4197f7d9a97b1ab5b245aa9d3acfd12f44c`.
- Conclusão: R6/FR-014-BROWSER continua OPEN/BLOCKED. Não inferir que o runtime suporta o modo a partir da resposta vazia do comando. Não habilitar navegação nem relaxar as asserções.
- Escopo restante: mesmo uma futura prova browser-process para HTML `input[type=file]` não fechará FSA sem probes individuais de `showOpenFilePicker`, `showSaveFilePicker` e `showDirectoryPicker` em contexto seguro e com user gesture.
- O branch integrado e a PR #32 não receberam código experimental. PR #32 permanece Draft/open/não mesclada; `main` continua `4940282a88f95b113654cf379df26d96cdd484f2`.

## Pesquisa DNS independente — estado de validação

- Branch: `research/M0012-dns-worker-bound`; código `b1728bfce958111599375fceb2043ca401586faa`; workflow dedicado acrescentado no commit `31bd78238628d3fa59d7686db24899c6a5aac2dc`.
- A alteração extrai o helper `run_bounded_dns_lookup` e acrescenta teste determinístico para verificar que um timeout do waiter não libera o único permit enquanto o worker `spawn_blocking` continua ativo; uma segunda resolução não inicia e a vaga só volta após o worker terminar.
- CI Windows x64 run `52384996971` estava em execução no último registro; não promover resultado nem reduzir R2/R8 até fmt/Clippy/test/build passarem e os testes serem inspecionados.
- O teste não afirma cancelamento do resolvedor do SO. O resolvedor atual continua sem cancelamento forçado; o objetivo é provar contenção de workers e evitar fan-out após timeout.

 
## Evidência complementar — contenção do worker DNS após timeout (2026-12-28)

- CI Windows x64: [run #52391503285](https://github.com/lmacrifilho-prog/Capri/actions/runs/52391503285), commit experimental 85abf345134205ac97d771bdbb39352a8ac170b6; conclusão **SUCCESS**.
- Rustfmt, Clippy com -D warnings, testes do workspace e Release build passaram com Rust 1.100.1/MSVC x64. A suíte de capri-infrastructure passou **136/136** testes; o caso novo dns_timeout_keeps_the_single_worker_permit_until_the_os_lookup_exits passou.
- O teste determinístico manteve o único permit ocupado enquanto o worker spawn_blocking aguardava liberação; uma segunda resolução não iniciou, o waiter expirou e, depois da liberação do primeiro worker, uma terceira chamada completou e o permit retornou ao estado disponível.
- A primeira execução [#52384996971](https://github.com/lmacrifilho-prog/Capri/actions/runs/52384996971) falhou apenas porque o worker bloqueante não iniciou dentro da janela curta do teste. A janela do sinal de inicialização foi ampliada para 10 s; a segunda execução passou.
- **Limite:** o teste usa um worker controlado por fixture. Ele comprova a posse do permit e evita fan-out de workers após timeout; não demonstra cancelamento de ToSocketAddrs, não força a interrupção do resolvedor do Windows e não substitui testes NRPT/VPN/split DNS ou de travamento real do resolver.
- Código permanece na branch isolada research/M0012-dns-worker-bound; nada dessa pesquisa foi integrado à PR #32. R2/R8 permanecem **PARTIALLY MITIGATED / RESIDUAL** até validação mais ampla e decisão sobre resolver cancelável.
- Evidência detalhada: 07_STATE/EVIDENCE/M0012/DNS-WORKER-BOUND-PROOF-2026-12-28.md.


## M0012 — evidência Canary 162 / CI #52565732733 (2026-12-29)

- PR #32 Draft/open/mergeable/não mesclada; branch `integration/M0012-browser-supply-chain`; HEAD pré-atualização documental `2e93fa2d64288d09b18619e9d6f66435f1926780`. `main` inalterada.
- CI integrada #1752 / run `52528250615`: Windows x64 PASS, RustSec/SBOM PASS, Windows 11 GUI FAIL fechado (`enabled=false`). Feature graph #52528250717 PASS.
- Pesquisa isolada `research/M0012-webview2-fsa-picker-probes`, commit `60187eb25013209d3009a6e4cf93458c119ce54a`: CI #52565732733 SUCCESS em Windows Server 2022 x64 com WebView2 Preview 162.0.4494.0.
- Evento real browser-process `type=openFile`, sem `backendNodeId`/`requestId`; ownership de `mode=cancel` verificado contra terceira sessão CDP; três FSA pickers cancelados com `AbortError`; proxy DNS-pinado e cleanup passaram.
- Artifact #18165615174; SHA-256 `9847c4ccba083f1ed01ecca90c5a2c7ff74dd109e28d2708e4ea7c125094a953`. Evidência `07_STATE/EVIDENCE/M0012/CI-RUN-52565732733-CANARY162-FSA-PICKERS-2026-12-29.md`.
- **R6 não promovido**: prova apenas Preview 162 / Windows Server 2022 x64; falta Windows 11 ARM64/target x64 e suporte Evergreen/Stable de produção. Não relaxar gate nem trocar runtime padrão.
- Próximo: workflow isolado `windows-11-arm` para Preview 162 x64, repetindo ownership/CDP/FSA; preservar o teste Evergreen.
- R5 OPEN (licenças internas); R2/R8 residual DNS; CR-0001 AWAITING HUMAN DECISION; B-008 GATED. M0012 IN_PROGRESS / NOT_READY_FOR_DONE; 7/7 PASS só MCP. Sem merge.

## DEC-022 — encerramento M0012 e redistribuição

- M0012: DONE, 7/7 PASS exclusivamente para FR-014-MCP; missão imutável/não reabrir.
- M0013: READY. Começar com inspeção read-only; nenhuma dependência de M0012.
- M0017A: nova missão Browser; seis ACs NOT_VERIFIED; gate fail-closed.
- M0017: recebe auditoria R5/R2/R8 e depende de M0017A DONE.
- Transferências não aceitam riscos. PR #32 continua Draft e não foi mesclada.


## Snapshot de continuidade — M0013 — 2027-01-01

- Repositório oficial: `lmacrifilho-prog/Capri`. Nenhum outro repositório foi usado.
- `main` permanece em `4940282a88f95b113654cf379df26d96cdd484f2`; não foi alterada.
- Branch ativa: `mission/M0013-computer-use-read-only-independent-base`.
- HEAD atual: `088af664af0162c779b98f5b041696924f798e24`.
- Missão ativa: **M0013 — Computer Use — inspeção somente leitura**, `IN_PROGRESS`; **0/6 AC PASS e 6/6 NOT_VERIFIED**.
- Dependências M0003, M0004 e M0009 constam como DONE por evidências nesta linha de trabalho. M0012 não é dependência; DEC-022 mantém M0012 encerrada somente para o slice MCP e proíbe reabertura.
- Implementação existente:
  - Domain: snapshots de janela/elementos, IDs opacos, limites rígidos, rejeição de accessible name em password fields, frame BGRA efêmero com zeroização.
  - Application: `ReadOnlyDesktopPort` com somente `enumerate_windows`, `inspect_window` e `capture_window`, validação e testes de contrato.
  - Infrastructure Windows: worker MTA com fila de capacidade 1, COM inicializado no worker, HWNDs retidos dentro do worker, enumeração de janelas visíveis, identidade baseada em PID/thread/process-start-time e falhas explícitas.
  - **Inspeção UIA e captura ainda retornam `Unsupported`**. Não há implementação UIA, Windows Graphics Capture, OCR, integração visual GPUI nem prova real de ausência de efeitos externos. Não declarar Computer Use completo.
- O CI #1834 / run `52892273707`, no HEAD `75bd11f18ceae003224d15fb4c78e1ef645889c5`, falhou em Rustfmt no novo `windows_computer_use.rs`. O log identifica somente diferenças de formatação (imports e quebras de linha); o smoke crate passou 1/1. O job Windows 11 GUI foi skipped por evento push. Nenhum AC foi promovido.
- Correção de formatação enviada em `088af664af0162c779b98f5b041696924f798e24`, sem mudança intencional de comportamento, no commit `fix(M0013): apply Rustfmt 1.100.1 to Windows observer adapter`.
- CI #1956 / run `53209345943`: `in_progress/sem conclusão`, HEAD `088af664af0162c779b98f5b041696924f798e24`, evento `push`. Jobs na última leitura:
- Windows x64 MSVC / Rust 1.100.1: in_progress/sem conclusão.
- Windows 11 Enterprise desktop / native GUI smoke: completed/skipped.
- Não foram executados testes locais neste ambiente. A validação atual é exclusivamente a CI remota em curso; não há PASS a declarar.
- PRs de M0013: nenhuma PR aberta para esta branch. PR #32 de integração M0012 continua Draft/open/não mesclada; PRs #34 e #35 de CRs continuam abertas e não alteram `main`.
- Próximo passo: consultar o resultado final do CI #1956. Se o job Windows x64 passar, abrir uma Draft PR para `mission/M0009-controlled-tool-execution` conforme o handoff, para disparar o job Windows 11 GUI. Se falhar, corrigir apenas a causa observada e revalidar. Não fazer merge.


## Precisão de HEAD — atualização 2027-01-01

- HEAD atual da branch após os commits documentais desta atualização: `4104516e99e71aa3c0d4b1efe09c63a6867c8499`.
- HEAD de código submetido ao CI #1956 / run `53209345943`: `088af664af0162c779b98f5b041696924f798e24`.
- Os commits entre o HEAD de código e o HEAD documental atual alteraram somente arquivos Markdown de estado/continuidade; o workflow exclui Markdown do gatilho e nenhum arquivo executável foi alterado depois do commit testado.
- Portanto, #1956 valida o snapshot de código `088af664af0162c779b98f5b041696924f798e24`, não o commit documental `4104516e99e71aa3c0d4b1efe09c63a6867c8499`. O job Windows x64 ainda estava em execução na última consulta; Windows 11 GUI foi skipped pelo evento push.


## Atualização vigente M0013 — após CI #1957 (2027-01-01)

- Repositório: `lmacrifilho-prog/Capri`; branch `mission/M0013-computer-use-read-only-independent-base`.
- HEAD de código: `33587d9be2e67738804149611760db48cbd183a3`; HEAD documental pode avançar por commits Markdown sem alterar o snapshot executado.
- `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`; nenhum merge ou alteração foi feito.
- CI #1956 / run `53209345943` terminou **FAILURE** no Clippy workspace: import `prelude::*` não utilizado, `WindowRecord: Copy` inválido por conter `HWND`, e `HWND: Clone` não implementado. Rustfmt workspace passou; o smoke crate passou 1/1; testes/build do workspace não foram executados. Windows 11 GUI foi skipped por evento push.
- Correção aplicada em `33587d9be2e67738804149611760db48cbd183a3`: remoção do import inútil e de `#[derive(Clone, Copy)]` em `WindowRecord`. O HWND continua privado ao mapa do worker e é consultado por referência.
- CI #1957 / run `53209743030`: https://github.com/lmacrifilho-prog/Capri/actions/runs/53209743030; HEAD `33587d9be2e67738804149611760db48cbd183a3`; no último check, Windows x64 estava `in_progress` e Windows 11 GUI estava `skipped` por evento push. Não há PASS final declarado.
- Evidência: `07_STATE/EVIDENCE/M0013/CI-RUN-1956-2027-01-01.md`.
- Implementação continua parcial: enumeração de janelas no worker MTA; inspeção UIA e captura continuam `Unsupported`. Sem OCR, integração GPUI ou prova real de ausência de input/side effects.
- M0013 permanece `IN_PROGRESS`, **0/6 AC PASS; 6/6 NOT_VERIFIED**.
- Próximo gate: consultar run #1957; se x64 concluir SUCCESS, abrir PR Draft contra `mission/M0009-controlled-tool-execution` para disparar Windows 11 GUI. Não mesclar. Se falhar, corrigir somente o erro observado.

## Atualização do board — 2027-01-01 — M0013

- **M0013 — Computer Use — inspeção somente leitura:** `IN_PROGRESS`; 0/6 AC PASS, 6/6 NOT_VERIFIED.
- CI #1957 falhou no Clippy por avaliação preguiçosa desnecessária no adapter Windows.
- Correção em `b6ef5c0fac175338e9929bf4e6441afaa3875714`; CI #1958 `53210056603` executando no Windows x64.
- Não iniciar PR/validação GUI até x64 passar. Não marcar AC como PASS apenas pela compilação.
- `main` inalterada; nenhuma PR M0013 aberta nesta consulta.



## Atualização operacional — CI #1958 e revisão da branch (2027-01-01)

- HEAD documental da branch na abertura desta atualização: `52d39caed25a1901016f56ead01af709d02cbfc5`; commits documentais posteriores ao código incluem `a5656430005513c8ee0817a0ef98e83b7c06f005` (pesquisa de dependências) e `52d39caed25a1901016f56ead01af709d02cbfc5` (link da pesquisa no handoff).
- Snapshot de código em validação: `b6ef5c0fac175338e9929bf4e6441afaa3875714`. Os commits posteriores são Markdown; o workflow `.github/workflows/windows-ci.yml` exclui `**.md` dos gatilhos de push/PR, portanto não alteram o snapshot executável da CI #1958.
- CI #1958 / run `53210056603`: continua `in_progress`; job Windows x64 `164776587889` está em execução no step 4 ("Validate toolchain, smoke crate, workspace, and native window lifecycle"). Setup, checkout e instalação do toolchain concluíram com sucesso. O job Windows 11 GUI `164776589655` foi `skipped` por evento `push`. Não há conclusão x64 nem artefato GUI para declarar.
- Revisão estática atual: `windows_computer_use.rs` e `capri-application/src/computer_use.rs` preservam `#![forbid(unsafe_code)]`; a interface continua limitada à observação. Nenhuma chamada de input/padrão de ação foi identificada na inspeção; `inspect_window` e `capture_window` continuam `Unsupported`. Isto não é prova runtime nem PASS de AC.
- Pesquisa documental em `07_STATE/EVIDENCE/M0013/READ-ONLY-DEPENDENCY-RESEARCH-2027-01-01.md`: `uiautomation 0.26.0` e `wgc 3.1.0` são apenas candidatos, com riscos explícitos de superfície API/COM e operação bloqueante/thread affinity. `gdi-capture 0.1.0` foi descartado neste fluxo por API unsafe. Nenhuma dependência foi adicionada ou testada em runtime.
- Comparação da branch com `mission/M0009-controlled-tool-execution`: `104` commits à frente, `0` atrás e `39` arquivos alterados; há conteúdo acumulado de M0012, M0017A e documentos de produto/governança além do código M0013. Revisar o escopo integral antes de qualquer eventual PR. Nenhuma PR M0013 aberta nesta consulta.
- `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`; sem merge ou alteração. M0013 permanece `IN_PROGRESS`, `0/6 PASS`, `6/6 NOT_VERIFIED`.
- Próximo gate: consultar #1958 novamente. Só após SUCCESS integral do job x64, revisão do diff e confirmação da base, abrir Draft PR para disparar Windows 11 GUI. Não mesclar. Se x64 falhar, corrigir somente o diagnóstico concreto.


## Atualização após abertura da Draft PR #37 — CI #1958 concluída; CI da PR ativa (2027-01-01)

### CI #1958 — PASS integral no Windows x64

- Run: https://github.com/lmacrifilho-prog/Capri/actions/runs/53210056603
- Evento: `push`; código efetivamente checkout/testado: `b6ef5c0fac175338e9929bf4e6441afaa3875714`.
- Runner: Windows Server 2022 / `windows-2022`; Rust 1.100.1; target `x86_64-pc-windows-msvc`.
- Run final: `completed / success`; job `164776587889`: `completed / success`; job GUI `164776589655`: `skipped` porque era evento push.
- Toolchain smoke: 1 teste passou; build do crate smoke passou.
- Workspace: seis blocos de resultado de teste totalizam 305 testes aprovados e 0 falhas (134 + 29 + 2 + 47 + 92 + 1). A execução direcionada do teste de Ollama também reportou 1 passed / 91 filtered, com instalação do Ollama, pull do modelo, verificação de identidade e streaming `/api/chat` através da Capri.
- Verificações de arquitetura reportaram PASS para direção de dependências Domain/Application/Infrastructure, composição GPUI em Desktop, restrições de import/I/O na view e `unsafe_code` proibido em todos os crates Capri.
- Build Release concluiu. O smoke nativo encontrou um HWND visível e confirmou fechamento da janela e processo terminado com exit code 0.
- Logs completos disponíveis para revisão pelo job x64. Estes resultados validam o snapshot de código indicado; não validam UIA real nem captura Computer Use, que continuam `Unsupported`.

### Draft PR #37 e CI #53211738482

- PR: https://github.com/lmacrifilho-prog/Capri/pull/37 — aberta, `draft=true`, `mergeable=true`, `merged=false`.
- Base: `mission/M0009-controlled-tool-execution` em `5284c50a5e525fe2db7d963769384f17390ed964`; head no evento: `afbfb8e7a642e868e3baf6583fe7a563fa04a9e2`.
- Comparação no momento de criação: 110 commits à frente, 0 atrás; 39 arquivos alterados; 4.376 adições e 122 remoções. O diff contém código e documentos M0013, além de documentos acumulados de governança/produto, M0012 e M0017A. A amplitude exige revisão do escopo e não está aprovada para merge.
- Run PR: https://github.com/lmacrifilho-prog/Capri/actions/runs/53211738482; última consulta: `in_progress`.
- Windows x64 job `164781916665`: setup, checkout e toolchain concluídos; passo de validação do workspace em andamento.
- Windows 11 ARM64 GUI job `164781916984`: checkout, Rust target x64 e configuração do linker MSVC x64 concluídos; passo de build/test do workspace em andamento. Etapa de captura `Capture the Capri window on the Windows 11 desktop and close it` ainda pendente; upload de screenshot também pendente.
- Logs/artifacts desta execução ainda não estavam disponíveis na última consulta; lista de artifacts vazia. Não declarar Windows 11 PASS antes de concluir os jobs e inspecionar o screenshot enviado.
- Não alterar o código nem promover a PR para Ready enquanto a execução estiver ativa; manter Draft e não fazer merge.

### Estado de aceitação

- M0013 permanece `IN_PROGRESS`, 0/6 AC PASS e 6/6 `NOT_VERIFIED`.
- CI x64 e smoke de lifecycle não provam AC-M0013-01 (ausência end-to-end de side effect), AC-M0013-02 (alvo atual exercitado sob janela stale/reutilizada), AC-M0013-03 (falhas reais UIA/captura), AC-M0013-04 (minimização/persistência em captura real), AC-M0013-05 (fronteira completa sem API mutável) nem AC-M0013-06 (teste integrado de inacessibilidade mutável).
- `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`; nenhum merge/release foi realizado.
- Próximo passo: consultar #53211738482 até conclusão; coletar logs e artefatos; inspecionar screenshots; revisar os 39 arquivos da PR e só então decidir se a branch pode seguir para revisão formal. Não marcar AC como PASS com base apenas no build/smoke.
