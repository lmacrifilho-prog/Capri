# CONTEXTO ATUAL — CAPRI / M0013
**Atualizado em 2027-01-01 (BRT).** Esta seção prevalece sobre os snapshots históricos abaixo.

- Repositório oficial: `lmacrifilho-prog/Capri`. Branch ativa: `mission/M0013-computer-use-observe`; HEAD documental observado `9c77344dd1a047ee0f6da6f6493bf0f607ce2a66`. O código submetido à CI #1896 permanece no SHA `c9cc2d3a2a0daca8b02a5ecbc07e654e05a38449`; os commits seguintes desta ponta são documentais. Confirmar novamente HEAD/CI antes de qualquer escrita.
- `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`, inalterada. PR #32 continua Draft/open/não mesclada na linha M0012; não alterar nem mesclar.
- M0012 está `DONE` exclusivamente para MCP (7/7 AC PASS), por DEC-022; não reabrir. FR-014-BROWSER foi transferido para M0017A, ainda BLOCKED/fail-closed. R5 e R2/R8 continuam sem aceite e destinados à auditoria M0017.
- M0013 está `IN_PROGRESS`. Contratos Domain/Application e worker bounded/in-flight implementados. Adapter Windows UIA lista janelas top-level e inspeciona árvore limitada/sanitizada com target fingerprint revalidado. Adapter WGC captura uma única frame de HWND revalidado, cursor OFF, border ON, sem janelas secundárias, limita a 16 MP/64 MiB e descarta frame se target mudar. Nenhuma captura é persistida.
- WGC usa `windows-capture 2.1.0`; `CapturedWindowFrame` armazena RGBA8 sem afirmar alpha straight/premultiplied. Residual: `CaptureControl::stop()` faz join síncrono; timeout na espera pela frame não interrompe à força uma chamada nativa/driver bloqueada. O worker Application bounded previne fan-out, mas o timeout efetivo dessa chamada pode exceder o prazo.
- O manifesto ativa feature upstream `input` de `uiautomation 0.26.0` por import incondicional de MouseButton e `Win32_UI_WindowsAndMessaging` em `windows 0.101.0` para compilar. Capri não reexporta inputs nem expõe APIs de mutação; residual requer review de fronteira e teste de arquitetura antes de AC-05/06.
- Dependências RustSec atualizadas no lock canônico gerado por Cargo 1.100.1: `zbus 6.12.0` e `zgvariant 2.1.0`. No run #53158212761, geração/validação CycloneDX e `cargo audit` passaram após as atualizações; o job Windows falhou em erros de fonte que foram corrigidos. A execução posterior #53158968564 falhou apenas em Rustfmt; a formatação foi corrigida.
- Código/branch: UIA, WGC e OCR local por template estão implementados e compostos no runtime Windows na branch `mission/M0013-computer-use-observe`. O HEAD real da branch deve ser consultado no início de cada sessão; não usar SHA de snapshot documental como autoridade. O commit de código atualmente submetido à CI é `c9cc2d3a2a0daca8b02a5ecbc07e654e05a38449`; os commits recentes `48b0fb5d` (Rustfmt) e `c9cc2d3a` (metadados SBOM) são as alterações executáveis desta etapa, e commits posteriores são documentação.
- CI oficial atual: [run #1896](https://github.com/lmacrifilho-prog/Capri/actions/runs/53192009715), código validado no HEAD `c9cc2d3a2a0daca8b02a5ecbc07e654e05a38449`. Na última consulta, Windows x64 ainda executava validação workspace e RustSec/SBOM ainda instalava ferramentas; Windows 11 GUI foi `skipped` por ser evento `push`. Run #1894 falhou em Rustfmt e normalização SBOM; correções restritas foram aplicadas, sem reduzir os gates. #1896 ainda não tem resultado final.
- OCR local: `LocalTemplateOcrAdapter` usa `ocr::webocr::TemplateOcr`, pool privado de 1–2 threads e templates de fontes do sistema; `attach_desktop_observation` compõe UIA antes de OCR. A camada Application valida o target antes da captura, após captura e após OCR; recusa árvore truncada, password field que intersecte a região, password sem bounds, baixa similaridade e caixas fora da região. Evidência de implementação/limites: `07_STATE/EVIDENCE/M0013/OCR-LOCAL-TEMPLATE-IMPLEMENTATION-2027-01-01.md`.
- **0/6 AC M0013 PASS; todos permanecem NOT_VERIFIED.** Os testes de Application cobrem guardas OCR com fakes e o adapter tem teste com fonte sintética. Ainda não há prova end-to-end em uma janela real combinando UIA, WGC e reconhecimento de texto renderizado, nem benchmark de fontes/DPI. A CI #1896, mesmo se verde, não executa o smoke GUI em evento push.
- Próximo trabalho: fechar #1896 sem suprimir gates; se o workspace e SBOM passarem, preparar ensaio Windows 11 nativo por evento PR para janela descartável, target stale/close, uma frame WGC e OCR de uma região explícita com texto de fixture; registrar limites de timeout e qualidade. Sem egress, persistência de frames/texto ou APIs de mutação.
- Preservar `#![forbid(unsafe_code)]`, read-only real, dados de tela não confiáveis e falhas fail-closed. Sem input, clipboard write, automação mutável, processo arbitrário, credencial ou persistência da captura.
- Não alterar `main`, mesclar PR #32, publicar release, aceitar riscos ou promover AC sem evidência e autorização governante.
- **Gap de política OCR identificado por revisão estática:** `DesktopOcrObservationService::recognize_window_region` recebe apenas target, região e timeout. A chamada não codifica o motivo verificável pelo qual UIA está ausente/semanticamente insuficiente nem emite metadado de auditoria com esse motivo. A arquitetura exige essa justificativa. Até haver request/policy/audit metadata que imponha a condição, não considerar comprovado que OCR só é acionado como fallback autorizado.
- **Reprodutibilidade OCR:** `ocr::webocr::TemplateOcr` cria templates a partir das fontes instaladas no sistema; não há conjunto de fontes versionado/hash-pinned. Os scores são similaridade de template, não probabilidades calibradas. Variabilidade entre fontes/DPI permanece sem benchmark.

---

## Histórico de contexto anterior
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
## Snapshot mais recente — M0012 primeiro slice validado (2026-12-24)

- Missão ativa: **M0012 — Integração externa, navegador e MCP**, estado `IN_PROGRESS`.
- Repositório `lmacrifilho-prog/Capri`; branch `mission/M0012-external-browser-mcp`; HEAD observado `5277ef69fd32baa4185a94e1cd94e35c0c317a58`.
- PR #14 Draft e aberta, base `mission/M0009-controlled-tool-execution`. `main` continua `4940282a88f95b113654cf379df26d96cdd484f2`.
- Primeiro slice: Domain/Application/SQLite/Windows para registro MCP local, Disabled por padrão, optimistic concurrency e revogação terminal. Código: `18129e2200aa6e86cc034cb3cdbda98cf15751dc`.
- CI PR #1228 / run `51631009468`: **2/2 SUCCESS**; logs e artefato #17787645354 inspecionados. Evidência: `07_STATE/EVIDENCE/M0012/CI-RUN-51631009468-2026-12-24.md`.
- Grupos de testes do workspace: 125/29/2/47/93; Clippy `-D warnings`, Rustfmt, Release build, smoke Ollama real e smoke gráfico Windows 11 passaram.
- O artefato gráfico não contém UI MCP. Não há transporte, conexão, catálogo remoto, auth/OAuth nem browser isolado.
- **AC-M0012-01..07: 0/7 PASS; 7 NOT_VERIFIED.** CI do slice PASS não equivale a missão DONE.
- B-008 permanece GATED; nenhum grant Sensitive/Destructive foi concedido. Nenhum servidor externo, token ou perfil pessoal de browser foi conectado.
- Próximo gate: implementar um transporte Streamable HTTP isolado e validado (DNS/IP/SSRF, origin, TLS, redirects, limites e timeout) antes de qualquer descoberta/call remota. Manter STDIO fora do slice inicial.

---

## Snapshot mais recente — M0011 concluída / M0012 iniciada (2026-12-24)

Este snapshot substitui os handoffs históricos abaixo quando houver conflito.

- Missão ativa: **M0012 — Integração externa, navegador e MCP**, `IN_PROGRESS`.
- Repo: `lmacrifilho-prog/Capri`; branch: `mission/M0012-external-browser-mcp`; ponto de partida: `5284c50a5e525fe2db7d963769384f17390ed964`.
- M0011: **DONE**, AC 7/7 PASS; review APPROVED; CI #1221 2/2 SUCCESS; PR #13 merged em M0009 com commit `5284c50a5e525fe2db7d963769384f17390ed964`.
- M0009 base branch atual: `mission/M0009-controlled-tool-execution` no SHA `5284c50a5e525fe2db7d963769384f17390ed964`. `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`.
- M0012 scope/threat review: `07_STATE/EVIDENCE/M0012/SCOPE-AND-THREAT-REVIEW-2026-12-24.md`. AC-M0012-01..07: **7 NOT_VERIFIED**, código de integração 0 arquivos modificados, nenhuma conexão externa ativada.
- PD-M0002-05 ainda OPEN; FR-014 delimita integrações explicitamente configuradas e desligadas por padrão.
- Candidate `rmcp` 3.17.0; não adicionado. Avaliar Tokio, Streamable HTTP, auth feature, transitive dependencies e `chrono` advisory antes de escolher.
- Primeiro transporte em avaliação: Streamable HTTP; STDIO/child process fora do primeiro slice até consentimento do comando e sandbox. Browser deve usar perfil dedicado; nunca perfil pessoal.
- B-008 permanece GATED; não conceder Sensitive/Destructive. Não alterar main. Outros agentes podem atuar: verificar branch HEAD antes de qualquer escrita.

# Contexto atual da Capri

Atualizado em 2026-12-24 (America/Sao_Paulo). Repositório: https://github.com/lmacrifilho-prog/Capri

## Snapshot operacional vigente
- Missão ativa: **M0012 — Integração externa, navegador e MCP** (`IN_PROGRESS`).
- M0010: **DONE — 100%, 7/7 AC PASS**; PR #9 merged no destino `mission/M0009-controlled-tool-execution` em 2026-12-23; merge commit `d8e39f2d8d917e51c3e9d94e2aceb7a38fa22c43`.
- M0011: DONE, PR #13 merged; merge commit `5284c50a5e525fe2db7d963769384f17390ed964`.
- M0012 branch: `mission/M0012-external-browser-mcp`, criada a partir do merge M0011.
- HEAD M0011 confirmado no início desta consolidação: f72b3dcef6679ac3950748e0d7f914c451689e72; branch atual e blob SHAs devem ser reconferidos antes de qualquer escrita concorrente.
- M0009 branch atual inclui M0010 pelo merge commit acima; PR #8 permanece Draft/não mesclada. PR #7 (M0008) também permanece Draft/não mesclada.
- `main`: `4940282a88f95b113654cf379df26d96cdd484f2`, inalterada.
- PR #9 fechada/merged. CI PR do HEAD documental M0010 #51433059000: 2/2 SUCCESS (Windows x64 e Windows 11 GUI).
- CI M0011: PR run #1166 no HEAD de código 0d66e80f8bf32bb897d56388899c678572e6b778 foi disparada em 2026-12-24 e estava pendente na última consulta. Houve correções posteriores de compatibilidade GPUI e aprovação/negação individual; exigir uma nova CI 2/2 no HEAD final após essas alterações.
- Implementação M0011 abrangente: Domain `tasks.rs`; Application `agent_orchestration.rs` com TaskScheduler, OrchestrationSession, audit journal, approval lifecycle e DispatcherBackedAgentToolGateway; Infrastructure `sqlite_task_checkpoint_store.rs` e `sqlite_task_audit_sink.rs`.
- Implementado: DAG/dependencies, budgets rígidos, permissions subset, gateway pelo ToolDispatcher, cancelamento hierárquico, deadline, partial outcome, decisão segura de retomada, checkpoint sanitizado e audit trail append-only/cronológico.
- OrchestrationSession persiste o evento `Running` antes de entregar o token ao worker e grava checkpoint após flush do audit. Append audit e save checkpoint exatos são idempotentes para repetição após commit ambíguo.
- Testes escritos: grafos/ciclos, budgets, permissões, concorrência, deadline, approval decision, cancelamento, partial outcome, resume decisions, checkpoint, audit batch/reopen, session end-to-end nos dois adapters SQLite.
- M0011 ACs: 0/7 PASS; 7 NOT_VERIFIED. Fichas individuais em `07_STATE/EVIDENCE/M0011/AC-M0011-01.md` até `AC-M0011-07.md`.
- CI: #51445193952 falhou somente em Rustfmt no HEAD `e2ecdf047c265d18d97deda73eae4d250646f04d`; correções aplicadas. PR CI #51445473294 no HEAD `24aefe3437016d62fa49d0b12c142277f0b43a9e` pendente na última consulta. Não declarar PASS até 2/2 SUCCESS, logs e artefato inspecionados.
- Atualização de implementação: restore/resume após restart, painel de progresso, aprovação/negação humana de tarefas recuperadas e executor de agente real já foram conectados. Restam validação CI 2/2 do HEAD final, inspeção da captura Windows 11 e revisão dos sete ACs.
- B-008 continua GATED: nenhum grant Sensitive/Destructive; nenhuma tool sensível ativa.
- Working tree local NOT_VERIFIED; alterações desta sessão foram feitas pela integração GitHub na branch remota.

## Evidência técnica decisiva
- CI PR #760 / run 51419749656: **2/2 SUCCESS** em Windows x64 MSVC e Windows 11 Enterprise (host ARM64, target x64).
- Ambos os targets passaram Rust 1.100.1, Rustfmt, Clippy workspace -D warnings, testes --all-targets --locked e Release build --locked.
- Contagens por target: Application 78/78; Desktop/GPUI 28/28; Startup 2/2; Domain 30/30; Infrastructure 67/67; skill_catalog_import 1/1.
- B-009: integração de diretório real → reader → SQLite → reopen → ImportedInactive; executor zero, PASS.
- B-010/M0010-R7: handle-relative traversal, no-follow, validação do handle aberto, leitura pelo mesmo handle, limite durante enumeração. Testes de handle substituído, symlink race Unix, symlink/FIFO Unix, symlink/junction Windows e limite passaram. PASS.
- M0010-R2: captura inspecionada no artefato #17701510294. Screenshot 1044×788, SHA-256 e50c307b91e325ccffa5afa466c4731060accef280d1464fa8e41ff9c43a6418; painel de revisão e os botões Aprovar/Negar aparecem integralmente; fixture ImportedInactive.
- Evidência consolidada: 07_STATE/EVIDENCE/M0010/CI-RUN-51419749656-2026-12-23.md; fichas AC-M0010-01..07 atualizadas; DoD atualizado.

## Pendências autorizadas e limites
- **B-011/R-011:** encerrados pela DEC-019. A visibilidade pública está aceita, não é requisito e não bloqueia a missão. Não alterar a configuração.
- PR #9 segue Draft, aberta, sem merge; revisão formal de prontidão não registrada.
- B-008 segue GATED; nenhum grant Sensitive/Destructive e nenhuma tool sensível ativa.
- Cancelamento do executor é cooperativo; risco residual aceito.
- cargo audit/SBOM não foram executados; não declarar PASS.

## Governança
- Main inalterada; não mesclar PR #9 nesta etapa.
- Gates técnicos AC-M0010-01..07 PASS; B-011 N/A_APPROVED pela DEC-019. M0010 permanece **IN_REVIEW** por B-012 (migração SQLite v2 ainda em CI) e revisão formal humana do PR #9.
- Não iniciar M0011 antes de fechar essas pendências.


## Atualização vigente — 2026-12-23, após DEC-019 e correção B-012

- Branch M0010: `mission/M0010-skill-system`; HEAD: `62c20d0aa83f6b32156d4897d43e9cbbd766f29e`.
- PR #9 continua aberta, Draft, não mesclada; head `62c20d0aa83f6b32156d4897d43e9cbbd766f29e`; base `mission/M0009-controlled-tool-execution`.
- DEC-019 supersede a obrigação de repositório privado da DEC-004 para este repositório. B-011 = N/A_APPROVED; R-011 = CLOSED. Não alterar visibilidade.
- AC-M0010-01..07 permanecem PASS na CI #760 (2/2). B-009 PASS e B-010 PASS.
- B-012/M0010-R8: migração SQLite v2 implementada para alinhar persistência ao limite Domain de 96 caracteres; teste de migração v1 com dados preexistentes e gravação de ID máximo. CI #51425758599 (pull_request) e #51425747105 (push) foram disparadas no commit atual; resultado ainda pendente neste snapshot.
- B-008 segue GATED: não conceder permissões Sensitive/Destructive e não ativar tools sensíveis.
- `cargo audit` e SBOM permanecem no gate M0017, conforme decisão registrada; não são declarados executados ou PASS nesta missão.
- Não fazer merge, não alterar `main` e não iniciar M0011 neste estágio. Revisão formal independente do PR #9 ainda não registrada.


## Snapshot vigente — após CI PR #51429298118 (2026-12-23)

- Missão: M0010 — Sistema de Skills; estado **IN_REVIEW — gates técnicos completos, decisão formal de PR pendente**.
- Branch `mission/M0010-skill-system`; HEAD de código validado: `8ff51caf297c1dd12580e220d85225abfbebd47d`.
- PR #9: aberta, Draft, não mesclada; head SHA idêntico ao código validado; base `mission/M0009-controlled-tool-execution`.
- CI pull_request #51429298118 e push #51429280224: ambos **SUCCESS**; PR CI 2/2 SUCCESS (Windows x64 + Windows 11 GUI).
- Por target: Application 78/78; Desktop/GPUI 28/28; Startup 2/2; Domain 30/30; Infrastructure 71/71; skill_catalog_import 1/1. Rustfmt, Clippy -D warnings, workspace tests e Release build passaram.
- B-012/M0010-R8 = RESOLVED/PASS; migrações SQLite V1/V2 imutáveis; V3 aceita JSON até 1 MiB; quatro regressões de migração/checksum/round-trip passaram. Evidência em `CI-RUN-51429298118-2026-12-23.md`.
- AC-M0010-01..07 = 7/7 PASS; B-009 PASS; B-010/M0010-R7 PASS; M0010-R2 PASS.
- Artefato #17704905129 inspecionado: PNG 1044×788, DPI 96, SHA-256 `e50c307b91e325ccffa5afa466c4731060accef280d1464fa8e41ff9c43a6418`; painel e botões Aprovar/Negar completos. Fixture inativa; nenhum clique de decisão, grant ou execução.
- DEC-019: visibilidade pública aceita; B-011 N/A_APPROVED; R-011 CLOSED.
- Main permanece `4940282a88f95b113654cf379df26d96cdd484f2`; não houve merge nem alteração.
- B-008 continua GATED; nenhum grant Sensitive/Destructive. `cargo audit`/SBOM continuam atribuídos ao gate M0017, não executados aqui.
- PR #9 ainda não tem review formal independente. Não converter Draft para Ready, não mesclar e não iniciar M0011 sem decisão explícita.

## Handoff operacional atual — M0011

- M0010 foi encerrada por merge autorizado da PR #9. Não repetir o merge nem alterar main.
- M0011 está ativa, branch `mission/M0011-agent-orchestration`, PR #13 Draft.
- Preserve trabalho concorrente: confirme HEAD e arquivos antes de editar. Nunca sobrescreva commits de outros agentes.
- O primeiro incremento ainda não está aprovado: a CI inicial falhou em Rustfmt. Não promova ACs antes de CI 2/2 e inspeção de evidência.
- Arquivos criados/alterados: `crates/capri-domain/src/tasks.rs`, `crates/capri-application/src/agent_orchestration.rs`, `crates/capri-domain/src/lib.rs`, `crates/capri-application/src/lib.rs`, missão M0011, board, project state e este contexto.

## Handoff mais recente — 2026-12-23

- HEAD inicial do último ciclo de formatação: `24aefe3437016d62fa49d0b12c142277f0b43a9e`; a branch avançou depois por atualização da missão/board/project state. Antes de qualquer escrita, consultar branch head e blobs para preservar agentes paralelos.
- PR #13 permanece Draft, aberta e base M0009; não fazer merge sem solicitação específica posterior.
- Main continua `4940282a88f95b113654cf379df26d96cdd484f2`.
- CI do HEAD `e2ecdf047c265d18d97deda73eae4d250646f04d` falhou exclusivamente em Rustfmt; diffs aplicados em `agent_orchestration.rs`, `sqlite_task_audit_sink.rs` e `sqlite_task_checkpoint_store.rs`. CI PR #51445473294 foi disparada no HEAD `24aefe3437016d62fa49d9d12c142277f0b43a9e` (verificar SHA no GitHub; resultado não confirmado).
- Não promover ACs: 7/7 NOT_VERIFIED. Evidências individuais em `07_STATE/EVIDENCE/M0011/` descrevem implementação, testes e gates pendentes.
- Gaps: scheduler restore a partir de checkpoint + audit após restart; visual progress; human approval broker UI; agent runtime/executor real. B-008 GATED, sem permissões Sensitive/Destructive.

## Preparação atual de encerramento — 2026-12-24

- PR #13 continua Draft e aberta, base mission/M0009-controlled-tool-execution. M0011 permanece IN_PROGRESS, 0/7 AC PASS e 7/7 NOT_VERIFIED.
- A recuperação persistente está integrada ao bootstrap Windows, ApplicationRuntime e Agents UI. Restore não inicia workers nem restaura permissões; resume exige perfil original e permissões reautorizadas.
- Para WaitingApproval recuperado, UI agora expõe aprovar e negar por tarefa; ambas as ações registram no journal e não iniciam workers. Resume é separado. OutcomeUnknown exige confirmação individual para retry.
- Última falha de compilação identificada: GPUI não reconhecia Role::Alert em Div. Modifier removido; nova CI no HEAD final ainda precisa confirmar build, testes e captura.
- B-008 continua GATED; nenhuma permissão Sensitive/Destructive ou ferramenta sensível ativa. Main continua inalterada.
- Não marcar DONE, não mover PR para Ready e não mesclar antes de 2/2 CI, inspeção de logs/captura e revisão de todos os ACs; merge depende de autorização humana.

## M0011 — validação final técnica (2026-12-24)

- CI PR #1188 / run 51588540255 terminou **2/2 SUCCESS** no código `d0f22708136a5f56b064daf10dc39b239a065374`: Windows x64 MSVC e Windows 11 Enterprise em host ARM64 com target x64; Rust/Cargo 1.100.1.
- Rustfmt, Clippy `-D warnings`, testes workspace e Release build passaram nos dois jobs. Suítes por target: Application 117, Desktop/GPUI 29, Startup 2, Domain 41, Infrastructure 90 e `skill_catalog_import` 1 — **280/280 testes**; smoke de toolchain 1/1. No job x64, integração Ollama real 1/1.
- Artifact Windows 11: 17768923162; ZIP SHA-256 `cddfb2c0bbf4679ca0790c9dd45371a925e82e39f1fb030930c7bc6ef5f267da`. Captura Agents 1044×788, DPI 96, PNG SHA-256 `c8272af7858c02881bb38e43e7c672db0cde20179377a7ce2ab6d66b049693e8`; foreground activation não foi concedida, então o HWND verificado foi capturado via PrintWindow.
- Inspeção visual confirmou WaitingApproval recuperado, Aprovar/Negar individuais e Retomar separadamente visíveis. Nenhum botão foi ativado.
- **AC-M0011-01..07: 7/7 PASS.** Evidência detalhada em `07_STATE/EVIDENCE/M0011/CI-RUN-51588540255-2026-12-24.md`.
- Limitações: runner executa tarefas prontas sequencialmente por opção conservadora; cancelamento é cooperativo; audit e checkpoint são stores SQLite separados, com replay idempotente e restore fail-closed.
- B-008 continua GATED; nenhum grant Sensitive/Destructive. PR #13 continua Draft e aberta; main permanece `4940282a88f95b113654cf379df26d96cdd484f2`. M0011 permanece `IN_REVIEW` até revisão formal/decisão de merge; nada foi mesclado.

## Snapshot vigente — após CI #1203 (2026-12-24)

- Missão ativa: **M0011 — Orquestração de agentes e tarefas**, estado **IN_REVIEW**, 7/7 AC PASS revalidados.
- Branch: `mission/M0011-agent-orchestration`; PR #13 aberta, Draft, base `mission/M0009-controlled-tool-execution`. Código validado: `a50d44d01bf554cf2af881ad9f3beb3847e155c8`.
- CI [#1203 / run 51597484907](https://github.com/lmacrifilho-prog/Capri/actions/runs/51597484907): **2/2 SUCCESS**; Windows x64 MSVC e Windows 11 Enterprise em host ARM64 / target x64; Rust/Cargo 1.100.1.
- Por target: Application 119, Desktop/GPUI 29, Startup 2, Domain 41, Infrastructure 90 e skill_catalog_import 1 — **282/282 testes**. Rustfmt, Clippy `-D warnings`, workspace tests e Release build passaram.
- O runner agora executa em paralelo apenas tarefas prontas com escopos de leitura, respeitando `max_concurrency`. Permissões de escrita, rede, clipboard write e interação desktop são exclusivas. Testes novos de paralelismo/isolamento passaram nos dois targets.
- Transições, reservas de tokens, journal e checkpoint continuam serializados; panic de worker é `OutcomeUnknown`, sem retry automático.
- Ollama Windows oficial + `qwen2.5:0.5b` + identidade e streaming real `/api/chat`: 1/1 PASS no x64.
- Artifact Windows 11 [17771744892](https://github.com/lmacrifilho-prog/Capri/actions/runs/51597484907/artifacts/17771744892) inspecionado. Agents screenshot 1044×788/DPI 96; Aprovar/Negar individuais e Retomar separado; nenhum controle de decisão foi acionado. Foreground activation não concedida; captura via PrintWindow do HWND verificado.
- Evidência: `07_STATE/EVIDENCE/M0011/CI-RUN-51597484907-2026-12-24.md`; fichas AC-M0011-01..07 atualizadas.
- Riscos residuais: cancelamento cooperativo; audit e checkpoint em dois stores SQLite, mitigados por replay idempotente e restore fail-closed; B-008 permanece GATED.
- PR #13 permanece Draft e sem merge; `main` continua `4940282a88f95b113654cf379df26d96cdd484f2`. Revisão formal independente e decisão humana de merge pendentes. Não iniciar M0012 nesta etapa.


## Snapshot vigente — após CI #1220 (2026-12-24)

- Missão ativa: **M0011 — Orquestração de agentes e tarefas**, estado **IN_REVIEW**, 7/7 AC PASS revalidados.
- Branch `mission/M0011-agent-orchestration`; PR #13 Draft, aberta, não mesclada; base `mission/M0009-controlled-tool-execution`. Código validado: `5638c50e8d18983f0640762a092e268dd3ec243b`.
- CI [#1220 / run 51604853499](https://github.com/lmacrifilho-prog/Capri/actions/runs/51604853499): **2/2 SUCCESS** em Windows x64 e Windows 11 Enterprise host ARM64 / target x64. Rustfmt, Clippy, workspace tests e Release build passaram.
- Por target: Application 123, Desktop/GPUI 29, Startup 2, Domain 41, Infrastructure 90, skill_catalog_import 1 — **286/286**.
- Correções validadas: filho permanece elegível após pai Succeeded e bloqueia após falha do pai; watchdog do runner impõe deadline durante execução e sinaliza cancelamento. Quatro testes novos passaram em ambos os targets.
- Ollama oficial + `qwen2.5:0.5b`, identidade verificada e streaming `/api/chat`: 1/1 PASS no x64.
- Windows 11: build Release, janela nativa e Agents Recovery smoke passaram; artifact [17776398316](https://github.com/lmacrifilho-prog/Capri/actions/runs/51604853499/artifacts/17776398316) inspecionado. Captura 1044×788 mostra Aprovar/Negar individuais e Retomar execução recuperada separados; nenhum botão acionado.
- Evidência: `07_STATE/EVIDENCE/M0011/CI-RUN-51604853499-2026-12-24.md`; AC-M0011-02 reancorado no run #1220.
- Riscos: cancelamento cooperativo; audit/checkpoint em stores SQLite separados com replay idempotente e restore fail-closed. B-008 GATED; nenhum grant Sensitive/Destructive.
- Main permanece `4940282a88f95b113654cf379df26d96cdd484f2`. Revisão formal independente e decisão humana da PR #13 ainda pendentes. Não iniciar M0012 automaticamente.


## Snapshot mais recente — M0012 primeiro slice (2026-12-24)

- Branch `mission/M0012-external-browser-mcp`, último commit de código conhecido `18129e2200aa6e86cc034cb3cdbda98cf15751dc`; PR #14 Draft e aberta, base `mission/M0009-controlled-tool-execution`.
- M0011 concluída e integrada em M0009 via PR #13 / merge `5284c50a5e525fe2db7d963769384f17390ed964`; 7/7 AC PASS, review APPROVED, CI #1221 2/2 SUCCESS.
- M0012: registry local Domain/Application/SQLite/Windows implementado, somente Disabled/Revoked; sem SDK de rede, transport, auth, browser, UI ou conexão externa. Testes escritos, execução pendente.
- CI PR #1227 / 51629636168: IN_PROGRESS, Windows x64 + Windows 11 ARM64/target x64. Push #1226 / 51629627444: IN_PROGRESS x64, Windows 11 job skipped no evento push. Rustfmt corrigido no commit `18129e2`; aguardar resultado total e inspecionar logs/artefato.
- AC-M0012-01..07 = 7 NOT_VERIFIED. B-008 GATED. Main segue `4940282a88f95b113654cf379df26d96cdd484f2`.
- Futuro transporte deve validar DNS/IP/SSRF/redirect/TLS; endpoint HTTPS armazenado não é prova de segurança de conexão.
- Antes de escrever, reconferir HEAD; agentes concorrentes podem alterar a branch.

## Addendum operacional — CI M0013 / 2027-01-01 17:10 BRT

- Branch observada: `mission/M0013-computer-use-observe`; HEAD de código observado `4f4c44b8ff2e40b2b24ac733b75fb203ed1043f6`. `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2` e não foi alterada.
- M0012 segue DONE apenas para MCP por DEC-022. Não reabrir M0001–M0012. M0013 é a única missão ativa e permanece 0/6 AC PASS, todos NOT_VERIFIED.
- CI #1896 no SHA `c9cc2d3a` terminou FAILURE: Clippy por import não usado; testes/build do workspace não foram alcançados. SBOMs CycloneDX 1.6 (quatro pacotes/componentes) e 37 normalizações SPDX passaram; `cargo audit --deny warnings` falhou em seis advisories introduzidos pelo OCR.
- CI #1897 no SHA `17285d0` terminou CANCELLED; o job Windows falhou em Rustfmt antes de validar o workspace. CI #1898 no SHA `5dcc9b9` terminou CANCELLED durante checkout, sem validar o fix do script CRLF.
- CI #1899 no SHA `4f4c44b` estava IN_PROGRESS na última consulta: Windows x64 em validação do workspace; RustSec/SBOM instalando ferramentas; GUI Windows 11 SKIPPED por evento `push`. Não assumir conclusão.
- O script de CI que verificava `paste`/`ttf-parser` por `grep -x` sobre Cargo.lock CRLF foi corrigido no commit `5dcc9b9` para usar `cargo tree`; #1898 foi cancelada antes dessa etapa.
- Os seis advisories associados ao `ocr 0.1.6` são chrono 0.4.46, custom_derive 0.1.7, paste 1.0.15, rusttype 0.9.3, ttf-parser 0.15.2 e rand 0.7.3. O grafo do Cargo.lock foi reconstruído estaticamente; aguardar confirmação do `cargo tree` na #1899.
- Alternativas preliminares: `fontdue` não elimina a preocupação ttf-parser; `swash`/`skrifa` permitiria rasterização de glyphs e matcher próprio, mas exigiria implementação/benchmark; `rusto-rs` permite config com pesos PP-OCRv6 locais, porém o caminho default baixa pesos. Nenhuma alternativa foi integrada, compilada ou auditada.
- O fallback OCR ainda não exige nem registra razão tipada para UIA ausente/semanticamente insuficiente; fontes do sistema não são assets hash-pinned e score é similaridade, não probabilidade calibrada.
- Não houve testes locais Cargo nem ensaio GUI local. Nenhuma dependência foi adicionada/removida. Sem merge, release, alteração de main ou promoção de AC.

## Atualização de CI #1899 — 2027-01-01 17:13 BRT

- Run #1899 (`53192862003`) valida o código SHA `4f4c44b8ff2e40b2b24ac733b75fb203ed1043f6`; a execução global permanece `IN_PROGRESS` porque o job RustSec/SBOM (`164722079707`) ainda estava instalando as ferramentas na última consulta.
- O job Windows x64 (`164722080106`) terminou `FAILURE`. `cargo fmt --all -- --check` passou após o commit `4f4c44b`; durante compilação dos testes do crate `capri-application`, falhou com `E0422` em `crates/capri-application/src/computer_use.rs:1046`: `OcrCharacterSnapshot` não está em escopo no helper `line()` de `ocr_observation_tests`.
- O diagnóstico confirma que o tipo não deve voltar ao import geral (isso reintroduziria Clippy `unused_imports` no build normal); a correção proposta é um `use capri_domain::computer_use::OcrCharacterSnapshot;` dentro do módulo `#[cfg(test)] mod ocr_observation_tests`.
- O job RustSec/SBOM segue `IN_PROGRESS`; não há resultado de `cargo audit` para #1899 até esta consulta. O job GUI Windows 11 foi `SKIPPED` por evento `push`.
- Não houve teste local. M0013 continua `IN_PROGRESS`, 0/6 AC PASS; todos os critérios permanecem `NOT_VERIFIED`. O fix de import de teste ainda não foi enviado porque a trilha supply-chain #1899 estava ativa.
- Próximo passo: aguardar a conclusão do job supply-chain #1899, corrigir apenas o import test-only, disparar nova CI e manter o gate RustSec sem ignorar advisories.


## Atualização posterior — CI #1899 e #1900 — 2027-01-01 17:15 BRT

- CI #1899 (`53192862003`) terminou `CANCELLED` após o commit de correção entrar na branch. Antes do cancelamento, o job Windows x64 falhou na compilação de testes porque `OcrCharacterSnapshot` faltava no escopo de `ocr_observation_tests`; o job GUI foi `SKIPPED` por evento `push`; o job RustSec/SBOM foi cancelado durante a inspeção de grafo, antes de `cargo audit`.
- A correção test-only já foi aplicada no commit `3f0ccfae7d4c044570ce0af82001e3efba10ac9b`: `use capri_domain::computer_use::OcrCharacterSnapshot;` está dentro de `#[cfg(test)] mod ocr_observation_tests`, sem voltar ao import de produção que havia causado Clippy `unused_imports`.
- CI #1900 (`53193458237`) está `IN_PROGRESS` exatamente no SHA `3f0ccfae7d4c044570ce0af82001e3efba10ac9b`. Windows x64 e RustSec/SBOM estão ativos; GUI Windows 11 foi `SKIPPED` por evento `push`. Nenhum resultado final da #1900 está confirmado.
- O bloqueio RustSec permanece sem remediação: `ocr 0.1.6` continua trazendo seis advisories ao grafo normal/build. Não suprimir advisories. A avaliação de alternativas ainda é pesquisa preliminar; não houve troca de engine, alteração de Cargo.toml/Cargo.lock ou download de pesos.
- M0013 segue `IN_PROGRESS`, 0/6 AC PASS, todos `NOT_VERIFIED`. Nenhum teste local ou GUI foi executado nesta sessão. `main` permaneceu inalterada; M0001–M0012 não foram reabertas; PR #32 não foi mesclada.
