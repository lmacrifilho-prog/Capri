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


## Snapshot operacional atual — M0012 (2026-12-24)

- PR #14: Draft, aberta, base mission/M0009-controlled-tool-execution; branch mission/M0012-external-browser-mcp.
- HEAD observado: 206a02d2c1c37c5758eca0a52cbc9ac826350b24. Commit funcional da política DNS/IP: 8dd9b8dc59809fa2522fb703260f858066613fba; correção Rustfmt: 6890b60aab9f7d9e144df391eb85b978a3f647d5; decisão de transporte: 206a02d2c1c37c5758eca0a52cbc9ac826350b24.
- Primeiro registry local MCP (Domain/Application/SQLite/Windows) continua validado pelo CI PR #1228 / run 51631009468, 2/2 SUCCESS.
- CI #1237 / run 51639227178 falhou somente no Rustfmt; formatação foi corrigida em 6890b60. CI #1240 / run 51639691545 foi cancelada quando o próximo commit documental entrou.
- CI PR #1241 / run 51640285937, HEAD 206a02d, foi enfileirada. O snapshot documental seguinte também deverá receber CI própria após atualização dos handoffs.
- Política DNS/IP em McpServerEndpoint::validate_resolved_addresses existe, mas ainda não está conectada a socket/conector; não afirmar mitigação SSRF/DNS rebinding ponta a ponta.
- Decisão registrada em 07_STATE/EVIDENCE/M0012/STREAMABLE-HTTP-TRANSPORT-DESIGN-2026-12-24.md: RMCP 3.17.0, feature set restrito, Streamable HTTP, reqwest customizado, DNS pinning, redirects/proxy desativados, limites/timeouts e sem OAuth/STDIO no primeiro slice.
- Nenhuma dependência RMCP/reqwest adicionada; Cargo.lock inalterado. Runtime Tokio ainda depende de protótipo/testes de ciclo de vida no desktop.
- M0012: 0/7 AC PASS; 7/7 NOT_VERIFIED. B-008 GATED. Nenhum servidor/credencial/perfil browser conectado. main permanece 4940282a88f95b113654cf379df26d96cdd484f2.

---
# Estado persistente do projeto Capri
\n## Snapshot vigente — M0012 primeiro slice validado (2026-12-24)

- Repositório `lmacrifilho-prog/Capri`; branch ativa `mission/M0012-external-browser-mcp`; HEAD `5277ef69fd32baa4185a94e1cd94e35c0c317a58`.
- M0011 DONE, 7/7 AC PASS; PR #13 integrada em M0009 pelo commit `5284c50a5e525fe2db7d963769384f17390ed964`.
- M0012 IN_PROGRESS. Registry local MCP implementado em Domain/Application/SQLite/Windows; estado inicial Disabled; sem conexão ou ativação.
- CI PR #1228 / run `51631009468` 2/2 SUCCESS no HEAD atual; logs e artefato #17787645354 inspecionados. Relatório em `07_STATE/EVIDENCE/M0012/CI-RUN-51631009468-2026-12-24.md`.
- **0/7 critérios M0012 PASS; 7 NOT_VERIFIED.** O teste de CI valida apenas o primeiro slice e regressões gerais. Transporte, auth, catálogo remoto, browser isolado e controles contra prompt injection permanecem não implementados.
- PR #14 Draft e aberta, base M0009; `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`.

---


**Atualizado:** 2026-12-24 (America/Sao_Paulo)  
**Repositório:** https://github.com/lmacrifilho-prog/Capri  
**Main:** `4940282a88f95b113654cf379df26d96cdd484f2` (inalterada). **Branch ativa:** `mission/M0012-external-browser-mcp`.  
**Branch M0008:** `mission/M0008-conversation-context-history`; commit funcional validado `7a8ea66f0666d5a64cf4e0cc8857776fd4d146d0`.  
**PR #7:** Draft e aberta, não mesclada.  
**Working tree local:** `NOT_VERIFIED`.

## Estado das missões

- M0003: DONE.
- M0004: DONE.
- M0005: DONE, 6/6 PASS.
- M0006: DONE, 6/6 PASS.
- M0007: DONE, 6/6 PASS; PR #6 integrada.
- **M0008: DONE na branch, 7/7 AC PASS; CI #50397034238 2/2 SUCCESS.**
- **M0009: DONE na branch**, 7/7 AC PASS; CI #567 2/2 SUCCESS no commit de código `3fb53d902140a59190c96f5c94623e25872fff2a`.

## Fechamento de M0008

- AC-01..07 PASS. Fichas individuais em `07_STATE/EVIDENCE/M0008/`.
- CI #50397034238: https://github.com/lmacrifilho-prog/Capri/actions/runs/50397034238.
- Windows x64 job `155489637026`: 150 testes do workspace, smoke real Ollama (1 pass), fmt, Clippy e release build.
- Windows 11 GUI job `155489637597`: suíte do workspace, build, smoke de janela/resize/focus e captura.
- Artefato GUI: https://github.com/lmacrifilho-prog/Capri/actions/runs/50397034238/artifacts/17272580938.
- DEC-017 resolveu B-002; DEC-018 resolveu B-007.
- Renomeação em `FEATURE-M0008-CONVERSATION-RENAME.md`.
- R2/R3/R4 mitigados com resíduos descritos em `RISK-M0008-R2-R3-R4.md`: usuário não teve sua própria instalação Ollama verificada; orçamento não é tokenizer exato; teste GPUI não é UAT físico com perfil pessoal.
- R5 mitigado com limitações; R6 aceito com risco residual.
- `main` continua em `4940282a88f95b113654cf379df26d96cdd484f2`; PR #7 requer revisão e aprovação humana específica antes de merge.


## Abertura da M0009 — 2026-12-22

- Branch: `mission/M0009-controlled-tool-execution`.
- Base: `33010bb3da264a47e8fe7f4fe561cd3f95c86992`; CI #50460977467 com 2/2 jobs SUCCESS.
- Dependências M0003/M0008 verificadas por evidência. M0008: 7/7 AC PASS.
- PR #7 permanece Draft e sem merge; `main` permanece inalterada. Working tree local continua `NOT_VERIFIED`.
- Inspeção de arquitetura: modular monolith de quatro crates. Criado `capri_domain::tools` com ToolId, ToolVersion, ToolRisk, ToolPermission, ToolOrigin, ToolValue, ToolSchema e ToolManifest; testes adicionados. Runtime de execução ainda ausente.
- CI #51138211275 falhou em `cargo fmt --check` no commit `8936ab9976008bd66026f6604b1b9b990d948d0c`; correções adicionais aplicadas no commit `2933cfb0a42bd33ebba21e72572d78d9c3a8107d`, após a CI #51138458205 ainda apontar diferenças de Rustfmt no commit `2ede38b...`. CI do HEAD atual ainda não observada; Clippy, testes e build não foram alcançados. AC-M0009-01..07: `NOT_VERIFIED`.

## M0009 — estado atualizado em 2026-12-22

- Estado: IN_PROGRESS. Implementação do pipeline presente na branch mission/M0009-controlled-tool-execution.
- Último commit de código: 618f277dc733672e04b84eea8ec855709c0bc732. Commits seguintes adicionam evidências/documentação, sem alterar código.
- HEAD documental ao iniciar esta atualização: 8c04517d7c7d9daf86cf51183b67515ce453a724.
- PR #8: Draft, aberta, head branch M0009, base mission/M0008-conversation-context-history. PR #7 segue Draft. Nenhuma mesclada.
- Main permanece 4940282a88f95b113654cf379df26d96cdd484f2.
- Entrega: contratos Domain; registry/policy/approval ledger/dispatcher em Application; executor text-metrics; audit SQLite; persistência em diretório protegido; dispatcher e audit sink ligados no bootstrap Windows.
- A política no bootstrap permanece vazia. Nenhum grant implícito existe; ferramenta de demonstração não fica habilitada por padrão.
- ToolApprovalPort e testes de aprovação/negação existem. Modal/broker GPUI não está conectado; manter tools sensíveis bloqueadas até existir broker visual e grants explícitos.
- Sete fichas de AC criadas em 07_STATE/EVIDENCE/M0009/; todas NOT_VERIFIED.
- CI #558/#559/#562 identificaram erros de Rustfmt corrigidos até 618f277. CI #564 (run ID 51147020392) última consulta IN_PROGRESS, sem artefato GUI.
- ACs: 0/7 PASS, 0 FAIL, 7 NOT_VERIFIED. Não declarar CI verde enquanto os dois jobs e inspeção da captura não terminarem.
- Working tree local do usuário: NOT_VERIFIED.


## M0009 — encerramento em 2026-12-22

- Estado: **DONE**, 7/7 AC PASS, na branch `mission/M0009-controlled-tool-execution`.
- Commit de código validado: `3fb53d902140a59190c96f5c94623e25872fff2a`; commits seguintes são documentação/evidência.
- CI #567: https://github.com/lmacrifilho-prog/Capri/actions/runs/51148576612 — Windows x64 e Windows 11 Enterprise GUI, 2/2 SUCCESS.
- Os cinco crates reportaram 180 testes aprovados por job, zero falhas. Rustfmt, Clippy, build release, smoke real Ollama e GUI smoke passaram.
- Captura GUI (artefato #17586491309) inspecionada; janela, Provedores, foco, seleção, resize e encerramento limpo verificados. O runner negou foreground activation e o script usou PrintWindow no HWND validado.
- Evidências: `07_STATE/EVIDENCE/M0009/AC-M0009-01.md` a `AC-M0009-07.md`, todas PASS; relatório de CI em `CI-RUN-51148576612-2026-12-22.md`.
- Limitação/gate: broker/modal GPUI não conectado. Bootstrap não concede grants, e tools sensíveis ficam desabilitadas. B-008/M0009-R6 deve ser resolvido antes da primeira tool Sensitive/Destructive.
- PR #8 Draft sobre M0008; PR #7 Draft. Nenhuma mesclada. Main permanece `4940282a88f95b113654cf379df26d96cdd484f2`.
- Working tree local do usuário: `NOT_VERIFIED`.


## M0010 — validação e promoção dos critérios (2026-12-22)

- **Estado: IN_REVIEW — 7/7 AC PASS.** Código validado no commit `9a3ed2e887d7736fc2c02f2b6a84f04a54db1fd7`; documentação/evidências sincronizadas no commit `f1f2f0843cb3ee3067847a03bec98607928e00b8`.
- Branch: `mission/M0010-skill-system`. PR #9 segue Draft e não mesclada; main permanece `4940282a88f95b113654cf379df26d96cdd484f2`.
- CI PR #629: https://github.com/lmacrifilho-prog/Capri/actions/runs/51219487550 — 2/2 SUCCESS. Windows x64 job `158205696543` e Windows 11 Enterprise GUI job `158205696291` SUCCESS. Push CI #628 também SUCCESS.
- Rustfmt, Clippy (`-D warnings`), testes do workspace, build release e smoke de janela nativa passaram. Grupos de testes do log x64: Application 75; desktop/GPUI 27; binário desktop 2; Domain 30; Infrastructure 59; smoke de toolchain 1.
- Windows 11: build release, janela nativa, captura, resize/DPI, foco/seleção via Tab/Enter e encerramento limpo. Foreground activation não foi concedida; captura por PrintWindow no HWND verificado.
- Artefato GUI #17616425367: https://github.com/lmacrifilho-prog/Capri/actions/runs/51219487550/artifacts/17616425367 — 7 arquivos; digest SHA-256 `2010d239ecf3ff570ec6bdeed31764512bbcd12c9b118910dccd98f3d653df56`. Captura principal inspecionada: shell renderizado e Skills/M0010 na navegação. Não há screenshot dedicada da tela de revisão.
- AC-M0010-01..07: **todas PASS**, fichas em `07_STATE/EVIDENCE/M0010/`; relatório `CI-RUN-51219487550-2026-12-22.md`.
- AC-03: revisão GPUI expõe capability, versão, risco, permissões e botões Aprovar/Negar; teste de aprovação única passou. O teste injeta o estado de revisão e não simula clique ponta a ponta; o artifact GUI não captura essa tela.
- Limitações: catálogo em memória e file picker ausente (B-009); dependências precisam estar previamente ativas; cancelamento de executor é cooperativo. B-008 permanece GATED para ferramentas Sensitive/Destructive. Nenhum grant foi concedido.
- **M0010 permanece IN_REVIEW**, não DONE. B-009 (SQLite + seletor GPUI) e testes de clique Aprovar/Negar foram implementados na branch; CI #693/#694 no HEAD `2f88a305` está revalidando. Captura gráfica dedicada da tela de revisão ainda pendente. Não iniciar M0011.


## M0010 — snapshot operacional atualizado (2026-12-23)

- Branch de código: `mission/M0010-skill-system`; último commit de código: `0f7c13755f585d65dd13f91e227ecf9104c88d38`. Commits posteriores nesta sequência atualizam apenas evidências Markdown.
- PR #9 está aberta, Draft e não mesclada. Main não foi alterada.
- A baseline #629/#639 tem 7/7 AC PASS; a implementação posterior acrescentou persistência SQLite, seleção/importação por pasta e testes de cliques GPUI em Aprovar/Negar. A suite ampliada está em revalidação.
- CI #705 (#51326317262) parou em Rustfmt no teste end-to-end. Commit `0f7c137` corrige o formato; [CI #706](https://github.com/lmacrifilho-prog/Capri/actions/runs/51326520922) é a validação completa atual.
- B-009 está implementado na branch, mas não é promovido a RESOLVED/PASS até CI #706 2/2 SUCCESS e revisão do artefato Windows 11.
- Não há screenshot dedicada da tela de revisão; há árvore de acessibilidade e cliques GPUI testados. Avaliar R2 com base no resultado #706 e no DoD, sem inventar captura.
- B-008 continua GATED. M0010 permanece IN_REVIEW; não iniciar M0011 nem mesclar PR #9 sem autorização específica.


## M0010 — estado após gates de código e B-009 (2026-12-23)

- Branch mission/M0010-skill-system; HEAD validado a5834c30969dc92d55d10949e9854709ad514086. Main 4940282a88f95b113654cf379df26d96cdd484f2 inalterada.
- PR #9 Draft, aberta e sem merge. CI push #712 Windows x64 SUCCESS; CI PR #713 Windows x64 + Windows 11 GUI 2/2 SUCCESS no mesmo HEAD.
- Testes: Application 78; Desktop/GPUI 28; startup 2; Domain 30; Infrastructure 64; integração skill_catalog_import 1. Rustfmt, Clippy, Release build, smoke real Ollama e lifecycle Windows passaram.
- B-009 RESOLVED/PASS: diretório real → filesystem reader → Domain/Application → SQLite → reopen → ImportedInactive; ativação sem consentimento negada e executor permanece 0.
- PR #10 / CI #716: 2/2 SUCCESS nos dois runners, com asserção geométrica para clique Negar. PR permanece Draft sem merge.
- PR #12: artefato #17661303594 mostra a fixture inativa e permissões, mas painel de revisão e botões Aprovar/Negar estão cortados. Gate visual não passou; correção solicitada.
- AC-03 comportamental PASS; R2/captura visual suplementar permanece IN_REVIEW. B-008 GATED; cancelamento cooperativo.
- PR #10/#12 Draft, PR #11 fechada como duplicata. Não iniciar M0011.


## M0010 — resultado inicial da PR #12 (2026-12-23)

- PR #12 / CI #722 terminou 2/2 SUCCESS no HEAD 02ae8d3; push #721 também terminou SUCCESS.
- Artefato #17661303594 inspecionado: captura Skills mostra a fixture inativa, capability, risco e permissão, mas o painel de revisão e os botões Aprovar/Negar estão fora da área capturada. Gate visual reprovado nesta tentativa.
- Solicitação de correção registrada na PR #12; M0010-R2 continua IN_REVIEW. B-009 permanece RESOLVED/PASS. M0010 não está DONE.
## M0010 — gate visual da revisão concluído (2026-12-23)

- PR #12 HEAD `cb7ef1735f07674adc99c7ede5d036feb6f71a2f`; [CI #730](https://github.com/lmacrifilho-prog/Capri/actions/runs/51403566030) terminou **2/2 SUCCESS**, Windows x64 + Windows 11 Enterprise GUI.
- Artefato [#17692207633](https://github.com/lmacrifilho-prog/Capri/actions/runs/51403566030/artifacts/17692207633) inspecionado: captura Skills 1044×788 mostra integralmente o painel de revisão, metadados e botões Aprovar ativação/Negar.
- M0010-R2: **MITIGATED — VISUAL GATE PASS**. Evidência em `07_STATE/EVIDENCE/M0010/CI-RUN-51403566030-2026-12-23.md`.
- Fixture manteve `ImportedInactive`; nenhum clique de decisão, grant ou execução ocorreu. B-008 permanece GATED.
- M0010 permanece IN_REVIEW até DoD final; PR #9 e #12 Draft, sem merge. M0011 não iniciada.


## M0010 — revisão final do DoD (2026-12-23)

- Branch `mission/M0010-skill-system`; HEAD documentado após avaliação: `6ff0b48bfb86db26b8ea20b659375638e2bcea2c`; commit integrado de código/captura/viewport: `d35764db7df9d098eccaf7d7222caaf89e03b39f`.
- PR #9 aberta/Draft/sem merge. PR #10/#12 seguem Draft; alterações auxiliares integradas na branch M0010.
- Gate visual M0010-R2 PASS em CI #730 2/2, artefato #17692207633 inspecionado. B-009 PASS pela CI #713 2/2 e teste integrado no HEAD a5834c3.
- CI #733 foi push-only e não executa job Win11; CI PR 2/2 no HEAD integrado ainda necessária.
- DoD não satisfeito: M0010-R7 TOCTOU no leitor de diretórios permanece OPEN; B-010 criado para mitigação/testes.
- GitHub API observada retornou repositório público (`private=false`/`visibility=public`), divergindo de DEC-004. R-011/B-011 aguardam confirmação humana; não alterei visibilidade.
- B-008 permanece GATED; nenhum grant Sensitive/Destructive. Main inalterada; working tree local NOT_VERIFIED; M0011 não iniciada.


## M0010 — snapshot final dos gates técnicos (2026-12-23)

- CI PR #760 / run 51419749656 concluiu **2/2 SUCCESS** no HEAD documental 56d8fdd7fc9b42dcb5f43c2ce4435a5f805d7972, incluindo o código de hardening e133c7b.
- Windows x64 e Windows 11 passaram Rustfmt, Clippy -D warnings, testes workspace --all-targets --locked e Release build --locked.
- Suites em cada target: Application 78, Desktop/GPUI 28, Startup 2, Domain 30, Infrastructure 67, skill_catalog_import 1.
- AC-M0010-01..07 revalidados PASS. B-009 PASS; B-010/M0010-R7 PASS (handle-relative/no-follow/validação do handle/limite de enumeração); M0010-R2 PASS com inspeção da captura #17701510294.
- Captura Skills 1044×788, SHA-256 e50c307b91e325ccffa5afa466c4731060accef280d1464fa8e41ff9c43a6418. Fixture ImportedInactive, sem grants ou execução.
- Evidência detalhada: 07_STATE/EVIDENCE/M0010/CI-RUN-51419749656-2026-12-23.md.
- B-011: usuário autorizou tornar o repo privado segundo DEC-004. API ainda retorna public; conexão GitHub não expõe mutation de visibilidade. Estado AUTHORIZED — ACTION PENDING, não concluir antes de verificar private=true.
- PR #9 segue aberta/Draft/sem merge; revisão formal pendente. Main 4940282a88f95b113654cf379df26d96cdd484f2 inalterada; B-008 GATED; M0011 não iniciada. cargo audit/SBOM não executados.
- M0010: gates técnicos PASS; status global IN_REVIEW até privacidade aplicada/verificada e review formal do PR.


## M0010 — atualização vigente em 2026-12-23 (DEC-019 / B-012)

- Branch `mission/M0010-skill-system`; HEAD de código atual: `62c20d0aa83f6b32156d4897d43e9cbbd766f29e` (verificar ref antes de qualquer nova escrita, pois há agentes paralelos).
- DEC-019 aprovada: Capri pode permanecer público; supersede somente a cláusula de visibilidade privada da DEC-004. B-011 `N/A_APPROVED`; R-011 `CLOSED`. Não mudar visibilidade.
- AC-M0010-01..07 PASS; CI PR #760 2/2 SUCCESS. B-009 PASS; B-010/M0010-R7 PASS; visual gate M0010-R2 PASS.
- B-012/M0010-R8: correção no commit `62c20d0` para incompatibilidade Domain (SkillId até 96) × SQLite (64). Migração v2 mantém migração v1 e seus registros, amplia limite para 96 e testa migração legado + ID máximo.
- CI PR #51425758599 e push #51425747105 no commit 62c20d: pendentes no momento deste registro. B-012 não é PASS até 2/2 SUCCESS.
- PR #9: aberta, Draft, não mesclada. Revisões e comentários formais inexistentes na última consulta. Nenhuma revisão de aprovação foi criada pela própria sessão. Revisão formal independente ainda pendente.
- B-008 continua GATED; nenhum grant Sensitive/Destructive. `cargo audit` e SBOM continuam atribuídos a M0017 e não foram executados aqui.
- Main `4940282a88f95b113654cf379df26d96cdd484f2` permanece inalterada. Não mesclar nem iniciar M0011 neste estágio.


## M0010 — validação B-012 concluída (2026-12-23)

- HEAD validado: `8ff51caf297c1dd12580e220d85225abfbebd47d`; branch `mission/M0010-skill-system`.
- CI PR #51429298118 **2/2 SUCCESS** e push #51429280224 SUCCESS. Windows x64 e Windows 11 passaram Rustfmt, Clippy `-D warnings`, workspace tests e Release build.
- Suítes por target: Application 78, Desktop/GPUI 28, Startup 2, Domain 30, Infrastructure 71, skill_catalog_import 1 — sem falhas.
- B-012/M0010-R8 RESOLVED/PASS: migrações V1/V2 preservadas, V3 amplia `files_json` para 1 MiB, checksums runtime e quatro regressões passam.
- Artefato Windows 11 #17704905129 baixado e inspecionado. PNG 1044×788, DPI 96, SHA-256 `e50c307b91e325ccffa5afa466c4731060accef280d1464fa8e41ff9c43a6418`; painel e botões completos. Fixture sem ativação.
- AC-M0010-01..07, B-009, B-010 e M0010-R2 PASS; B-011 N/A_APPROVED pela DEC-019.
- PR #9 segue Draft/aberta/sem merge, sem review formal independente; main `4940282a88f95b113654cf379df26d96cdd484f2` intacta.
- M0010 permanece **IN_REVIEW** apenas para decisão/revisão formal da PR #9. B-008 continua GATED; M0011 não iniciada. `cargo audit`/SBOM seguem no gate M0017.

## Estado vigente — M0010 encerrada e M0011 iniciada (2026-12-23)

- M0010: **DONE, 100%, 7/7 AC PASS**. PR #9 merged na branch M0009 em 2026-12-23; merge commit `d8e39f2d8d917e51c3e9d94e2aceb7a38fa22c43`. CI final do HEAD documental #51433059000 2/2 SUCCESS. `main` permanece inalterada.
- M0011: **IN_PROGRESS**. Branch `mission/M0011-agent-orchestration`, PR #13 Draft, base `mission/M0009-controlled-tool-execution`. A branch foi originada do HEAD M0010 `4e5e5cf8bb3a5f7f126f15fef89b23872d177870`, que integra como segundo parent do merge de M0010 no ramo M0009.
- Implementação inicial: `capri-domain::tasks` com TaskId/TaskDefinition/TaskGraph, DAG/topological sort, validation, budgets, state machine, resume decisions; `capri-application::agent_orchestration` com DelegationScope, TaskCancellation, TaskScheduler, checkpoint snapshot e TaskCheckpointStore port.
- CI inicial #51442832476 falhou somente em Rustfmt; correções formatadas foram aplicadas. Novas execuções push/PR foram disparadas; o resultado do HEAD atual ainda precisa ser verificado.
- M0011 ACs: 0/7 PASS; 7 NOT_VERIFIED. AC-01/02/03/04/05/07 possuem testes iniciais no código, pendentes de CI. AC-06 ainda não possui adapter SQLite durável; somente contrato/snapshot.
- Pendências: integrar tool gateway delegado ao ToolDispatcher/Policy Engine; persistir checkpoints em SQLite com sequência atômica; completar recuperação/replay seguro e logs/progresso observáveis; validar budgets e cancelamento em testes; produzir fichas/evidências por AC.
- Segurança: B-008 continua GATED; nenhum grant Sensitive/Destructive; nenhuma tool sensível habilitada. Nenhum prompt, output ou segredo é persistido nos checkpoints desenhados.
- PR #8 (M0009) segue Draft e não mesclada; PR #7 (M0008) segue Draft. A integração M0010 é na branch M0009, não em main.
- Working tree local: NOT_VERIFIED; alterações foram feitas remotamente por commits GitHub na branch M0011.

## Atualização M0011 — incremento SQLite/gateway (2026-12-23)

- HEAD de trabalho antes desta atualização documental: `7377af2f56f599ee80c6152c0eca2a0777027adb`; branch `mission/M0011-agent-orchestration`; PR #13 Draft.
- `SqliteTaskCheckpointStore` implementado e exportado no crate Infrastructure; migração V1 com checksum, gravação `BEGIN IMMEDIATE`, sequence monotônica e `load_latest` validado em testes in-memory e arquivo reaberto.
- `DispatcherBackedAgentToolGateway` implementado na Application; valida subset de permissions e encaminha via ToolDispatcher. Cancelamento compartilhado chega ao dispatcher/executor.
- `TaskScheduler::checkpoint` agora exige efeito/retry safety explícitos por tarefa; metadados ausentes falham fechados. `TaskCheckpoint` limita 128 snapshots e tentativas conforme hard cap.
- Run PR #51443992591 no HEAD `7377af2f56f599ee80c6152c0eca2a0777027adb` estava em execução (Windows x64 e Windows 11 GUI) na última consulta. Falhas anteriores de CI foram apenas Rustfmt em HEADs intermediários, corrigidas; nenhuma CI 2/2 SUCCESS do HEAD validado foi registrada ainda.
- AC-M0011-01..07 permanecem 7 NOT_VERIFIED. AC-06 ainda requer audit trail temporal de estados/correlation IDs para reconstrução; UI de progresso real ainda pendente.

## M0011 — atualização completa de Domain/Application/Infrastructure (2026-12-23)

- Branch ativa: `mission/M0011-agent-orchestration`; PR #13 Draft; base M0009 em `d8e39f2d8d917e51c3e9d94e2aceb7a38fa22c43`.
- Domain: grafo DAG, validação de ciclos/referências, hierarquia de delegação, permissions subset, hard budgets, state machine e regras de resume.
- Application: TaskScheduler, cancelamento hierárquico, deadline, partial outcome, approval lifecycle explícito, OrchestrationSession, TaskAuditSink, diário temporal sanitizado e DispatcherBackedAgentToolGateway com enforcement via ToolDispatcher.
- Infrastructure: SQLite checkpoint store e SQLite append-only task audit sink; ambos com migration checksum e transações; audit append e checkpoint save exatos são idempotentes após commit ambíguo.
- OrchestrationSession persiste evento inicial, flush de `Running` antes de entregar token ao worker e checkpoint após persistência dos eventos. Teste end-to-end confirma reopen de ambos os adapters no mesmo arquivo SQLite.
- Evidence docs: `07_STATE/EVIDENCE/M0011/AC-M0011-01.md` até `AC-M0011-07.md`; todos permanecem NOT_VERIFIED.
- CI push #51445193952 falhou exclusivamente em Rustfmt no HEAD `e2ecdf047c265d18d97deda73eae4d250646f04d`. Os diffs foram corrigidos em commits posteriores. PR CI #51445473294 foi disparada para HEAD `24aefe3437016d62fa49d0b12c142277f0b43a9e`; resultado ainda pendente na última consulta.
- 7 ACs: **0 PASS, 7 NOT_VERIFIED**. Sem promoção até Windows x64 + Windows 11 2/2 SUCCESS, inspeção de logs/artefatos e revisão de gaps.
- Gaps conhecidos: restore/resume completo do scheduler após restart; UI de progresso; conexão do broker de aprovação humana; ligação a executor de agente real. Nenhum grant Sensitive/Destructive; B-008 GATED.
- Main `4940282a88f95b113654cf379df26d96cdd484f2` permanece inalterada. Working tree local não observada; alterações realizadas remotamente na branch de missão.
## M0011 — recuperação, fingerprints e validação pendente (2026-12-23)

- Restore após reinício implementado em `TaskScheduler::restore` e `OrchestrationSession::restore`, reconciliando checkpoint + audit tail.
- Checkpoint vincula run ID, sequência, high-water mark do audit, timestamp original, tokens acumulados, snapshots e fingerprints SHA-256 do grafo e do budget.
- Restore valida identidade da execução, IDs do grafo, fingerprint do grafo, fingerprint do budget, sequência contínua, transições, tentativas e consumo de tokens. Qualquer divergência invalida a recuperação.
- Tarefas que estavam Running/Cancelling e têm side effect incerto são `OutcomeUnknown`; retry exige `confirm_outcome_unknown_retry`. `Completed` é restaurado como Succeeded; `NotStarted` pode voltar à fila; `WaitingApproval` requer decisão humana renovada.
- Sem checkpoint, o restore exige journal completo com inicialização explícita de todas as tarefas e preserva o timestamp original para o deadline.
- Ciclos de dependência que exigiriam um descendente antes do pai (`ParentDependencyCycle`) são rejeitados para evitar deadlock do scheduler.
- Testes adicionais: restore de side effects, audit tail, graph drift, budget expansion, inicialização incompleta, approval pendente e fluxo SQLite com múltiplas reaberturas.
- Estado de aceitação: AC-M0011-01..07 continuam `NOT_VERIFIED` até CI 2/2 no HEAD final e inspeção dos resultados. Não declarar PASS por código ou testes escritos.
- Gaps restantes: interface GPUI de progresso ainda não recebe uma sessão/runtime de agente; broker visual de aprovação humana ainda não conectado; executor/runtime real de agente ainda não ligado. B-008 permanece GATED.
- A branch M0011 e PR #13 continuam em Draft, base M0009. `main` permanece inalterada.
## M0011 — preparação de encerramento (2026-12-24)

- Estado: IN_PROGRESS; PR #13 Draft e aberta; branch mission/M0011-agent-orchestration. No início desta atualização, o HEAD documental era 8326a863feda74aee0fceb4e1f64a05d8dc68acb; o último commit com alterações de código/testes é 05d0e4e361c8d114dac5e97314ce35983a8116e9 e o snapshot de evidência AC-07 subsequente é 0d66e80f8bf32bb897d56388899c678572e6b778.
- Implementação integrada: task graph/budgets, scheduler e delegação restrita; gateway exclusivamente via ToolDispatcher; cancelamento cooperativo e resultados parciais; audit trail e checkpoints SQLite; restore por journal + checkpoint e fingerprints; registro persistente de definição da execução; retomada explícita após restart.
- Ações humanas recuperadas: aprovar e negar cada tarefa WaitingApproval individualmente, com eventos auditados, sem iniciar worker ou habilitar permissões; retomar execução é ação separada. OutcomeUnknown mantém confirmação específica de retry.
- Correção de CI aplicada: removido Role::Alert de gpui::Div, API não suportada pela versão pinada. Teste novo cobre negação individual após restart. AC-M0011-07 continua NOT_VERIFIED até validação.
- CI PR #1166 / run 51583259371 foi disparada no commit de código/evidência 0d66e80; resultado e artefatos precisam ser consultados antes de promover qualquer AC. O run anterior #1155 falhou na compilação por Role::Alert; a correção está no commit posterior.
- Estado dos critérios: AC-M0011-01..07 = 0/7 PASS, 7/7 NOT_VERIFIED. Próximos gates: confirmar Windows x64 e Windows 11 2/2; inspecionar captura GUI; revisar logs, migrations/checksums e cobertura de cada AC; registrar riscos residuais.
- Riscos: R1/R2 mitigados em código por audit-tail replay e restore fail-closed, validação pendente; R3 possui broker UI do ToolDispatcher e ações individuais de aprovação/negação pós-restart; R4 cancelamento continua cooperativo e aceito com risco residual; R6 minimização de dados aceita. B-008 permanece GATED.
- Governança: main 4940282a88f95b113654cf379df26d96cdd484f2 inalterada. Não fechar missão como DONE, não converter PR para Ready e não mesclar até todos os gates e autorização humana.

## M0011 — validação final técnica (2026-12-24)

- CI PR #1188 / run 51588540255 terminou **2/2 SUCCESS** no código `d0f22708136a5f56b064daf10dc39b239a065374`: Windows x64 MSVC e Windows 11 Enterprise em host ARM64 com target x64; Rust/Cargo 1.100.1.
- Rustfmt, Clippy `-D warnings`, testes workspace e Release build passaram nos dois jobs. Suítes por target: Application 117, Desktop/GPUI 29, Startup 2, Domain 41, Infrastructure 90 e `skill_catalog_import` 1 — **280/280 testes**; smoke de toolchain 1/1. No job x64, integração Ollama real 1/1.
- Artifact Windows 11: 17768923162; ZIP SHA-256 `cddfb2c0bbf4679ca0790c9dd45371a925e82e39f1fb030930c7bc6ef5f267da`. Captura Agents 1044×788, DPI 96, PNG SHA-256 `c8272af7858c02881bb38e43e7c672db0cde20179377a7ce2ab6d66b049693e8`; foreground activation não foi concedida, então o HWND verificado foi capturado via PrintWindow.
- Inspeção visual confirmou WaitingApproval recuperado, Aprovar/Negar individuais e Retomar separadamente visíveis. Nenhum botão foi ativado.
- **AC-M0011-01..07: 7/7 PASS.** Evidência detalhada em `07_STATE/EVIDENCE/M0011/CI-RUN-51588540255-2026-12-24.md`.
- Limitações: runner executa tarefas prontas sequencialmente por opção conservadora; cancelamento é cooperativo; audit e checkpoint são stores SQLite separados, com replay idempotente e restore fail-closed.
- B-008 continua GATED; nenhum grant Sensitive/Destructive. PR #13 continua Draft e aberta; main permanece `4940282a88f95b113654cf379df26d96cdd484f2`. M0011 permanece `IN_REVIEW` até revisão formal/decisão de merge; nada foi mesclado.

## M0011 — validação atualizada após CI #1203 (2026-12-24)

- Estado: **IN_REVIEW — 7/7 AC PASS**. PR #13 Draft, aberta e não mesclada; branch `mission/M0011-agent-orchestration`, base M0009.
- Código validado: `a50d44d01bf554cf2af881ad9f3beb3847e155c8`. CI [#1203 / run 51597484907](https://github.com/lmacrifilho-prog/Capri/actions/runs/51597484907) terminou **2/2 SUCCESS** em Windows x64 e Windows 11 Enterprise host ARM64 / target x64.
- Rustfmt, Clippy `-D warnings`, workspace tests e Release build locked passaram. Por target: Application 119/119; Desktop/GPUI 29/29; Startup 2/2; Domain 41/41; Infrastructure 90/90; skill_catalog_import 1/1 — **282/282**.
- Novos testes do runner: `runner_executes_independent_ready_tasks_concurrently_within_budget` e `runner_serializes_tasks_with_mutating_or_shared_resource_permissions`. Somente tarefas com escopos de leitura podem compartilhar lote; permissões mutáveis/rede/desktop são exclusivas. Transições, tokens, audit e checkpoints continuam serializados.
- Integração Ollama real no x64: Windows Ollama oficial, `qwen2.5:0.5b`, identidade verificada e streaming real `/api/chat` — 1/1 PASS.
- Artefato visual Windows 11: [17771744892](https://github.com/lmacrifilho-prog/Capri/actions/runs/51597484907/artifacts/17771744892); ZIP SHA-256 `6e7a910dba6b30f97a143cdb15947a7a91335615a9d7efd7f730c7820ee5cdab`. Captura Agents 1044×788 / DPI 96, PNG SHA-256 `c8272af7858c02881bb38e43e7c672db0cde20179377a7ce2ab6d66b049693e8`; inspeção confirmou Aprovar/Negar individuais e Retomar separado. Nenhum controle de decisão foi acionado.
- Evidência central: `07_STATE/EVIDENCE/M0011/CI-RUN-51597484907-2026-12-24.md`; AC-M0011-01..07 revalidados.
- Limitações: cancelamento cooperativo e stores SQLite separados permanecem riscos residuais, mitigados por journal-before-checkpoint, replay idempotente e restore fail-closed. B-008 permanece GATED.
- Governança: PR #13 continua Draft, sem merge. `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`. Revisão formal independente e decisão humana pendentes; M0012 não iniciada.


## M0011 — revalidação de hierarquia e deadline (2026-12-24)

- CI [PR #13 / run #1220 / ID 51604853499](https://github.com/lmacrifilho-prog/Capri/actions/runs/51604853499) terminou **2/2 SUCCESS** no código `5638c50e8d18983f0640762a092e268dd3ec243b`.
- Ambientes: Windows x64 MSVC e Windows 11 Enterprise host ARM64 / target x64; Rust/Cargo 1.100.1.
- Rustfmt, Clippy `-D warnings`, testes do workspace e build Release passaram nos dois jobs.
- Total por target: Application 123, Desktop/GPUI 29, Startup 2, Domain 41, Infrastructure 90 e skill_catalog_import 1 — **286/286**, zero falhas.
- Correções: scheduler mantém filha elegível depois do sucesso do pai; pai que falha bloqueia filhos. Watchdog do runner impõe deadline durante execução, sinaliza cancelamento, aguarda o worker cooperativo e reporta `RuntimeBudgetExceeded`.
- Quatro testes novos de hierarquia/runner/deadline passaram nos dois targets. Ollama real `qwen2.5:0.5b` e streaming `/api/chat` 1/1 PASS no x64.
- Windows 11: release build, smoke da janela e captura Agents Recovery concluídos. Artifact [17776398316](https://github.com/lmacrifilho-prog/Capri/actions/runs/51604853499/artifacts/17776398316), ZIP SHA-256 `89da7157ff9531f63eb11464eee442a68beb5d21139604772fa8106632950dac`; PNG Agents 1044×788 SHA-256 `c8272af7858c02881bb38e43e7c672db0cde20179377a7ce2ab6d66b049693e8`. Aprovar/Negar e Retomar aparecem separados; nenhum controle foi acionado.
- AC-M0011-01..07 permanecem **7/7 PASS**; AC-M0011-02 reancorado no run #1220. Limites residuais: cancelamento cooperativo e stores SQLite separados. B-008 GATED.
- Governança: M0011 **IN_REVIEW**, não DONE; PR #13 Draft, aberta e sem merge; main permanece `4940282a88f95b113654cf379df26d96cdd484f2`; revisão independente pendente; M0012 não iniciada.


## Snapshot operacional vigente — fechamento M0011 / início M0012 (2026-12-24)

- M0011: **DONE**, 7/7 AC PASS. PR #13 merged na branch `mission/M0009-controlled-tool-execution` em 2026-12-24; merge commit `5284c50a5e525fe2db7d963769384f17390ed964`.
- PR #13 review APPROVED por `macrifilho13-netizen`; CI #1221 / run 51618731401 = 2/2 SUCCESS.
- M0009 branch atual: `5284c50a5e525fe2db7d963769384f17390ed964`. `main`: `4940282a88f95b113654cf379df26d96cdd484f2`, inalterada.
- M0012 ativa: branch `mission/M0012-external-browser-mcp`, HEAD inicial `53aebd75955128d23d4e86b519e86f3e5c7f62fa`; PR #14 Draft e aberta, base M0009.
- M0012 baseline: FR-014 Must limitado; PD-M0002-05 permanece OPEN. Pesquisa inicial em `07_STATE/EVIDENCE/M0012/SCOPE-AND-THREAT-REVIEW-2026-12-24.md`; nenhum AC M0012 aprovado, nenhum servidor/credencial/integração ativado.
- Candidate SDK: official `rmcp` 3.17.0; features/transitive dependencies, OAuth/chrono and full security review remain pending. No dependency was added.
- B-008 remains GATED. No Sensitive/Destructive grant. No change to main.


## Snapshot M0012 — registry local implementado, CI pendente (2026-12-24)

- Missão ativa: M0012, branch `mission/M0012-external-browser-mcp`; PR #14 Draft, base M0009.
- Commit de código: `18129e2200aa6e86cc034cb3cdbda98cf15751dc`; Domain/Application/SQLite/Windows registry persistido somente como Disabled/Revoked.
- Sem SDK/dependências de rede; sem cliente HTTP, OAuth, credenciais, browser, descoberta remota ou UI; nenhum servidor conectado.
- Testes unitários foram adicionados, mas ainda não estão verificados.
- PR CI #1227 / run 51629636168: IN_PROGRESS (Windows x64 job 159585480226, Windows 11 ARM64/target x64 job 159585479634). Push #1226 / run 51629627444 IN_PROGRESS no job x64 159585450257; Windows 11 job skipped pelo evento push.
- 0/7 AC PASS; 7 NOT_VERIFIED. B-008 GATED. Main inalterada `4940282a88f95b113654cf379df26d96cdd484f2`.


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


## Reconciliação live M0012 — 2026-12-26 — CI #1668/#1670

- CI #1668 / run `51988850828` / PR #23: Windows x64 e Windows 11 ARM64 host/x64 target SUCCESS. No job GUI, passaram os testes do helper de cleanup para sharing/lock transitório e falha imediata por permissão. O job RustSec/SBOM falhou na auditoria; SBOMs foram geradas, validadas e enviadas.
- CI #1670 / run `51989459600` / PR #29: os dois jobs Windows SUCCESS; os logs confirmam execução dos testes da `browser_navigation_policy`, incluindo os vetores IPv6 adicionados. RustSec/SBOM continuou sendo o único job com failure.
- PR #26 recebeu HEAD `c6626b5d5a3589a2a49e63ee3f681e2ffdbc5bde`, com testes para diretório ausente idempotente e esgotamento das nove tentativas. Não existe run de CI associada ao SHA; cleanup físico do perfil em BrowserSession permanece NOT_VERIFIED. A CI #1650 é de HEAD anterior e registrou perfil retido com DACL restrita.
- R5 não está resolvido. RustSec ainda lista advisories sem versão corrigida para `paste` e `ttf-parser`; `pastey`/ `macro_paste` podem ser avaliados em branch experimental, enquanto `ttf-parser` requer migração do stack GPUI para `skrifa` ou upstream equivalente. Não aplicar override ou waiver sem teste e revisão.
- A política DNS/IP literal da PR #29 reduz classes de endereço de transição, mas não resolve nomes nem fixa os IPs efetivos no socket. DNS rebinding/TOCTOU, redirects adversariais, workers, crash recovery e matriz adicional permanecem gates.
- Nenhuma PR foi mesclada. PRs #23–#29 permanecem Draft/open; `main` inalterada em `4940282a88f95b113654cf379df26d96cdd484f2`. M0012 continua `IN_PROGRESS / NOT_READY_FOR_DONE`.

## Atualização de branch e CI #1673 — 2026-12-26

PR #26 foi sincronizada à base #23 com commit de dois pais `f1991bc666c3a7368ba93c13626ea7961b5cda7f`, mantendo o histórico da base e da implementação Browser. A verificação de compare agora mostra 17 commits à frente e zero atrás; GitHub informa `mergeable=true`. Após o runner detectar whitespace não formatado em #1671, foi aplicado rustfmt (`9f8459e94fa45f555020bca475be543b8880690b`) e a CI mais recente é #1673 / run `52025293874`, no HEAD `7beddce1045a92380130376fce5897b361d8ac50`. Os três jobs ainda estavam em execução no snapshot. #1671 e #1672 foram canceladas; não usar como evidência funcional. PR #26 segue Draft; nenhum merge.

A nova evidência Microsoft reforça que browser flags não são recomendadas em produção e `proxy-server` cobre somente HTTP/HTTPS; request deferral no WebResourceRequested permite explorar um broker gerenciado pelo host, mas precisa tratar headers tardios e não prova protocolos/canais externos por si só. Ver a revisão no documento `BROWSER-DNS-ENFORCEMENT-DESIGN-2026-12-26.md`. A PR #27 source-kind-aware permanece Draft separada.

## CI #1673 — atualização parcial — 2026-12-26 23:37 UTC

Run `52025293874` at HEAD #26 `7beddce1045a92380130376fce5897b361d8ac50`: supply-chain job concluded FAILURE solely at strict Cargo audit. Active Windows x64 production dependency-path inspection passed; four CycloneDX SBOMs validated and uploaded (468/58/59/153 components, artifact ID `17942556477`). RustSec reports only paste and ttf-parser advisories. Windows x64 and Windows 11 ARM64 GUI jobs remained in progress at last query. Do not promote profile cleanup or BrowserSession to PASS until logs and artifacts conclude.