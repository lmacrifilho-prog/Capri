# M0012 — prontidão para encerramento — 2026-12-25

**Status:** `NOT_READY_FOR_DONE` — preparação concluída; a missão permanece `IN_PROGRESS`.  
**Branch:** `mission/M0012-discovery-integration`  
**Último HEAD documental validado pela CI #1579:** `823129e6adc67558a09f21c3784aa0266201013b` (a sincronização desta evidência cria um novo snapshot); código validado em `1a0a82943f717a9d26d911eafe9f09683620265c`.  
**PR principal:** [#22](https://github.com/lmacrifilho-prog/Capri/pull/22), Draft, aberta, não mesclada.

## 1. O que já está concluído

- AC-M0012-01..07: **7/7 PASS; 0 FAIL; 0 NOT_VERIFIED** dentro dos limites descritos nas evidências.
- CI #1577 / run [51832659455](https://github.com/lmacrifilho-prog/Capri/actions/runs/51832659455): **2/2 SUCCESS** no HEAD de código `1a0a829`.
- CI #1579 / run [51837092615](https://github.com/lmacrifilho-prog/Capri/actions/runs/51837092615): **2/2 SUCCESS** no snapshot documental `823129e`, Windows x64 e Windows 11 ARM64/target x64.
- Em cada ambiente: 361 testes centrais do workspace aprovados (144 + 33 + 2 + 66 + 116), Rustfmt, Clippy `-D warnings` e Release build. Também passou 1 teste de importação do catálogo em cada ambiente; x64 passou smoke de crate e Ollama real 1/1.
- Smoke GUI Windows 11: captura MCP inspecionada; fixture Disabled; Tab/Enter testaram navegação de rota. Nenhum botão de descoberta/review/revogação MCP foi clicado; foreground activation não foi concedida.
- Artefato #17869705103, 875.432 bytes, SHA-256 `6d3d829a7008a837306e9801767555f97c4ede7cc75018e491e3bad592182f67`.
- Transporte MCP Streamable HTTP, inventário de tools/resources, revisão humana, estado Disabled/revogação e registro guardado no ToolDispatcher presentes.
- Execução remota MCP permanece negada; `tools/call` e `resources/read` não foram habilitados.
- AC-07 PASS tem escopo limitado: o teste envia uma resposta HTTP 401 com desafio Bearer `invalid_token`/expiração, confirma ausência de Authorization/Cookie e ausência de retry. Nenhum token real ou lifecycle OAuth foi implementado, conforme DEC-020.

## 2. Bloqueios reais do Definition of Done

| Gate | Estado | Evidência / ação exigida |
|---|---|---|
| DoD-01 — browser isolado | **OPEN — PARTIAL / NOT RUNTIME VERIFIED** | Retificação de 2026-12-26: o HEAD M0012 contém port Application, UI de abertura explícita e adapter WebView2 com perfil ACL privado e modo privado (revisão estática em `07_STATE/EVIDENCE/M0012/BROWSER-IMPLEMENTATION-REVIEW-2026-12-26.md`). Isso corrige a afirmação anterior de ausência total de código, mas não comprova smoke real da janela WebView2 nem fecha DNS rebinding de sub-recursos; FR-014 continua Must e PD-M0002-05 OPEN. CR-0001 continua pendente. |
| DoD-02 — supply chain | **OPEN** | R5 continua OPEN. Cargo.lock e versões exatas existem; a CI valida build locked e gera feature graph, mas não foi encontrada evidência de auditoria formal completa de todas as dependências transitivas, licenças/obrigações, advisories, fontes/actions e SBOM. Executar e registrar auditoria reproduzível. |
| DoD-03 — risco DNS/runtime | **RESIDUAL / ACCEPTANCE REQUIRED** | Resolver do SO é bloqueante e não cancelável à força. Deadline de 5 s e gate global de uma vaga limitam o impacto, mas não eliminam a possibilidade de worker continuar preso. Rever M0012-R2/R8; mitigar adicionalmente ou obter aceitação explícita do risco residual. |
| DoD-04 — cadeia de PRs | **OPEN** | PR #22 continua Draft/open e foi revalidada como `mergeable=true / clean` após a CI #1579. A cadeia empilhada #16–#22 ainda precisa de reconciliação ordenada; PR #16 permanece `mergeable=false / dirty` na consulta mais recente. Revalidar merge-bases/snapshots de todas as PRs antes de integrar; preservar commits e não usar force-push. PR #15 está fechada sem merge. |
| DoD-05 — CI do snapshot documental | **PASS — snapshot #823129e** | CI #1579 / run [51837092615](https://github.com/lmacrifilho-prog/Capri/actions/runs/51837092615) concluiu 2/2 SUCCESS e o artefato foi inspecionado. CI #1578 foi cancelada por supersessão, não por falha. Esta atualização documental gera um novo HEAD; a validação do último HEAD integrado continua obrigatória no DoD-06. |
| DoD-06 — revisão final e integração | **PENDING** | Revisão humana da PR/CR e integração ordenada da cadeia. Merge, conversão de Draft para Ready, fechamento da missão ou alteração de `main` requerem autorização específica. |

## 3. Limites intencionais — não tratar como defeito nem habilitar para fechar

- DEC-020 exclui OAuth, bearer credentials, cookies de autenticação, STDIO/child process e browser pessoal neste primeiro slice.
- Nenhum servidor MCP está habilitado para execução de ferramentas remotas. O Dispatcher mantém `McpExecutionDisabled` ou `McpBindingInvalid` antes do executor.
- Nenhuma leitura de recursos remotos está implementada.
- B-008 permanece GATED; nenhum grant Sensitive/Destructive foi criado.
- Esses limites de segurança não são para ser removidos como atalho para aumentar o número de PASS.

## 4. Proposta de decisão de escopo

A CR-0001 anexa propõe manter FR-014 como Must da Capri 1.0, dividir a entrega MCP da entrega Browser e atribuir o perfil/browser isolado a uma missão futura ainda não numerada. Isso permitiria encerrar M0012 como o primeiro vertical slice MCP apenas após aprovação da CR e dos demais gates do DoD. A CR está em rascunho; não altera a baseline nem autoriza fechamento.

Alternativa sem alteração de escopo: manter M0012 aberta e implementar o perfil de browser isolado nesta mesma missão.

## 5. Checklist de saída

- [x] AC-M0012-01..07 PASS com evidência.
- [x] CI de código #1577 2/2 SUCCESS.
- [x] Artefato gráfico #17867094258 inspecionado.
- [x] Estado, risco, backlog e próximo prompt atualizados.
- [x] CI #1579 2/2 SUCCESS no HEAD documental `823129e`; artefato #17869705103 e captura MCP inspecionados.
- [ ] CI final 2/2 no último HEAD após reconciliação e integração da cadeia de PRs.
- [ ] Decisão humana sobre CR-0001 e destino do browser.
- [ ] Auditoria de dependências transitivas, licenças, advisories e SBOM concluída.
- [ ] R2/R8 mitigados ou aceitos formalmente.
- [ ] Bases/snapshots da cadeia PR #16–#22 reconciliados; PR #16 com estado dirty resolvida.
- [ ] Revisão humana final e autorização específica para integração.
- [ ] CI final 2/2 executada no último HEAD integrado.

## 6. Regra de status

**M0012 deve permanecer `IN_PROGRESS`.** Não marcar `DONE` somente porque os sete ACs estão PASS. O fechamento só é elegível depois que todos os gates aplicáveis acima forem resolvidos ou formalmente aceitos, a cadeia de PRs estiver reconciliada e o último HEAD tiver validação completa.

`main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`; nenhuma PR foi mesclada ou fechada por esta preparação.


## Atualização factual — revisão Browser de 2026-12-26

A inspeção do HEAD `e38b119ac9c9248cdc040594e0d8169dd34b9dac` demonstrou implementação parcial de Browser: port Application, solicitação somente por clique/Enter, adapter WebView2, diretório próprio com ACL protegida, modo privado e negação de popups/downloads/permissões. A revisão completa e os hashes de arquivos estão em `07_STATE/EVIDENCE/M0012/BROWSER-IMPLEMENTATION-REVIEW-2026-12-26.md`.

A CI #1650 / run 51940109284 (PR #26) abriu uma janela WebView2 separada no runner Windows 11 Enterprise ARM64 host / x64 target, confirmou NavigationCompleted success, source https://example.com/, title Example Domain, captura de HWND separado e WM_CLOSE sem encerrar o host. O perfil permaneceu retido por arquivos bloqueados, mas a DACL protegida foi validada para usuário atual, SYSTEM e Administrators. Artifact 17909895653 (37 arquivos), SHA-256 5b05150195c8da1fa3a20ef6849036cf9ae0daf9eeae000cfbc98cfc674a799c. DoD-01 continua OPEN porque DNS rebinding de sub-recursos, cleanup físico e crash recovery permanecem sem prova. PR #24/CI #1651 valida teste GPUI no HEAD dbc1b2bf864faa3575f12601507260a5478bc15a e estava em andamento.

Os gates DoD-02 (RustSec/licenças), DoD-03 (residual DNS resolver), DoD-04 (reconciliação da pilha PRs) e DoD-06 (revisão/integracão humana) permanecem abertos. M0012 segue `IN_PROGRESS / NOT_READY_FOR_DONE`; nenhuma CR foi aprovada, nenhum merge ocorreu e `main` não foi alterada.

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


## Reconciliação após CI #1668 e #1670 — 2026-12-26

- CI #1668 / PR #23 / run `51988850828`: jobs Windows x64 e Windows 11 ARM64 host/x64 target SUCCESS; os testes do helper de cleanup para lock transitório e permissão passaram. RustSec/SBOM falhou apenas no audit; quatro SBOMs foram geradas, validadas e publicadas.
- CI #1670 / PR #29 / run `51989459600`: jobs Windows x64 e ARM64 host/x64 target SUCCESS. A suíte `browser_navigation_policy` passou nos dois jobs, incluindo vetores IPv6 especiais/transição e IPv6 públicos. RustSec/SBOM foi o único job vermelho.
- PR #26 avançou para HEAD `c6626b5d5a3589a2a49e63ee3f681e2ffdbc5bde` com cobertura unitária de NotFound idempotente e esgotamento de nove tentativas. Não há execução CI associada ao SHA; a evidência de runtime #1650 pertence a um HEAD anterior. Cleanup físico no novo HEAD segue NOT_VERIFIED.
- R5 permanece bloqueio: advisories sem versão corrigida para `paste` e `ttf-parser`; testar substitutos em branch isolada e validar a migração do stack GPUI antes de qualquer mudança. Sem waiver, allowlist ou redução do audit.
- Nenhuma evidência acima autoriza concluir FR-014 Browser, aceitar CR-0001, ou marcar M0012 DONE. DNS pinning/rebinding, redirects, workers, crash recovery e matriz de SO ainda requerem evidência.