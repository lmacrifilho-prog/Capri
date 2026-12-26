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


## Snapshot de validação — 2026-12-26 — CI #1668/#1670

- CI #1668 / run `51988850828`, PR #23, HEAD `a2432abe8d40a36840a37d5da512141892ced9f0`: Windows x64 e Windows 11 ARM64 host/x64 target SUCCESS. Testes do helper de cleanup para lock transitório e erro de permissão passaram no job GUI. RustSec/SBOM falhou na auditoria; SBOMs geradas, validadas e publicadas.
- CI #1670 / run `51989459600`, PR #29, HEAD `f78ea94416e82401c031d58ff809e10547f404aa`: os dois jobs Windows SUCCESS. Logs de ambos executaram a suíte `browser_navigation_policy`, incluindo vetores IPv6 especiais, transição e endereços públicos. RustSec/SBOM foi o único job vermelho.
- PR #26 HEAD atual `c6626b5d5a3589a2a49e63ee3f681e2ffdbc5bde`: dois testes adicionais cobrem NotFound idempotente e limite de nove tentativas. Nenhuma CI está associada a esse SHA; a remoção física do perfil Browser continua NOT_VERIFIED. A evidência #1650 refere-se a HEAD anterior e só aprovou fallback DACL após o perfil persistir.
- R5 permanece aberto: RustSec não publica versão corrigida para `paste` nem `ttf-parser`. `pastey` e `macro_paste` são candidatos para experimento de compatibilidade isolado; GPUI 0.3.0 continua dependendo de `ttf-parser ^0.25`, e migração para `skrifa` exige adaptação upstream. Nenhuma exceção, waiver ou override foi introduzido.
- PRs #23–#29 continuam Draft/open; nenhum merge foi executado. `main` continua em `4940282a88f95b113654cf379df26d96cdd484f2`. M0012 permanece `IN_PROGRESS / NOT_READY_FOR_DONE`; FR-014 Must; CR-0001 pendente.

## Estado PR #26 sincronizado e CI #1673 — 2026-12-26

- PR #26 atual HEAD `7beddce1045a92380130376fce5897b361d8ac50`; base compare com PR #23 HEAD `a2432abe8d40a36840a37d5da512141892ced9f0`: `ahead_by=17`, `behind_by=0`; GitHub API `mergeable=true`, Draft permanece.
- Commit de sincronização `f1991bc666c3a7368ba93c13626ea7961b5cda7f` preservou ambos os históricos (base #23 e branch #26); formatação corrigida em `9f8459e94fa45f555020bca475be543b8880690b`. Commit atual de CI-only `7beddce1045a92380130376fce5897b361d8ac50` mantém a mesma árvore de código formatada.
- CI #1671 / `52025075462`: cancelada depois de encontrar somente divergência rustfmt na primeira tentativa. CI #1672 / `52025228369`: cancelada por avanço da branch. CI #1673 / `52025293874`: valida o HEAD atual; último estado consultado: GUI, x64 e RustSec em andamento.
- Cleanup físico do perfil ainda NOT_VERIFIED. A CI atual deve executar os novos testes unitários NotFound/max-nine e o BrowserSession real; apenas depois dos logs e artefatos decidir o status de cleanup.
- PR #27 source-kind-aware continua separada e Draft; não presumir a implementação dentro da branch #26.

## Snapshot CI #1673 — 2026-12-26 23:37 UTC

HEAD #26 `7beddce1045a92380130376fce5897b361d8ac50`. Run `52025293874`: RustSec/SBOM job completed FAILURE only at `cargo audit --deny warnings`; the active Windows x64 dependency-path inspection passed. Four CycloneDX SBOMs passed validation and upload: desktop 468 components, domain 58, application 59, infrastructure 153; artifact ID `17942556477`. Audit reports exactly RUSTSEC-2024-0436 paste and RUSTSEC-2026-0192 ttf-parser. Windows x64 and Windows 11 ARM64 GUI jobs still IN_PROGRESS at the last query; do not assign their result or cleanup status yet. PR #26 remains Draft and mergeable=true.