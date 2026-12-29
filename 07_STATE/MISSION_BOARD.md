## Snapshot vigente — M0012 — 2026-12-29

- Repositório: `lmacrifilho-prog/Capri`.
- Branch integrada da missão: `integration/M0012-browser-supply-chain`.
- HEAD atual da branch/PR: `fc598563823b2510f2337b0251a450a508dfc1b5`. O commit `f41fdf669ec8fdd0480bdb1e4eec29b6e609cd49` contém a extração do helper DNS e o teste determinístico; o commit `f77b9f746a88b1224446f16ba60d2de1ed321c2a` registra evidências/documentação sem alterar código; o HEAD atual `fc598563823b2510f2337b0251a450a508dfc1b5` sincroniza painel, handoff e prompt, sem alterar código.
- `main`: `4940282a88f95b113654cf379df26d96cdd484f2`, inalterada.
- PR #32: aberta, Draft, mergeable; base `mission/M0012-discovery-integration`; **não mesclada**.
- M0012: `IN_PROGRESS / NOT_READY_FOR_DONE`. Os 7/7 AC PASS referem-se apenas ao slice MCP documentado; Browser FR-014/R6 continua Must e bloqueado.
- Evidência DNS: pesquisa isolada #52391503285 SUCCESS (Windows x64, Rust 1.100.1, fmt, Clippy -D warnings, testes workspace e Release). O helper/teste foram incorporados ao branch integrado; a CI integrada atual ainda não terminou.
- CI Windows integrada atual: [run #52528079645](https://github.com/lmacrifilho-prog/Capri/actions/runs/52528079645), HEAD `fc598563823b2510f2337b0251a450a508dfc1b5`; Windows x64, Windows 11 e RustSec/SBOM iniciaram na última consulta.
- Feature graph: [run #52528079650](https://github.com/lmacrifilho-prog/Capri/actions/runs/52528079650), HEAD `fc598563823b2510f2337b0251a450a508dfc1b5`, em execução. A execução anterior #52527530000 passou no código `f41fdf6`; artefato #18146503299, SHA-256 `721c00e60adb6f5dbfa0b1f470d1544002817a785cd8f1474396495b9831cd53`, sem caminho para `paste`, `ravif` ou `rav1e` no grafo analisado.
- Browser research: branch `research/M0012-webview2-session-mode-ordered`, HEAD `789ddaba9702968381a063f83baf8ece690bc36d`; [run #52526271656](https://github.com/lmacrifilho-prog/Capri/actions/runs/52526271656) ainda aparecia em `fmt/Clippy/test/build`, sem resultado do probe incorporado. Essa branch é experimental e não foi integrada.
- DNS: R2/R8 continuam com risco residual; a chamada do resolver do SO não pode ser cancelada à força. O teste comprova a contenção de workers após timeout, não cancelamento do resolver.
- Supply chain: RustSec/SBOM e normalização dos metadados de terceiros têm evidência positiva; R5 continua aberto pela decisão de licença dos quatro pacotes Capri.
- CR-0001: `DRAFT — AWAITING HUMAN DECISION`. FR-014 permanece Must; nenhuma mudança de escopo foi presumida.
- B-008 segue GATED; não habilitar `tools/call`, `resources/read`, OAuth/bearer, STDIO/child process, browser pessoal ou grants Sensitive/Destructive.
- Nenhum merge, release, alteração de `main`, aceitação de advisory ou aceitação humana de risco foi realizado.

## Snapshot vigente — M0012 — pós-CI #1594 e reconciliação da pilha — 2026-12-25

- Repositório `lmacrifilho-prog/Capri`; branch `mission/M0012-discovery-integration`; HEAD de código/CI `7d5847ad7ac6a79680861241a03f270d1e0db6f4`.
- **CI PR #1594 / run `51859224284`** no HEAD acima: Windows x64 job `160330078520` **SUCCESS**; Windows 11 GUI job `160330078266` **SUCCESS**; RustSec/SBOM job `160330078687` **FAIL**. Total: 2/3 jobs SUCCESS; o workflow não está verde por causa do gate de supply chain.
- Windows x64: 361 testes do workspace + `skill_catalog_import` PASS; build Release PASS; integração Ollama oficial PASS (modelo baixado, identidade verificada e streaming `/api/chat`); janela encerrou com ExitCode 0.
- Windows 11 GUI: 361 testes do workspace + `skill_catalog_import` PASS; build Release, smoke de janela, resize/foco/seleção, captura das rotas Skills/Agents/MCP e encerramento limpo PASS. Artefato `17878020993`, 28 arquivos, SHA-256 `0c8a2226d1c1c7026c32352ec4a20c4e01cc3921ceda21e56a6d2275a06ea4e8`. Captura MCP inspecionada: fixture `CI MCP discovery fixture` permanece `Desativado`, indicação `Local · sem conexões`; nenhum botão de discovery/review/revoke foi acionado. A tela explicita que a aprovação local não cria grants, não registra execução nem habilita tools. Captura Agents mostra Aprovar, Negar e Retomar recuperação como ações distintas; nenhum controle de decisão foi acionado. Foreground activation não foi concedida pelo runner.
- **CI push #1593 / run `51859219749`**: Windows x64 `160330019284` terminou SUCCESS; RustSec/SBOM `160330019339` FAIL; GUI skipped pelo evento push. Artefato supply-chain `17877850342`.
- Supply chain no run PR #1594: novo gate de árvore normal/build Windows x64 PASS; CycloneDX 1.6 gerou/validou quatro SBOMs (468/58/59/153 componentes) e upload PASS, artifact `17877342119` (SHA-256 `3beb480996e57036ec45d365dc62c4e171bd4a2316da0dc67ad3018bf2b7b9b6`). `cargo audit --file Cargo.lock --deny warnings` FAIL após examinar 699 dependências: RUSTSEC-2024-0436 (`paste 1.0.15`, unmaintained) e RUSTSEC-2026-0192 (`ttf-parser 0.25.1`, unmaintained). Nenhuma ignore-list foi adicionada; `--deny warnings` permanece.
- O grafo efetivo `capri-desktop`, target `x86_64-pc-windows-msvc`, edges `normal,build` (dev-only excluído) não encontrou caminho para `paste` (`warning: nothing to print`). Isso não remove o advisory do inventário global Cargo.lock nem o faz passar no `cargo audit`. `ttf-parser 0.25.1` está presente no grafo de produção via `gpui`, `gpui_platform`, `gpui_platform_windows` e `gpui_renderer_d3d11`; R5 permanece bloqueado.
- Revisão de licença segue aberta: 25 ocorrências de metadados transitivos não-SPDX e quatro crates Capri sem declaração `license`; não presumir licença do produto nem normalizar metadados sem decisão do titular.
- PR #16: conflito no teste de timeout foi reconciliado sem force-push; branch `mission/M0012-mcp-registry-ui` HEAD `43cf5721079c94f94a420580bf6d3895a2c23625`, GitHub `mergeable=true`. CI #1596 / run `51859352127`: GUI `160330444489` SUCCESS; x64 `160330444828` ainda IN_PROGRESS na última consulta. CI push #1595 / run `51859348133`: x64 `160330431938` ainda IN_PROGRESS.
- PR #22 continua Draft/open, base `mission/M0012-capability-negotiation`, HEAD acima, `mergeable=true`. Nenhuma PR foi mesclada. `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`.
- M0012 permanece **IN_PROGRESS / NOT_READY_FOR_DONE**. **7/7 AC PASS somente no slice MCP atualmente delimitado**, não na missão inteira. FR-014 Browser continua Must e não implementado; CR-0001 aguarda decisão humana; R2/R8 ainda têm residual do resolver DNS bloqueante; R5 está OPEN — AUDIT BLOCKED. B-008 permanece GATED; sem `tools/call`, `resources/read`, OAuth/bearer/secrets, STDIO/child process, browser pessoal ou grants Sensitive/Destructive.
- Nenhum merge, fechamento de PR, alteração da baseline, aceitação de advisory ou release foi realizado.
## Snapshot vigente — M0012 — pós-CI #1579 — 2026-12-25

- Repo `lmacrifilho-prog/Capri`; branch `mission/M0012-discovery-integration`; último HEAD documental validado por CI `823129e6adc67558a09f21c3784aa0266201013b`; código validado `1a0a82943f717a9d26d911eafe9f09683620265c`. Esta sincronização documental cria um novo HEAD.
- CI #1579 / run `51837092615`: **2/2 SUCCESS**, Windows x64 e Windows 11 Enterprise ARM64/target x64. Em cada ambiente: 361 testes centrais; adicionalmente passou `skill_catalog_import`; Rustfmt, Clippy `-D warnings` e Release.
- Smoke Ollama real 1/1 no x64. GUI Windows 11: artefato #17869705103 inspecionado; fixture MCP Disabled; Tab/Enter navegaram até “Painel operacional”; nenhum botão MCP de discovery/review/revoke foi clicado.
- CI #1578 / run `51835691410`: CANCELLED por supersessão; não foi falha de teste.
- ACs M0012: **7/7 PASS** (AC-07 limitado à rejeição de resposta HTTP 401 `invalid_token` sem credenciais/retry; sem token real/OAuth por DEC-020).
- **Prontidão:** `NOT_READY_FOR_DONE`. FR-014-Browser permanece não entregue (PD-M0002-05 OPEN); auditoria formal de supply chain/R5 pendente; resíduos DNS/runtime R2/R8 precisam de mitigação ou aceitação explícita; cadeia PR #16–#22 precisa ser reconciliada.
- CR-0001 em rascunho. Nenhuma alteração de baseline aplicada. PR #22 segue Draft/open e foi revalidada mergeable clean; PR #16 segue reportada dirty. `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`.
- Nenhum merge, fechamento de PR, release ou grant Sensitive/Destructive autorizado.


# Quadro de missões — Capri

**Atualizado:** 2026-12-25  
**Main:** `4940282a88f95b113654cf379df26d96cdd484f2` (inalterada). **Branch M0008:** `mission/M0008-conversation-context-history`. **Branch M0009:** `mission/M0009-controlled-tool-execution` (inclui M0010 pelo merge commit `d8e39f2d8d917e51c3e9d94e2aceb7a38fa22c43`). **Branch M0010:** `mission/M0010-skill-system`. **Branch M0011:** `mission/M0011-agent-orchestration`. **Branch M0012:** `mission/M0012-discovery-integration`.  
**PR #7 (M0008):** Draft, aberta e não mesclada. **PR #8 (M0009):** Draft, empilhada sobre a branch M0008 e não mesclada. **PR #9 (M0010):** merged em M0009. **PR #13 (M0011):** merged na branch M0009 em 2026-12-24. **PR #14 (M0012):** Draft e aberta, base M0009.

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
| **M0012** | **P03** | **IN_PROGRESS** | **7/7 AC PASS somente no slice MCP delimitado; DoD bloqueado por Browser/CR-0001, R5 audit BLOCKED (SBOM PASS; RustSec nega 2 advisories unmaintained), R2/R8 e CI integrada final; #1594 Windows x64 + GUI PASS, supply-chain FAIL; PR #16/#22 mergeable** | M0009, M0011 — DONE por evidência e integração em branch |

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
