## Snapshot operacional vigente — bloqueio UIA upstream / baseline recuperado (2027-01-01)

- Repositório oficial: `lmacrifilho-prog/Capri`; branch `mission/M0013-computer-use-read-only-independent-base`.
- Código restaurado ao snapshot funcional de CI #1963: `6475fe5021972446b05c72ed499b34151320e284`; HEAD anterior experimental `53696749f0df8795c10cbcc8a985156a74d6631c` foi retirado do estado funcional.
- CI #1976 / #1977 falharam no upstream `uiautomation 0.26.0`: E0432 por import `crate::inputs` sem feature `input`. Não habilitar input para resolver.
- Lockfile foi aceito e Cargo tree / arquitetura passaram; Clippy falhou compilando o wrapper upstream. Testes workspace/build/screenshot não foram executados nestas tentativas.
- Evidência: `07_STATE/EVIDENCE/M0013/UIA-UPSTREAM-COMPATIBILITY-BLOCKER-2027-01-01.md`; handoff `07_STATE/HANDOFFS/HANDOFF_M0013_UIA_BLOCKER_2027-01-01.md`.
- Adapter funcional restaurado: enumeração/revalidação HWND/PID/TID/process start em worker MTA; inspect/capture Unsupported. Sem UIA/WGC/OCR reais.
- M0013 segue `IN_PROGRESS`, 0/6 PASS, 6/6 NOT_VERIFIED. PR #37 Draft/open/unmerged. Main `4940282a88f95b113654cf379df26d96cdd484f2` inalterada.
- Não ativar `input` nem expor foco/ações/context menu. Próximo passo: validar outra fonte UIA ou wrapper privado/read-only; WGC separado.

---

## Snapshot operacional vigente — pós CI #1963 (2027-01-01, America/Sao_Paulo)

- Repositório: `lmacrifilho-prog/Capri`; branch ativa `mission/M0013-computer-use-read-only-independent-base`.
- Código validado: `7e34af00f2eb1a23b43ac8693b6d7c981d106ae6`; CI PR #37 / run `53212173715`: SUCCESS, 2/2 (Windows x64 e Windows 11 ARM64).
- Windows x64: 305 testes workspace / 0 falhas; Ollama real separado 1 passed / 91 filtered (`qwen2.5:0.5b`); Release build e lifecycle smoke passaram.
- Windows 11: fmt/clippy, 305 testes, Release build, GUI smoke e captura/upload passaram; artifact #18430589251, SHA-256 `3fefb8825a181ec3dbf75e6cc7caccbd1fd247260bf598e56c7977d3a5ccb1c9`.
- Evidência: `07_STATE/EVIDENCE/M0013/CI-RUN-1963-PR37-2027-01-01.md`; handoff `07_STATE/HANDOFFS/HANDOFF_M0013_CI1963_2027-01-01.md`.
- A CI valida o workspace e o Desktop, não o Computer Use read-only. O harness de GUI envia Tab/Enter/foco/resize e é separado do adapter OBSERVE.
- Adapter: enumeração/revalidação HWND/PID/TID/start time no worker MTA; inspeção/captura continuam `Unsupported`. Sem UIA/WGC/OCR real ou composition integration.
- M0013 permanece `IN_PROGRESS`, 0/6 PASS, 6/6 NOT_VERIFIED.
- PR #37 permanece Draft/open/unmerged. `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`.
- Próximo incremento: UIA read-only encapsulada no worker MTA, walk explícito e fail-closed; estudar WGC em incremento separado. Preservar Rust+GPUI, `forbid(unsafe_code)`, hard limits, Policy Engine, deny-by-default. Não adicionar ações mutáveis.

---

## Snapshot operacional vigente — M0013 / 2027-01-01 (America/Sao_Paulo)

- Repositório oficial: `lmacrifilho-prog/Capri`.
- Missão ativa: M0013 — Computer Use — inspeção somente leitura; `IN_PROGRESS`.
- Branch: `mission/M0013-computer-use-read-only-independent-base`; base `mission/M0009-controlled-tool-execution` (`5284c50a5e525fe2db7d963769384f17390ed964`).
- Código inspecionado: `088af664af0162c779b98f5b041696924f798e24`. Havia commits documentais de continuidade adicionais na branch; conferir HEAD remoto antes de nova escrita.
- `main`: `4940282a88f95b113654cf379df26d96cdd484f2`, inalterada.
- M0003/M0004/M0009: DONE por evidência; M0012 não é dependência de M0013.
- Implementação: contratos Domain/Application de leitura; limites, deadlines, cancelamento; zeroização de buffers capturados; adapter Windows MTA para enumeração e revalidação de HWND/PID/TID/start-time. Handles permanecem privados ao worker.
- Não implementado: UIA/árvore de acessibilidade, captura Windows Graphics Capture, OCR e integração completa à composition root GPUI. `inspect_window` e `capture_window` retornam `Unsupported`.
- Dependência `winsafe = "=0.0.29"` pinada no Windows; metadata upstream identifica MIT. Revisão: `07_STATE/EVIDENCE/M0013/WINDOWS-OBSERVER-ADAPTER-REVIEW-2027-01-01.md`.
- CI #1956 / run `53209345943` no código `088af...`: job Windows x64 em andamento na última consulta; Windows 11 GUI skipped no evento push. Nenhuma validação completa foi declarada.
- Critérios: 0/6 PASS; 6/6 NOT_VERIFIED. O status permanece IN_PROGRESS.
- Handoff: `07_STATE/HANDOFFS/HANDOFF_M0013_PROGRESS_2027-01-01.md`.
- Working tree local: NOT_VERIFIED (não acessível pela integração GitHub).
- Governança: M0012 DONE apenas para MCP por DEC-022; não reabrir. Browser permanece em M0017A/fail-closed. R5 e R2/R8 continuam em M0017, sem aceite. Não fazer merge, release ou alteração de main.
---
## Snapshot autoritativo — M0013 em execução / 2026-12-30 (America/Sao_Paulo)
- Repositório: `lmacrifilho-prog/Capri`.
- Branch ativa: `mission/M0013-computer-use-read-only-independent-base`; base `mission/M0009-controlled-tool-execution`, commit de base `5284c50a5e525fe2db7d963769384f17390ed964`.
- M0013: IN_PROGRESS; dependências M0003/M0004/M0009 DONE por evidência. Nenhuma dependência de M0012.
- M0012: DONE, 7/7 PASS exclusivamente FR-014-MCP; DEC-022/CR-0001 aprovada; não reabrir.
- FR-014-BROWSER: Must, M0017A BLOCKED/fail-closed. M0017A deve concluir antes de M0017.
- M0017 recebe R5 (licenças internas) e R2/R8 (residual do resolver DNS); transferência sem aceite/fechamento.
- PR #32 continua Draft/open/não mesclada; PR #34 é independente. `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`; não houve merge, release ou alteração de main.
- Working tree local: NOT_VERIFIED (operações feitas pela integração GitHub).

## Snapshot autoritativo — DEC-022 / 2026-12-30 (America/Sao_Paulo)

- Repositório: `lmacrifilho-prog/Capri`. Branch da decisão: `integration/M0012-browser-supply-chain`. PR #32 aberta/Draft, não mesclada. `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`.
- **M0012: DONE** exclusivamente para FR-014-MCP, 7/7 AC PASS. CR-0001/DEC-022 aprovada. A missão não será reaberta.
- **M0013: READY**; suas dependências M0003, M0004 e M0009 estão DONE e M0012 não integra sua DAG.
- **M0017A: BLOCKED**, nova missão de Browser isolado, seis ACs próprios e gate fail-closed. Recebe FR-014-BROWSER (Must).
- **M0017: BLOCKED**, depende de M0012 (MCP), M0014, M0015, M0016 e M0017A. Recebe auditoria final de R5 (licenças internas), R2/R8 (DNS nativo) e NFR-010.
- FR-014 continua Must e fica satisfeito apenas quando FR-014-MCP/M0012 e FR-014-BROWSER/M0017A estiverem PASS.
- R6/Browser transferido a M0017A; R5/licenças e R2/R8/DNS transferidos a M0017. Nenhum risco foi aceito/fechado por transferência.
- A pesquisa Dev 161 #52879891220 pode terminar como evidência histórica, mas não é gate de M0012 nem impede M0013. Não abrir nova rodada de pesquisa dentro de M0012.
- Nenhum merge, release, publicação ou alteração de `main` foi autorizado pela DEC-022.

**Nota histórica:** snapshots anteriores preservados abaixo refletem o estado anterior à aprovação da CR-0001 e não substituem este registro autoritativo.

---
## Snapshot operacional — M0012 — 2026-12-31 (BRT), zbus corrigido e Browser Stable em teste

- Repositório oficial: `lmacrifilho-prog/Capri`. PR [#32](https://github.com/lmacrifilho-prog/Capri/pull/32) está aberta, Draft e não mesclada; branch `integration/M0012-browser-supply-chain`; HEAD da PR/código `40f2f04d7f76ec2473d2255af3e14bed7ef73257`. O blob de `Cargo.lock` é o validado `068c3f5d38cdfa1ea320cf9e70643ae2eb13d904`. Commit documental adicional do relatório: `6eaf151893f2411a9bcd5b28c4aa255e6f7027a3`. `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`.
- M0012 continua `IN_PROGRESS / NOT_READY_FOR_DONE`. Os 7/7 AC PASS são apenas do slice MCP. Browser FR-014/R6 continua Must e OPEN/BLOCKED. R5 segue OPEN pelas licenças dos quatro crates internos Capri; R2/R8 mantêm residual DNS.
- **Supply chain:** [CI #52869045330](https://github.com/lmacrifilho-prog/Capri/actions/runs/52869045330) terminou SUCCESS (3/3 jobs). RustSec audit passou com `zbus`/`zbus_macros` 6.11.1; quatro SBOMs CycloneDX 1.6 passaram; Windows x64 workspace, testes, release, smoke real Ollama, lifecycle de janela e compilação AVIF passaram. O commit-fonte `5c7334c` altera somente `Cargo.lock`; a cópia exata foi aplicada na PR em `40f2f04`. Evidência: `07_STATE/EVIDENCE/M0012/ZBUS-LOCKFILE-REMEDIATION-2026-12-31.md`.
- Nova CI da PR sobre o lockfile corrigido: [#52872680126](https://github.com/lmacrifilho-prog/Capri/actions/runs/52872680126) — Windows x64 e GUI estão em execução; RustSec/SBOM estava queued na última consulta. Feature graph [#52872680241](https://github.com/lmacrifilho-prog/Capri/actions/runs/52872680241) está em execução.
- **DNS:** Browser e MCP usam o singleton `shared_dns_resolution_gate()` com uma vaga por processo. O worker bloqueante retém o permit mesmo após timeout do waiter. Browser tem testes de vazio, deduplicação, limite de 32 e rejeição da 33ª. O feature graph já passou em execuções anteriores. Residual: `ToSocketAddrs`/resolver do SO não pode ser interrompido à força; worker preso retém o único slot; limite de 32 é aplicado após retorno do SO. Não marcar R2/R8 PASS.
- **Browser Canary:** [CI #52853293665](https://github.com/lmacrifilho-prog/Capri/actions/runs/52853293665) passou em Windows 11 ARM64 nativo com Preview 162, HTTPS via proxy, evento browser-process e os três FSA pickers em `AbortError`. Evidência experimental; não prova Evergreen/Stable.
- **Browser Stable:** [CI #52870849641](https://github.com/lmacrifilho-prog/Capri/actions/runs/52870849641) permanece em fmt/lint/test/build no runner Windows Server 2022 x64 com Evergreen Stable 159.0.4402.78. O próximo step é o probe legado `cancel=true`. O harness já foi inspecionado: Capri é o único configurador; a segunda sessão CDP é read-only; testa HTML `input[type=file]` e os três FSA pickers com gesture, evento próprio e `AbortError` + mensagem exata. Não há resultado funcional ainda.
- Chromium upstream distingue `cancel=true` renderer/legacy de `mode="cancel"` browser-process. Mesmo se Stable cancelar os pickers por caminho legado, isso não prova o requisito browser-process atual nem autoriza mudar o gate sem revisão de arquitetura/aceite.
- CR-0001 continua DRAFT/AWAITING HUMAN DECISION; B-008 GATED. Sem merge, release, alteração de `main`, aceitação de risco ou promoção de AC.


---

## Snapshot vigente — M0012 — 2026-12-30 (revalidação)

- Repositório: `lmacrifilho-prog/Capri`.
- Branch integrada: `integration/M0012-browser-supply-chain`; HEAD de código em validação: `f35b9fb7d11aa67d481cc719762c8d72f2e4c290`. A PR #32 contém commits documentais posteriores, sem mudanças no código executável; continua aberta, Draft e não mesclada. `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`.
- M0012: `IN_PROGRESS / NOT_READY_FOR_DONE`. 7/7 AC PASS apenas no slice MCP; FR-014 Browser continua Must e R6 OPEN/BLOCKED.
- CI integrada anterior [#52580734603](https://github.com/lmacrifilho-prog/Capri/actions/runs/52580734603), commit `1bf1cec`: Windows x64 SUCCESS; RustSec/SBOM SUCCESS; Windows 11 GUI FAILURE no gate Browser (`enabled=false`, evento legado com `backendNodeId`). O aplicativo foi capturado; a navegação de destino não iniciou. Evidência detalhada: `07_STATE/EVIDENCE/M0012/CI-RUN-52580734603-ARTIFACT-REVIEW-2026-12-30.md`.
- SBOMs do run #525807: Desktop 456, Domain 58, Application 59 e Infrastructure 154 componentes; `cargo audit --deny warnings` SUCCESS. R5 permanece OPEN pela ausência de licença declarada em quatro crates Capri; nenhuma licença foi presumida.
- HEAD atual: [Windows toolchain/workspace #52843644476](https://github.com/lmacrifilho-prog/Capri/actions/runs/52843644476) PENDING com três jobs na fila; [feature graph #52843644443](https://github.com/lmacrifilho-prog/Capri/actions/runs/52843644443) QUEUED.
- Browser dedicado: [Stable 159 legacy cancel/FSA #52841866580](https://github.com/lmacrifilho-prog/Capri/actions/runs/52841866580) QUEUED; [Dev 161 strict app-owned FSA #52842808678](https://github.com/lmacrifilho-prog/Capri/actions/runs/52842808678) QUEUED. O Dev strict supersede o teste anterior #52842141250; nenhum resultado novo pode ser atribuído enquanto queued.
- Matriz runtime: Stable 159 e Beta 160 não anunciam `mode` no schema CDP incorporado; Dev 161 e Canary 162 anunciam `mode=cancel`. Canary Preview passou probes FSA em Windows Server 2022 x64, mas ainda não comprova Evergreen/Stable de produção nem o ambiente Windows 11 ARM64/target x64.
- DNS: `MAX_DNS_ANSWERS=32` limita as respostas únicas aceitas, sem cancelar o resolver do SO. R2/R8 mantêm residual.
- R5 continua OPEN por decisão de licença dos quatro crates Capri. CR-0001 segue DRAFT / AWAITING HUMAN DECISION. B-008 permanece GATED.
- Sem merge, release, alteração de `main`, aceite de advisory/risco ou habilitação de execução MCP/browser pessoal.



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


## Snapshot operacional vigente — M0012 / 2026-12-28

- Repositório: `lmacrifilho-prog/Capri`; missão ativa M0012; PR integrada #32 Draft/open; branch `integration/M0012-browser-supply-chain`.
- CI #1714 / run `52326132352`: Windows x64 SUCCESS; RustSec + quatro SBOMs CycloneDX 1.6 SUCCESS; Windows 11 GUI FAILURE no teste do seletor.
- Runtime Evergreen testado: WebView2 `159.0.4402.78`. O evento `Page.fileChooserOpened` observado é legado (`backendNodeId`, sem `type`); a política falhou fechada e não iniciou navegação. Não declarar cobertura de File System Access pickers.
- Browser isolado/proxy real e cleanup do perfil passaram nos estágios anteriores; a proteção integral do file chooser continua bloqueando o aceite.
- Supply-chain advisory audit/SBOM passou, mas revisão de licenças/metadados continua aberta. DNS do SO permanece bloqueante e sem cancelamento forçado.
- Evidência: `07_STATE/EVIDENCE/M0012/WEBVIEW2-FILE-CHOOSER-RUNTIME-BLOCKER-2026-12-28.md`.
- Estado: **IN_PROGRESS / NOT_READY_FOR_DONE**. PR #32 Draft, não mesclada. `main` não alterada. B-008 GATED; sem execução MCP remota, OAuth, STDIO ou grants Sensitive/Destructive.


## Snapshot M0012 — nova investigação de CDP e DNS Windows (2026-12-28)

- Commit de código em avaliação: `706995e55b131bb4ad3a84fe5087ec17671775df`. O Browser agora exige um handshake CDP de capacidade que manda `mode` inválido com `enabled=false`; só aceita a capability se o protocolo retornar `InvalidParams/-32602` com `Invalid mode`. Depois disso, habilita `mode=cancel` e exige evento moderno. CI Windows para validar ainda em andamento quando o snapshot foi registrado.
- Correção de evidência: WebView2 `159.0.4402.78` era Stable mais recente em 21/12/2026. `cdproto v0.161.4` é versão de bindings Go e não versão do runtime. A causa do evento legado da CI #1714 continua não verificada.
- Rama DNS `0.5.0` foi avaliado por fonte/tag `0e74a94ad9d8302b635a5f26a41678f46144b57f`: Windows `DnsQueryEx`, cancelamento com callback, timeout e limites configuráveis; licença MIT OR Apache-2.0; MSRV 1.97.0. Não foi integrada porque traz grafo de dependências substancial e a limitação de resposta do wrapper não impõe limite à alocação interna do parser.
- Evidências: `07_STATE/EVIDENCE/M0012/WEBVIEW2-FILE-CHOOSER-RUNTIME-BLOCKER-2026-12-28.md` (interpretação corrigida), `07_STATE/EVIDENCE/M0012/WINDOWS-NATIVE-DNS-RESOLVER-REVIEW-2026-12-28.md`.
- R2/R8 continuam PARTIALLY MITIGATED com residual; R6 segue OPEN/BLOCKED até CI confirmar handshake e evento. R5 license review continua aberta.
- Estado M0012 permanece **IN_PROGRESS / NOT_READY_FOR_DONE**. PR #32 permanece Draft, sem merge; `main` intocada.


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


## Snapshot operacional — M0012 / 2026-12-29, pós-Canary 162

- PR #32 continua Draft/open/mergeable/não mesclada; branch `integration/M0012-browser-supply-chain`; HEAD pré-atualização documental `2e93fa2d64288d09b18619e9d6f66435f1926780`. `main` inalterada.
- CI integrada #1752 / run `52528250615`: Windows x64 SUCCESS; RustSec/SBOM SUCCESS; Windows 11 GUI FAILURE no gate do seletor (`enabled=false`). Feature graph #52528250717 SUCCESS.
- Pesquisa isolada #52565732733: **SUCCESS** em Windows Server 2022 x64 com WebView2 Preview/Canary Microsoft-signed `162.0.4494.0`; Rustfmt, Clippy, testes, Release e smoke passaram.
- A aplicação recebeu evento browser-process `type=openFile`, sem `backendNodeId`/`requestId`; ownership do `mode=cancel` foi verificado. Os três FSA pickers foram cancelados com `AbortError`; proxy DNS-pinado, cleanup e encerramento passaram.
- Artifact #18165615174, SHA-256 `9847c4ccba083f1ed01ecca90c5a2c7ff74dd109e28d2708e4ea7c125094a953`; evidência `07_STATE/EVIDENCE/M0012/CI-RUN-52565732733-CANARY162-FSA-PICKERS-2026-12-29.md`.
- Limite: Preview 162 validado só em Windows Server 2022 x64 nativo; não comprova Windows 11 ARM64/target x64 nem Evergreen/Stable para usuários. R6/FR-014 Browser continua OPEN/BLOCKED; manter falha fechada no runtime sem prova.
- Próxima etapa: workflow isolado em `windows-11-arm`, com Edge/WebView2 Canary 162 x64 e MSVC host ARM64 / target x64. Não alterar o job Evergreen existente.
- R2/R8 mantêm residual DNS; R5 OPEN por decisão de licença das quatro crates; CR-0001 aguarda decisão humana; B-008 GATED.
- M0012 continua IN_PROGRESS / NOT_READY_FOR_DONE; 7/7 AC PASS são apenas do slice MCP. Sem merge/PR close/release/main change.

## Estado vigente após DEC-022 — 2026-12-30 (America/Sao_Paulo)

- Decisão humana: CR-0001 aprovada integralmente por DEC-022. **M0012 está DONE exclusivamente para FR-014-MCP (7/7 AC PASS) e é imutável para execução: não reabrir, não editar para trabalho futuro e não exigir retorno a esta missão.**
- FR-014 continua **Must** na Capri 1.0. FR-014-MCP pertence a M0012; FR-014-BROWSER pertence a M0017A. O requisito agregado só passa quando ambos os slices forem PASS.
- M0017A permanece BLOCKED, com seis ACs NOT_VERIFIED. O Browser permanece desabilitado/fail-closed. A evidência de Dev 161 (#52879891220) confirma o bloqueio funcional AbortError dos três FSA pickers, mas os eventos individuais foram renderer-legados sem `type`; AC-M0017A-03 não passa.
- Dev 161 (#52879891220): workflow SUCCESS em Windows 11 ARM64, WebView2 Preview 161.0.4465.0; artifact #18295810527, SHA-256 `f9cdc16760f8d27ce1f62aeedac7092059323fc40f1cc118e6fc70fc80604cf2`. O evento HTML inicial foi browser-process (`type=openFile`); para showOpenFilePicker/showSaveFilePicker/showDirectoryPicker não houve evento browser-process tipado. HTTPS/proxy DNS-pinned, limpeza do perfil e ExitCode 0 passaram. Esta coleta encerra o diagnóstico histórico, não libera Browser.
- M0013 está READY porque M0003, M0004 e M0009 estão DONE; segue independente de M0012 e pode iniciar sem aguardar M0017A.
- M0017 permanece BLOCKED e depende de M0012 (slice MCP concluído), M0014, M0015, M0016 e M0017A concluída. Deve auditar NFR-010/licenças internas (R5) e os resíduos DNS R2/R8, com mitigação ou aceite humano explícito antes de GO.
- R5, R2 e R8 continuam sem encerramento/aceite por transferência. R6/Browser continua OPEN/BLOCKED sob M0017A.
- Repositório oficial: `lmacrifilho-prog/Capri`; branch candidata M0012: `integration/M0012-browser-supply-chain`; PR #32 permanece Draft/open/não mesclada. `main` permanece em `4940282a88f95b113654cf379df26d96cdd484f2`.
- Próxima missão válida: **M0013 — Computer Use, inspeção somente leitura**. Nenhuma alteração, evidência ou dependência de M0013 deve exigir reabrir M0012.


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

## Atualização de continuidade — M0013 / CI #1957 (2027-01-01)

- Branch M0013: `mission/M0013-computer-use-read-only-independent-base`; HEAD de código após correção: `b6ef5c0fac175338e9929bf4e6441afaa3875714`. Commits posteriores nesta branch atualizam apenas documentação/evidência.
- CI #1957 / `53209743030` falhou em Clippy por `unnecessary_lazy_evaluations` nas duas expressões que mantêm Inspect/Capture em `Unsupported`. Workspace tests/build não foram alcançados; GUI skipped por push.
- Commit `b6ef5c0fac175338e9929bf4e6441afaa3875714` substituiu as closures por `.and(Err(DesktopAdapterFailure::Unsupported))`. O limite read-only foi preservado.
- CI #1958 / `53210056603`, no SHA corretivo, está em execução no Windows x64; GUI skipped no push.
- M0013 permanece `IN_PROGRESS`, 0/6 PASS, 6/6 NOT_VERIFIED. `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`; sem merge.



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
