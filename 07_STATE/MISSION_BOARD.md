## Snapshot vigente — M0012 — atualização de execução e revisão Browser — 2026-12-26

- **Tipo de transferência:** `MISSION_INCOMPLETE`; missão ativa permanece M0012, fase P03, `IN_PROGRESS / NOT_READY_FOR_DONE`. Não iniciar missão posterior.
- **Produto:** Capri 1.0, desktop Rust + GPUI; ChatGPT no navegador conduz desenvolvimento; playbook Markdown 2.1.0. Windows 10 22H2 continua alvo de compatibilidade escolhido (com ressalva do ciclo de suporte); Windows 11 é alvo secundário.
- **Repo:** `lmacrifilho-prog/Capri`. Branch de missão `mission/M0012-discovery-integration`, HEAD inspecionado `e38b119ac9c9248cdc040594e0d8169dd34b9dac` (base da pilha atual). `main` não foi alterada e permanece `4940282a88f95b113654cf379df26d96cdd484f2`. Estado local de working tree não se aplica; trabalho ocorreu por commits em branches GitHub separadas.
- **PR #22:** Draft/open, branch principal de implementação M0012, base `mission/M0012-capability-negotiation`; código parcial MCP + Browser presente.
- **PR #23:** Draft/open, branch `fix/M0012-webview2-package-hash`, base M0012; HEAD `8f8e3a524a1a65837e7071d89f7ff049c0308320`. Corrige fallback de SHA-512 do pacote WebView2 via metadados oficiais NuGet com validação de ID/versão, SHA512/64 bytes, tamanho, PE architecture e Authenticode Microsoft. Acrescenta `fix/**` ao filtro de branch-base da CI para PRs empilhadas.
- **PR #23 CI #1634** / run `51937057660`: job RustSec/SBOM falhou. Quatro SBOMs CycloneDX 1.6 foram geradas e validadas (468/58/59/153 componentes); artifact `17908540288`, digest SHA-256 `d0a907e96fe924e89e89f2507bfa29b110c611bc5ba749d444eacbe0fb30e2e4`. `cargo audit --file Cargo.lock --deny warnings` negou RUSTSEC-2024-0436 (`paste 1.0.15`) e RUSTSEC-2026-0192 (`ttf-parser 0.25.1`); ambos sem fixed upgrade no advisory atual. Os jobs Windows x64 e Windows 11 ainda estavam `in_progress` na última consulta. Não é CI verde.
- **PR #24:** Draft/open, branch `test/M0012-browser-ui-explicit-launch`, base M0012; HEAD `9efd54f0894ac02df2aa7d3dd668941467f18a8f`. Contém teste GPUI Windows com port recorder: renderização, vazio e whitespace não iniciam; clique explícito com URL HTTPS envia uma única URL aparada. Não inicia rede nem WebView2 real. Também corrige o workflow para testar $? imediatamente após chamar o script PowerShell.
- **PR #24 CI #1636** / run `51937166538`: falhou em Rustfmt antes de build/test nos dois ambientes Windows; correção aplicada no HEAD atual #24. **CI #1637** / run `51937298104`: job RustSec/SBOM terminou FAIL pelos mesmos advisories paste/ttf-parser; quatro SBOMs CycloneDX 1.6 foram validadas (468/58/59/153 componentes), artifact `17908242046`, SHA-256 `5bbd7eb5f690131a4de32fc9730b5c2422a5b18fe86e5376948e8e7618a1bffa`. Jobs Windows x64 e GUI ARM64/target x64 ainda estavam `in_progress` na última consulta.
- **PR #23 CI #1634** job supply-chain falhou como acima; o fallback NuGet ainda exige validação Windows x64/ARM64 antes de ser considerado comprovado. Nenhuma PR foi mesclada; nenhuma foi convertida de Draft.
- **Browser:** revisão estática em `07_STATE/EVIDENCE/M0012/BROWSER-IMPLEMENTATION-REVIEW-2026-12-26.md`. Existe implementação parcial no HEAD M0012: port Application, UI por clique/Enter, adapter WebView2, perfil de sessão sob LocalAppData com ACL privada e modo privado; Web Messages/host objects/DevTools/extensions/SSO/autofill/password autosave/popups/downloads/permissões negados. Isso corrige afirmação antiga de ausência total de código, mas **não** prova runtime end-to-end. Smoke atual não abre a janela WebView2 separada. A policy de sub-recursos não resolve DNS nem fixa IP ao socket; DNS rebinding permanece risco.
- **Critérios:** 7/7 AC-M0012 PASS somente para o slice MCP delimitado; não equivalem a Browser PASS ou M0012 DONE. FR-014 continua Must.
- **Gates:** R5 supply chain OPEN — RustSec falha e revisão das licenças ainda pendente; R2/R8 DNS resolver do SO é bloqueante e não cancelável à força apesar do deadline/gate de uma vaga; R6 Browser parcial e não verificado; CR-0001 continua DRAFT awaiting human decision; PR chain ainda precisa reconciliação e CI final no HEAD integrado. B-008 GATED.
- **Limites:** sem `tools/call`, `resources/read`, OAuth/bearer/credenciais reais, STDIO/child process, Browser pessoal/cookies pessoais ou grants Sensitive/Destructive. Sem merge, force-push, alteração de `main`, baseline, requisito, CR ou release sem autorização humana específica.
- **Próxima ação:** consultar conclusão/logs #1634 e #1637; se houver falha, corrigir em nova alteração segura e reexecutar. Em seguida adicionar smoke Windows dedicado da janela WebView2 e planejar enforcement DNS/pinning para top-level e sub-recursos. Manter M0012 ativa até todos os gates e revisão humana.

---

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

## Revalidação CI e correção do wrapper PowerShell — 2026-12-26

- Runs antigos #1634 (PR #23) e #1637 (PR #24) foram concluídos/cancelados após atualização de commit. Em #1634, o fallback NuGet comprovou SHA-512 e preparou WebView2Loader.dll x64 com SHA-256 DD047A017443D2464760E48A135908E95A87D4B2A08E12E2B60CE54D94596044. A falha imediata era o wrapper ler LASTEXITCODE após invocar um .ps1, reutilizando código nativo anterior, apesar da invocação ter terminado com PASS.
- Corrigido nos branches #23 e #24: o workflow captura $? imediatamente após a invocação do prepare-webview2-loader.ps1 e testa o booleano capturado, sem remover verificações internas do script.
- Novas execuções no HEAD atualizado: #1638 / run 51937937750 para PR #23 (head 228b95695a488d9967de312311a25ff2c0ecb857) e #1639 / run 51937944787 para PR #24 (head 9efd54f0894ac02df2aa7d3dd668941467f18a8f). As duas estavam in_progress na última consulta.
- #1634 e #1637 tiveram RustSec/SBOM FAIL por RUSTSEC-2024-0436 e RUSTSEC-2026-0192; SBOMs foram geradas nos dois. #1638/#1639 precisam provar novamente jobs Windows e manter R5 aberto enquanto audit negar.

## Estado atualizado das PRs e CI — 2026-12-26

| PR | Branch | HEAD | Base | Estado |
|---|---|---|---|---|
| #22 | mission/M0012-capability-negotiation | e38b119ac9c9248cdc040594e0d8169dd34b9dac | branch M0012 anterior | Draft/open |
| #23 | fix/M0012-webview2-package-hash | 228b95695a488d9967de312311a25ff2c0ecb857 | mission/M0012-discovery-integration | Draft/open, mergeable |
| #24 | test/M0012-browser-ui-explicit-launch | f6964aefed04d463d886ea8eee9d889bf595e509 | mission/M0012-discovery-integration | Draft/open, mergeable |
| #25 | docs/M0012-browser-implementation-audit | 8cee03fdc8d89ce4621150aa65f37d15bca51932 | mission/M0012-discovery-integration | Draft/open, mergeable |
| #26 | test/M0012-browser-runtime-smoke | b19195f0dbb73da4ed48fce91b698b3f67dfc57b | fix/M0012-webview2-package-hash | Draft/open, mergeable |

A branch main permanece em SHA 4940282a88f95b113654cf379df26d96cdd484f2. Não houve merge, fechamento ou mudança de Draft para Ready.

### Novas validações

- **#1638 / run 51937937750**, PR #23, HEAD 228b95695a488d9967de312311a25ff2c0ecb857: RustSec/SBOM FAIL pelos advisories paste 1.0.15 e ttf-parser 0.25.1; jobs Windows x64 e Windows 11 ARM64/target x64 ainda in_progress.
- **#1644 / run 51939185954**, PR #24, HEAD f6964aefed04d463d886ea8eee9d889bf595e509: jobs Windows x64, Windows 11 GUI ARM64/target x64 e RustSec/SBOM in_progress na última consulta. O teste UI agora usa viewport normal 1600x1800 e content_scroll.scroll_to_bottom() antes de exigir o painel e o botão Browser.
- **#1643 / run 51938790851**, PR #26, HEAD b19195f0dbb73da4ed48fce91b698b3f67dfc57b: RustSec/SBOM FAIL pelos advisories conhecidos; jobs Windows x64 e GUI ARM64/target x64 in_progress na última consulta. O job GUI precisa executar -BrowserSession, capturar a janela WebView2 isolada, fechá-la e validar remoção ou DACL protegida do perfil.
- A saída de logs de jobs ainda in_progress pode não estar disponível. Não inferir sucesso por ausência de log nem de status final.

### Escopo da PR #26

A feature ci-browser-session-smoke e variável CAPRI_CI_BROWSER_SESSION_SMOKE fazem o composition root solicitar a abertura de uma sessão https://example.com/ somente no build/runner CI. O script identifica o HWND pelo título “Capri — Navegador isolado” e pelo PID, captura essa janela separadamente, envia WM_CLOSE, verifica que a janela principal continua ativa e aguarda cleanup do diretório Session-*. Se persistir, só aceita DACL protegida com usuário atual, SYSTEM e Administrators; não remove manualmente nem amplia permissões.

Esse smoke não valida DNS pinning/rebinding, conteúdo da página, autenticação, cookies nem crash recovery. A PR #24 continua responsável pelo teste UI→Application via recorder. FR-014 e Browser continuam sem PASS até resolver residual DNS e concluir os testes runtime.



## Snapshot live — 2026-12-26 — PRs #23–#26

Estado consultado no GitHub:
- PR #23 Draft/open, base `mission/M0012-discovery-integration`, HEAD `228b95695a488d9967de312311a25ff2c0ecb857`, mergeable. CI #1638 / run `51937937750`: **Windows x64 SUCCESS; Windows 11 ARM64 host / x64 target SUCCESS; RustSec/SBOM FAIL**. Os dois jobs Windows completaram. O log ARM64 confirma SHA-512 por metadados NuGet oficiais e DLL WebView2 x64 preparada com validação PE/Authenticode. Smoke da janela principal terminou ExitCode 0. O gate total permanece vermelho por RustSec.
- PR #24 Draft/open, base M0012, HEAD `bdd3b3d71c5d55afc0e8d783d0c4f3f394b6c1dc`, mergeable. CI #1649 / run `51939990235` estava `in_progress`; audit R5 já falhou pelos advisories, e os dois jobs Windows ainda estavam ativos. O teste GPUI foi atualizado para fazer primeiro draw, scroll-to-bottom, segundo draw e então conferir painel/botão Browser. A falha #1644 (viewport/scroll sem primeiro layout) permanece no histórico, não como resultado do HEAD atual.
- PR #25 Draft/open, base M0012, HEAD documental `ce5e18eacadea30c329bb93f20d53d939812b6cc`, mergeable. Contém revisão estática, correções factuais, handoff e prompt de continuidade; continua apenas documental.
- PR #26 Draft/open, base `fix/M0012-webview2-package-hash`, HEAD `a696003658b1f41965212eb8ec06bd5d0899ee53`, mergeable. CI #1650 / run `51940109284` estava `in_progress`; RustSec/SBOM já falhou e os dois jobs Windows estavam ativos. O fixture exige janela WebView2 separada, NavigationCompleted success, origem HTTPS example.com/, título Example Domain, captura, WM_CLOSE sem encerrar janela principal e cleanup ou DACL protegida de perfil.
- Main SHA `4940282a88f95b113654cf379df26d96cdd484f2`; nenhuma PR foi mesclada/fechada ou marcada Ready.

### Gate de dependências R5

O audit global continua bloqueado por RUSTSEC-2024-0436 (`paste 1.0.15`, unmaintained) e RUSTSEC-2026-0192 (`ttf-parser 0.25.1`, unmaintained). O lockfile associa `paste` ao grafo AVIF `rav1e`/imagem; `ttf-parser` está no grafo de renderização/fontes GPUI e outros renderizadores. Nenhuma allowlist, waiver ou redução de `--deny warnings` foi feita. Sem correção upstream compatível ou decisão humana formal, R5 permanece OPEN.


## Snapshot atualizado — Browser runtime, R5 e PR #24 — 2026-12-26

- Missão ativa: M0012, `IN_PROGRESS / NOT_READY_FOR_DONE`; os 7/7 AC PASS continuam limitados ao slice MCP.
- PR #23 Draft/open, head `228b95695a488d9967de312311a25ff2c0ecb857`: CI #1638 / run `51937937750` terminou com Windows x64 SUCCESS, Windows 11 ARM64 host/x64 target SUCCESS, RustSec/SBOM FAIL.
- PR #26 Draft/open, head `a696003658b1f41965212eb8ec06bd5d0899ee53`: CI #1650 / run `51940109284` terminou com Windows x64 SUCCESS, GUI Windows 11 ARM64 host/x64 target SUCCESS, RustSec/SBOM FAIL. A GUI confirmou a janela WebView2 separada, `NavigationCompleted success=true`, `https://example.com/`, title `Example Domain`, captura e WM_CLOSE sem terminar o host. O perfil foi retido por arquivos bloqueados, mas a DACL foi verificada e restrita a usuário atual, SYSTEM e Administrators. Artifact `17909895653`, 37 arquivos, SHA-256 `5b05150195c8da1fa3a20ef6849036cf9ae0daf9eeae000cfbc98cfc674a799c`.
- PR #24 Draft/open, head `dbc1b2bf864faa3575f12601507260a5478bc15a`: painel Browser movido para o início da página MCP antes do inventário; teste GPUI removido da dependência de scroll sintético. CI #1651 / run `51963505573` estava `in_progress` nos jobs Windows x64, Windows 11 GUI ARM64/x64 e RustSec/SBOM na última consulta.
- PR #25 documental Draft/open; confirmar head no GitHub após esta atualização. PR #22 também continua Draft/open. Nenhuma PR foi mesclada, fechada ou marcada Ready.
- `main` continua no SHA `4940282a88f95b113654cf379df26d96cdd484f2`.
- Browser: smoke runtime parcial comprovado somente no runner Windows 11 ARM64 host/x64 target. Não há prova de Browser host x64, Windows 10 22H2, cleanup físico do perfil, crash recovery, nem DNS pinning/rebinding para sub-recursos. FR-014 continua Must e não recebe PASS.
- R5: `cargo audit --deny warnings` segue FAIL por RUSTSEC-2024-0436 (`paste 1.0.15`) e RUSTSEC-2026-0192 (`ttf-parser 0.25.1`). `pastey` e `skrifa` são apenas caminhos possíveis de upstream; nenhuma substituição ou waiver foi aplicada. Revisão de licenças ainda aberta.
- Próximas ações: concluir CI #1651; atualizar os documentos com o resultado; projetar DNS enforcement (incluindo sub-recursos) e investigação/upstream de dependências sem enfraquecer gates.



## Atualização posterior — 2026-12-26 — Browser runtime #1650 e correção do teste UI

### PR #26 — evidência runtime confirmada

CI #1650 / run `51940109284`, HEAD `a696003658b1f41965212eb8ec06bd5d0899ee53`:
- Job Windows 11 ARM64 host / x64 target: **SUCCESS**.
- Job Windows x64 MSVC: **SUCCESS**.
- Log: `PASS: WebView2 NavigationCompleted success; source=https://example.com/; title=Example Domain.`
- Captura separada da janela Browser produzida.
- WM_CLOSE fechou a janela Browser; processo principal saiu com ExitCode=0.
- O perfil permaneceu no disco após o fechamento; script validou DACL protegida com apenas usuário atual, SYSTEM e Administrators. Isso comprova ACL segura, não cleanup efetivo.
- Artifact GUI: https://github.com/lmacrifilho-prog/Capri/actions/runs/51940109284/artifacts/17909895653
- RustSec/SBOM permanece FAIL; quatro SBOMs CycloneDX foram geradas e publicadas.

### PR #24 — correção do teste GPUI

- CI #1644 e #1649 falharam na asserção de que `mcp-isolated-browser-panel` estava montado; o teste tentava trocar de rota depois do primeiro render e depender de scroll/layout.
- O teste agora inicializa `CapriRootView` diretamente em `AppRoute::McpServers`, desenha a árvore inicial e testa o contrato de lançamento explícito, sem pretender validar navegação lateral.
- HEAD atual: `013149aa5155f1aca53082c187e24be0d3efd3be`.
- CI #1659 / run `51967334595` foi criada para esse HEAD e estava queued na última consulta. Não declarar PASS até concluir os jobs Windows e inspecionar o teste específico.

### Segurança e governança

- `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`.
- PRs #23–#26 continuam Draft; nenhuma mesclagem/Ready foi feita.
- PR #26 comprova navegação top-level em runner, mas não DNS pinning/rebinding de sub-recursos, redirects adversariais, autenticação ou crash recovery.
- R5 continua bloqueado por RUSTSEC-2024-0436 (`paste 1.0.15`) e RUSTSEC-2026-0192 (`ttf-parser 0.25.1`); não criar allowlist/waiver nem enfraquecer audit.
- FR-014 e Browser não podem ser promovidos a PASS global antes da resolução do DNS residual e dos critérios de lifecycle/segurança.


## Atualização de implementação do filtro source-aware — PR #27 — 2026-12-26

- PR #27 Draft/open, branch `fix/M0012-webview2-source-kind-fail-closed`, base `fix/M0012-webview2-package-hash`, HEAD atual `4a4c8c58f5bfec62480ce73bf3ea7efd91d6c764`.
- Vendor local do `windows-webview 0.101.0` no snapshot upstream `microsoft/windows-rs@cdb96e7fe28ed59414ae756b7f5bd627a6d6f189`; licenças MIT/Apache preservadas.
- A alteração em `protocol.rs` exige `ICoreWebView2_22` e usa `AddWebResourceRequestedFilterWithRequestSourceKinds` com source kinds ALL e resource context ALL; o erro QueryInterface agora propaga e não existe fallback para a API legada.
- CI #1657 / run `51966455977` demonstrou uma falha de configuração do vendoring: faltavam features `std` e `proc-macros` de `windows-core`, provocando macros `implement_decl_sta` ausentes e erros COM em cascata. Ajustado o manifest para ativar essas features e normalizado o lockfile. Também removido o diagnóstico temporário e restaurados os comandos `--locked`.
- CI #1658 / run `51967123207`, no HEAD atual, estava em execução nos jobs Windows x64, GUI ARM64/x64 e RustSec/SBOM na última consulta. Nenhum PASS do wrapper é reivindicado até compilar nos dois alvos e executar os testes.
- A mudança remove o fallback legado, mas não prova ainda que iframe cross-origin/service workers/shared workers chegam ao callback no Runtime efetivo. A CI #1650 anterior validou apenas a navegação top-level `example.com`.

## Atualização do teste de UI — PR #24 — 2026-12-26

- A inspeção dos testes GPUI mostrou que `debug_bounds` requer `debug_selector`; `.id(...)` sozinho não cria o seletor consultável pelo teste.
- O painel `mcp-isolated-browser-panel` e o botão `browser-open-session` agora têm seletores de depuração explícitos. O teste usa `runtime_with_reviewable_mcp_tools()`, o mesmo fixture da cobertura MCP que já passa, em vez do registro MCP vazio.
- PR #24 continua Draft/open. CI #1656 / run `51966208078`, HEAD `3dda0b5512dac9bc1f6389f721e6c21f437f44d7`, ainda estava executando os dois jobs Windows; RustSec/SBOM falhou pelos advisories já conhecidos.
- Não promover o teste de UI a PASS até que o teste `browser_launch_requires_explicit_click_and_delegates_typed_https_url` passe no x64 e no ARM64 host/x64 target.


## Snapshot live — UI PASS ARM64, release fork exata e teste cross-origin — 2026-12-26

- **PR #24** Draft/open, HEAD `013149aa5155f1aca53082c187e24be0d3efd3be`, base `mission/M0012-discovery-integration`. CI #1659 / run `51967334595`: GUI Windows 11 ARM64 host/x64 target **SUCCESS**. Logs confirm `147 passed` Application tests and `34 passed` GPUI tests; o teste `browser_launch_requires_explicit_click_and_delegates_typed_https_url` passou. Artifact GUI #17919577207, 28 arquivos, SHA-256 `da9221192f04e9dea0f351c89440d5afb81e055fa5d96d486fa0af48b85ba761`. Job Windows x64 ainda `in_progress`; RustSec/SBOM FAIL pelos dois advisories.
- **PR #27** Draft/open, HEAD `f729cfaac9ac5fce18e87d1cd57e2755efd3b9c7`, base `fix/M0012-webview2-package-hash`. O fork foi substituído pela fonte exata do pacote publicado `windows-webview 0.101.0`, upstream commit `ac9f713f12ba61f08ad93636c7b5d602988b8320` (VCS metadata .cargo_vcs_info.json). Só `protocol.rs` altera comportamento: exige `ICoreWebView2_22` e source kinds ALL + resource context ALL; QueryInterface failure não cai no filtro legado. CI #1663 / run `51968279917`: RustSec/SBOM FAIL; jobs Windows x64 e GUI ARM64/x64 ainda `in_progress` na última consulta. Não existe PASS do wrapper até as duas compilações encerrarem.
- **PR #28** Draft/open, HEAD `6fa7eae51715bc970d59be33dc729124389159d3`, base `fix/M0012-webview2-source-kind-fail-closed`. CI #1664 / run `51968734796` estava em progresso. O fixture injeta iframe para `https://example.org/` depois da navegação inicial `example.com`; o handler aplica BrowserNavigationPolicy, registra marcador local e responde HTML estático. PowerShell exige a URI exata, provando que a requisição cross-origin alcançou o callback sem ir à rede externa.
- **PR #26** permanece Draft/open, HEAD `a696003658b1f41965212eb8ec06bd5d0899ee53`; CI #1650 já passou os dois jobs Windows e comprovou navegação top-level, captura e fechamento. O perfil foi retido com DACL protegida.
- `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`; nenhuma PR foi mesclada ou marcada Ready.
- Browser ainda não fecha FR-014: o novo teste #28 cobrirá iframe cross-origin se passar, mas workers, DNS pinning/rebinding, host x64 Browser, Windows 10 22H2, cleanup físico e crash recovery continuam sem prova. R5 permanece aberto por paste/ttf-parser.


## Atualização live — UI PASS, source-kind fail-closed e fixture cross-origin — 2026-12-26

- **PR #24 / CI #1659** — HEAD `013149aa5155f1aca53082c187e24be0d3efd3be`: Windows x64 PASS; Windows 11 ARM64 host/x64 target PASS; teste `browser_launch_requires_explicit_click_and_delegates_typed_https_url` PASS. GUI runner: 147 testes Application e 34 GPUI aprovados. Artifact `17919577207`, 28 arquivos, SHA-256 `da9221192f04e9dea0f351c89440d5afb81e055fa5d96d486fa0af48b85ba761`. RustSec/SBOM FAIL apenas pelos advisories transitivos; PR permanece Draft.
- **PR #27 / CI #1663** — HEAD anterior `f729cfaac9ac5fce18e87d1cd57e2755efd3b9c7`: GUI Windows 11 ARM64 host/x64 target SUCCESS com build release e smoke da janela principal; o job x64 foi cancelado por um novo commit que remove warnings redundantes. O log mostrou que o wrapper compilou e a API source-kind-aware passou no GUI runner. HEAD atual `63cd645091e7848cf8b0f21d3bab06b55b951f7a` remove dois blocos unsafe redundantes no cast COM; CI #1665 / run `51969538585` está ativa nos dois jobs Windows e RustSec.
- **PR #28 / CI #1664** — HEAD `6fa7eae51715bc970d59be33dc729124389159d3`, base #27: fixture injeta iframe cross-origin para `https://example.org/`, marca localmente o evento source-aware e responde HTML estático, sem rede externa. O PowerShell exige a URI exata no marcador. CI #1664 / run `51968734796` estava em andamento nos jobs Windows; RustSec/SBOM já havia falhado pelos advisories conhecidos.
- **Fonte do fork #27:** pacote publicado `windows-webview 0.101.0`, VCS commit `ac9f713f12ba61f08ad93636c7b5d602988b8320`; somente o helper de registro do filtro em `protocol.rs` é alterado para exigir `ICoreWebView2_22` sem fallback legado. A primeira tentativa com master posterior foi descartada por incompatibilidade de macros; não é a base atual.
- **Segurança ainda aberta:** o fixture #28 prova somente iframe cross-origin. Service workers/shared workers continuam por testar. DNS rebinding/TOCTOU e pinning ao socket não foram implementados. Runtime smoke #1650 mantém prova top-level e lifecycle em Windows 11 ARM64/x64, mas perfil físico ficou retido com DACL protegida. Win10 22H2, host x64 Browser, crash recovery e cleanup físico seguem pendentes.
- **R5:** cargo audit continua FAIL por RUSTSEC-2024-0436 (paste 1.0.15) e RUSTSEC-2026-0192 (ttf-parser 0.25.1). Nenhuma allowlist/waiver ou relaxamento do gate.
- Todas as PRs #22–#28 permanecem Draft/open. Main continua `4940282a88f95b113654cf379df26d96cdd484f2`. M0012 segue `IN_PROGRESS / NOT_READY_FOR_DONE` e FR-014 continua Must.


## Atualização de execução e lifecycle — 2026-12-26

- **PR #24 / CI #1659 / run 51967334595:** encerrada. Windows x64 MSVC e Windows 11 ARM64 host / x64 target **SUCCESS**. O teste `browser_launch_requires_explicit_click_and_delegates_typed_https_url` passou; o runner GUI registrou 147 testes Application e 34 GPUI aprovados. O único job vermelho foi RustSec/SBOM, pelos dois advisories listados abaixo. PR permanece Draft.
- **PR #27 / CI #1665 / run 51969538585:** Windows x64 e GUI ARM64 host / x64 target **SUCCESS**; RustSec/SBOM falhou apenas no passo de audit. A alteração exige `ICoreWebView2_22` e mantém o filtro source-kind-aware sem fallback legado.
- **PR #28 / CI #1664 / run 51968734796:** Windows x64 e GUI ARM64 host / x64 target **SUCCESS**; RustSec/SBOM falhou apenas no audit. O smoke confirma que o iframe cross-origin `https://example.org/` alcança o callback source-aware e recebe resposta HTML local; não prova DNS pinning, service workers ou shared workers.
- **PR #23 / branch `fix/M0012-webview2-package-hash`:** HEAD atualizado para `e712ae532254444bdf27a891104f3e1e574035d7`. Adicionada limpeza de perfil WebView2 com até nove tentativas, intervalo de 250 ms, somente para os erros Win32 32/33 (sharing/lock violation); NotFound é idempotente. Erros de ACL/permissão não são repetidos, a DACL não é alterada e o fallback mantém o diretório protegido em caso de falha. Incluídos testes unitários para retry transitório e falha imediata de permissão.
- **Validação da limpeza:** CI #1666 / run 51988170787 falhou apenas porque `cargo fmt --check` apontou uma linha em branco adicional; isso foi corrigido no commit `e712ae5`. CI #1667 / run 51988312526 foi disparada no HEAD corrigido e está **IN_PROGRESS** nos dois jobs Windows e no audit RustSec/SBOM. Não declarar PASS antes do encerramento.
- **PR #26 / CI #1650 / run 51940109284:** smoke de runtime WebView2 segue comprovado para navegação top-level em `https://example.com/`, título `Example Domain`, captura da janela isolada e WM_CLOSE sem encerrar a janela principal. O perfil ficou retido com DACL protegida; o novo helper de retry ainda precisa de comprovação no smoke Browser real. PR permanece Draft.
- **R5 / dependências:** `ttf-parser 0.25.1` é alcançado pelo GPUI 0.3.0 e o advisory RUSTSEC-2026-0192 não lista versão corrigida; `paste 1.0.15` aparece por uma cadeia opcional de AVIF (`image → ravif → rav1e`) e não aparece no grafo de dependências normal/build Windows x64 verificado, embora continue no lockfile auditado. O cargo-audit continua com `--deny warnings`; não adicionar waiver, allowlist ou exclusão artificial. Tratar remoções/upgrades somente com substituição compatível e validação completa.
- **Estado de fechamento:** M0012 continua `IN_PROGRESS / NOT_READY_FOR_DONE`; FR-014 permanece Must e Browser permanece parcial. DNS rebinding/TOCTOU e pinning ao socket, redirects adversariais, workers, crash recovery, cleanup físico no Browser runtime e cobertura adicional de plataformas ainda não estão comprovados. CR-0001 continua DRAFT — AWAITING HUMAN DECISION.
- **Governança:** todas as PRs continuam Draft/open; nenhuma mesclagem foi feita. `main` permanece em `4940282a88f95b113654cf379df26d96cdd484f2`.


## Atualização de continuidade — 2026-12-26 (18:28 UTC)

- **PR #23 / CI #1668 / run 51988850828:** HEAD `a2432abe8d40a36840a37d5da512141892ced9f0`. O cleanup usa retry limitado para Win32 32/33, NotFound idempotente e falha imediata em ACL/permissão. A etapa RustSec terminou FAIL apenas no audit; SBOM foi gerada, validada e enviada. Os dois jobs Windows permanecem IN_PROGRESS na etapa de validação/build. O HEAD precisa completar Windows x64 e ARM64 host/x64 target antes de ser considerado validado.
- **PR #26 — Browser runtime smoke:** HEAD atualizado a `0764f0ab7f9dd1b0ded4cb51d3af4514d4e92a2c` com o mesmo helper e os testes unitários, preservando a instrumentação BrowserSession. Nenhuma nova execução CI foi associada ao SHA nas consultas; portanto a remoção física do perfil WebView2 ainda não foi comprovada neste HEAD. CI #1650 do HEAD anterior segue evidência válida de navegação top-level, screenshot, WM_CLOSE e DACL restrita, mas o perfil persistiu.
- **PR #29 / CI #1670 / run 51989459600:** HEAD atual `f78ea94416e82401c031d58ff809e10547f404aa`. A primeira tentativa #1669 foi cancelada quando o commit seguinte corrigiu uma divergência de Rustfmt; o HEAD anterior não chegou aos testes funcionais. A execução #1670 está IN_PROGRESS nos dois jobs Windows e no audit. O incremento rejeita literais IPv6 de transição/especiais (IPv4-compatible, 6to4, Teredo/protocol-assignment, NAT64, site-local, discard-only e documentação), e adiciona vetores negativos/positivos; **não resolve DNS nem fixa IP no socket**.
- **R5:** o audit no #1668 permanece vermelho por RUSTSEC-2024-0436 (`paste 1.0.15`) e RUSTSEC-2026-0192 (`ttf-parser 0.25.1`). Os avisos são de crates não mantidos, sem versões corrigidas indicadas; `ttf-parser` é dependência ativa via GPUI, enquanto `paste` está no lockfile pela cadeia AVIF opcional e fora do grafo Windows x64 normal/build inspecionado. Manter `cargo audit --deny warnings`; sem waiver, allowlist ou ocultação.
- **Segurança Browser:** o gate DNS rebinding/TOCTOU com pinning ao socket permanece aberto; também pendem redirects adversariais, service/shared workers, crash recovery, cobertura de Win10 22H2/host x64 Browser e cleanup real do perfil no BrowserSession após o novo helper.
- **Governança:** PRs #23–#29 permanecem Draft/open. Nenhum merge foi executado. `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`. M0012 permanece `IN_PROGRESS / NOT_READY_FOR_DONE`; FR-014 continua Must; CR-0001 continua DRAFT — AWAITING HUMAN DECISION.


## Atualização live M0012 — 2026-12-26

- CI #1668 / PR #23: Windows x64 e Windows 11 ARM64 host/x64 target PASS; testes do cleanup helper para lock transitório e permissão passaram no runner GUI. Audit RustSec FAIL; SBOMs geradas/validadas/publicadas.
- CI #1670 / PR #29: Windows x64 e ARM64 host/x64 target PASS. Os logs confirmam execução e aprovação dos testes da policy IPv6; RustSec/SBOM foi o único job em failure.
- PR #26: HEAD `c6626b5d5a3589a2a49e63ee3f681e2ffdbc5bde`, com dois testes de cleanup adicionais; sem CI associada ao SHA. Remoção física do perfil no runtime Browser ainda NOT_VERIFIED; #1650 é evidência do HEAD anterior com fallback DACL.
- R5, DNS rebinding/TOCTOU, redirects, service/shared workers e crash recovery permanecem OPEN. CR-0001 aguarda decisão humana; FR-014 segue Must.
- PRs #23–#29 continuam Draft/open; sem merge; `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`. M0012 não está pronta para DONE.

## Atualização de branch PR #26 — CI #1673 — 2026-12-26

- PR #26 HEAD `7beddce1045a92380130376fce5897b361d8ac50`; branch reconciliada com a base #23, `ahead_by=17 / behind_by=0`, GitHub `mergeable=true`, Draft.
- CI #1671 cancelada após encontrar whitespace de rustfmt; fix no commit `9f8459e94fa45f555020bca475be543b8880690b`. CI #1672 cancelada durante novo avanço de branch. CI #1673 / run `52025293874` é a validação mais recente e estava em andamento no último snapshot.
- Cleanup de perfil permanece NOT_VERIFIED até CI #1673 demonstrar remoção física ou fallback DACL segura, com logs/artefatos correspondentes.
- PR #27 source-kind-aware não está integrada na branch #26. FR-014 Must; M0012 NOT_READY_FOR_DONE.

## CI #1673 — snapshot parcial — 2026-12-26

- PR #26 HEAD `7beddce1045a92380130376fce5897b361d8ac50`, mergeable=true, Draft.
- Run #1673 / `52025293874`: job RustSec/SBOM FAIL apenas no `cargo audit --deny warnings`; active Windows x64 production dependency inspection PASS; quatro SBOMs CycloneDX validadas e publicadas (468/58/59/153 componentes, artifact ID `17942556477`). Advisory list: paste e ttf-parser.
- Jobs Windows x64 e Windows 11 ARM64 GUI ainda IN_PROGRESS na última leitura. Cleanup do perfil não pode receber PASS até a evidência do fixture real.
- M0012 segue IN_PROGRESS / NOT_READY_FOR_DONE.