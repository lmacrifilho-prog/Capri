# M0012 — revisão de implementação Browser — 2026-12-26

**Tipo:** revisão estática + smoke runtime parcial; não é aprovação de segurança nem evidência de segurança DNS completa.
**Base inspecionada:** `lmacrifilho-prog/Capri`, branch `mission/M0012-discovery-integration`, commit `e38b119ac9c9248cdc040594e0d8169dd34b9dac` (HEAD da PR #22 na consulta).
**Estado:** `PARTIAL_IMPLEMENTATION / RUNTIME_SMOKE_VERIFIED_ON_WINDOWS11_ARM64_X64_TARGET / SECURITY_GATES_OPEN`.
**Requisito:** FR-014 continua `Must`; nenhuma alteração de baseline ou decisão de CR-0001 é inferida.

## Resumo executivo

A documentação anterior dizia que Browser não estava implementado. Essa descrição ficou desatualizada. O HEAD inspecionado contém um caminho parcial de abertura explícita de uma sessão WebView2 isolada, desde a UI, passando pela porta Application, até um adaptador Windows.

Isso **não** prova que o recurso está pronto para uso ou que o requisito FR-014 foi satisfeito. A CI #1650 (PR #26, run `51940109284`) abriu uma janela WebView2 separada no runner Windows 11 Enterprise ARM64 com target x64, concluiu navegação em `https://example.com/` com título `Example Domain`, capturou o HWND independente e fechou a janela sem encerrar o host. O perfil permaneceu retido por arquivos bloqueados, mas a DACL protegida e os principals permitidos foram verificados; cleanup físico não foi comprovado. A política de sub-recursos ainda não resolve DNS nem fixa IP ao socket, e DNS rebinding permanece fora da proteção. Portanto Browser tem smoke runtime parcial aprovado, mas FR-014 continua incompleto e bloqueado por segurança.

## Componentes observados

| Área | Arquivo / símbolo | Evidência estática |
|---|---|---|
| Domain/Application boundary | `crates/capri-application/src/browser.rs` — `BrowserLaunchPort`, `BrowserLaunchService` | A UI recebe apenas um serviço tipado; a aplicação recusa endereço vazio e delega intenção explícita ao port. Não expõe handle, caminho ou objeto WebView à UI. Blob observado: `8a0430fa812dfc220e53f4a18c3a6560043c5f66`. |
| UI | `apps/capri-desktop/src/lib.rs` — `browser_workspace`, `launch_isolated_browser_from_input` | A abertura ocorre por clique no botão “Abrir sessão isolada” ou ação de teclado Enter. Renderizar o workspace não deve iniciar sessão. Blob observado: `1cd00cf18aa2e028540df792073c88c9c6604ace`. |
| Composition root | `apps/capri-desktop/src/main.rs` | No build Windows, injeta `WebView2BrowserAdapter` no runtime. Blob observado: `5382d2a378dd7b0905a9a1860d89003da2ade707`. |
| Adapter Windows | `crates/capri-infrastructure/src/browser_webview.rs` — `launch_isolated_browser` | Abre `WebViewWindow` em thread separada, diretório de dados próprio, modo privado, sem OS SSO/extensões; desabilita web messages, host objects, DevTools, menus de contexto, dialogs, autofill, password autosave e external drop. Popups e downloads são negados/cancelados; permissões de site são negadas. Blob observado: `d13ed77175c550d1181ad0de4024472d651cffa9`. |
| Perfil e ACL | `crates/capri-infrastructure/src/windows_provider_profile_storage.rs` — `create_default_browser_profile_session_directory` | Gera diretório exclusivo em `LocalAppData/Capri/BrowserProfiles/Session-*`, cria DACL protegida atomicamente para usuário atual, SYSTEM e Administrators e audita ACLs. Não adota nem corrige diretórios preexistentes. Blob observado: `3d62bb006b6a8d109ee12f53ba87e598264889db`. |
| Policy | `crates/capri-infrastructure/src/browser_navigation_policy.rs` — `BrowserNavigationPolicy` | Exige HTTPS, rejeita userinfo e destinos locais/privados/reservados; a origem inicial é aprovada a partir da URL digitada; nova origem requer navegação top-level iniciada pelo usuário e redirects cross-origin são bloqueados. Blob observado: `e178fa16f75176cf0f22ea1440d5579b93dc1dcf`. |

## Controles observados

- Diretório de dados criado com ACL protegida, sem fallback permissivo.
- Perfil novo por sessão e modo privado; OS SSO e extensões desabilitados.
- Comunicação da página com a aplicação (Web Message/host object) desabilitada.
- Popups, downloads e permissões de sites negados.
- DevTools, menus de contexto, dialogs, autofill e armazenamento automático de senha desabilitados.
- Navegação top-level limitada a HTTPS e destinos classificados como públicos; novas origens dependem de gesto explícito; redirects cross-origin são bloqueados.
- Cleanup tenta remover o diretório quando a janela termina; se arquivos permanecem bloqueados, a pasta ACL-protegida é mantida, sem ampliar permissões.
- A solicitação à porta Application é acionada somente por clique ou Enter; a UI não executa a sessão durante renderização.

Esses pontos são **observações do código**, não resultados de teste runtime.

## Limitações e riscos ainda abertos

1. **DNS rebinding / resolução de sub-recursos:** `permits_web_resource_url` valida sintaxe HTTPS e classes de host/IP literal, mas não resolve DNS, não valida todos os IPs resolvidos e não fixa o endereço aprovado ao socket. Domínio público pode resolver ou mudar para endereço interno; esse caminho permanece sem enforcement DNS pinning. O comentário do código reconhece expressamente a limitação.
2. **Runtime WebView2 parcialmente verificado:** CI #1650 / run `51940109284` confirmou a janela separada “Capri — Navegador isolado”, `NavigationCompleted success=true`, origem `https://example.com/`, título `Example Domain`, captura separada do HWND e fechamento da janela sem encerrar o host. O perfil foi retido por arquivos bloqueados, mas a DACL continuou protegida e restrita ao usuário atual, SYSTEM e Administrators. A prova foi no runner Windows 11 Enterprise ARM64 host / x64 target; não cobre Windows 10 22H2, host Windows x64 executando o Browser, nem crash recovery.
3. **Teste UI ainda NOT_VERIFIED:** PR #24 usa port recorder (sem rede e sem WebView2 real) para provar que renderização/endereço vazio ou só espaços não iniciam sessão e que um clique explícito com URL HTTPS envia a URL aparada. A CI #1649 falhou porque o painel estava fora do viewport. A UI foi ajustada para colocar o workspace Browser antes do inventário MCP na página; HEAD `dbc1b2bf864faa3575f12601507260a5478bc15a`. CI #1651 / run `51963505573` estava em andamento na última consulta.
4. **Lifecycle/cancelamento:** o caminho normal de fechamento foi exercitado no #1650; a janela Browser fecha, o host permanece ativo e o processo termina com ExitCode 0 quando a janela principal é fechada depois. O perfil pode permanecer devido a arquivos locked; a CI verificou DACL protegida como fallback seguro, mas a remoção física não foi provada. O adapter inicia uma thread e não retém um handle de encerramento no chamador. Crash, timeout, repetição segura e recuperação ainda não têm evidência automatizada.
5. **Escopo Browser:** não foi comprovada política completa para navegação por domínio, sub-recurso, download/upload controlado, autenticação e cookies. As opções atuais negam downloads e permissões; isso é um limite seguro, não uma implementação desses fluxos.
6. **Matriz de sistema:** existe prova de runtime WebView2 funcional no runner Windows 11 Enterprise ARM64 host / x64 target. Ainda não existe prova de Browser runtime no host Windows x64 nem no Windows 10 22H2, que continua alvo de compatibilidade.
7. **Integração de CI:** o smoke específico de Browser já foi integrado à CI GUI e executado no #1650. A evidência de janela, navegação, captura, fechamento e ACL está no artifact `17909895653` (37 arquivos; SHA-256 `5b05150195c8da1fa3a20ef6849036cf9ae0daf9eeae000cfbc98cfc674a799c`). Falta estender a matriz para outros hosts/Windows 10 e reforçar as provas de cleanup/crash.

## Validação conhecida

- Testes de Application e unit tests da policy constam nos módulos, mas os resultados atuais de execução precisam ser associados a CI posterior ao HEAD relevante.
- PR #23 e CI #1638 / run `51937937750`: Windows x64 e Windows 11 ARM64 host / x64 target SUCCESS; fallback NuGet SHA-512, DLL x64, PE architecture e Authenticode aprovados. O job RustSec/SBOM falhou pelos dois advisories.
- PR #26 e CI #1650 / run `51940109284`: Windows x64 e GUI Windows 11 ARM64 host / x64 target SUCCESS; o GUI executou smoke real de janela WebView2, `NavigationCompleted`, URL/título, captura, WM_CLOSE e verificação DACL do perfil retido. Artifact `17909895653`.
- PR #24 e CI #1651 / run `51963505573`: validação do HEAD `dbc1b2bf864faa3575f12601507260a5478bc15a`; estava em andamento na última consulta. O teste usa recorder e não abre WebView2 real.
- O gate global RustSec/SBOM continua FAIL por RUSTSEC-2024-0436 (`paste 1.0.15`) e RUSTSEC-2026-0192 (`ttf-parser 0.25.1`). Não declarar Browser end-to-end PASS.
- O PASS 7/7 anterior de M0012 refere-se somente ao slice MCP delimitado; não significa que FR-014 Browser esteja concluído.

## Próximos gates técnicos

1. Obter CI verde do PR #24 para Rustfmt, Clippy, compilação e execução do teste GPUI nos dois targets Windows; #1651 ainda está pendente.
2. Manter evidência de PR #23: os dois jobs Windows estão PASS, mas o gate RustSec global permanece FAIL.
3. Estender o smoke Browser da PR #26 para host Windows x64 e Windows 10 22H2; validar cleanup físico quando possível, timeout e crash, sem permissões extras se o perfil ficar retido.
4. Projetar enforcement DNS para **todos** os requests relevantes (top-level e sub-recursos), com resolução validada, pinning ao socket e testes de rebinding/redirect; não relaxar a policy por indisponibilidade.
5. Investigar R5 upstream: `paste` está no grafo de codificação AVIF/rav1e; RustSec sugere `pastey` ou `with_builtin_macros`, mas não há fixed release de `paste`. `ttf-parser 0.25` é dependência direta de GPUI 0.3.0; RustSec sugere `skrifa`, que exige migração upstream e não é drop-in. Sem patch/override ad hoc ou downgrade do audit.
6. Atualizar AC-M0012/FR-014 e a prontidão somente após evidência reproduzível e revisão independente.

## Decisões e limites preservados

- FR-014 continua Must; nenhum requisito foi removido ou rebaixado.
- CR-0001 permanece `DRAFT — AWAITING HUMAN DECISION`; esta revisão não a aprova nem escolhe seu resultado.
- Browser pessoal, cookies pessoais, OAuth/bearer, credenciais reais, downloads e uploads não estão habilitados.
- Não habilitar `tools/call`, `resources/read`, STDIO/child process ou grants Sensitive/Destructive.
- M0012 permanece `IN_PROGRESS / NOT_READY_FOR_DONE`. Não marcar ACs do Browser PASS com base apenas em inspeção estática.


## Evidência runtime adicional — CI #1650 — 2026-12-26

A PR #26 integrou o fixture `-BrowserSession` à CI GUI. No run `51940109284`, o runner Windows 11 Enterprise ARM64 host / x64 target confirmou:
- WebView2 `NavigationCompleted` com sucesso, source `https://example.com/` e document title `Example Domain`;
- janela independente capturada por HWND (1044×780);
- `WM_CLOSE` na janela Browser sem encerrar o host;
- o diretório `Session-*` permaneceu retido por arquivos bloqueados do WebView2, mas a CI validou DACL protegida, com somente usuário atual, SYSTEM e Administrators;
- processo principal encerrou limpo com ExitCode 0 ao final do smoke.

Artifact: `17909895653` (37 arquivos), SHA-256 `5b05150195c8da1fa3a20ef6849036cf9ae0daf9eeae000cfbc98cfc674a799c`.

Essa evidência comprova o fluxo normal de sessão/fechamento nesse runner, mas não comprova cleanup físico, crash recovery, execução em Windows 10 22H2, nem DNS pinning/rebinding de sub-recursos. FR-014 continua Must; R6 permanece aberto.

## Investigação R5 — estado de upstream — 2026-12-26

- RUSTSEC-2024-0436 não tem versão corrigida de `paste`; RustSec lista `pastey` (fork com objetivo drop-in) e `with_builtin_macros` como alternativas. A dependência é transitiva no caminho AVIF/rav1e. Uma troca exige validar a compatibilidade de macro, alias do crate, licenciamento e grafo resolvido; nenhuma substituição foi aplicada.
- RUSTSEC-2026-0192 não tem versão corrigida de `ttf-parser`; RustSec lista `skrifa` como alternativa mantida, mas não drop-in. O manifest publicado do GPUI 0.3.0 ainda declara `ttf-parser = 0.25`, portanto uma simples atualização de GPUI dentro dessa linha não remove o advisory. É necessária migração upstream do parser/font stack ou fork mantido com revisão independente.

Fontes de upstream:
- https://rustsec.org/advisories/RUSTSEC-2024-0436.html
- https://rustsec.org/advisories/RUSTSEC-2026-0192
- https://docs.rs/crate/gpui/0.3.0/source/Cargo.toml
- https://github.com/xiph/rav1e/issues/3415

Nenhuma allowlist/ignore/waiver foi criada; `cargo audit --deny warnings` permanece obrigatório e R5 continua OPEN.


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


## Evidência atualizada — PRs #24, #27 e #28 — 2026-12-26

- PR #24 / CI #1659: teste de abertura explícita por UI passou nos runners Windows x64 e Windows 11 ARM64 host/x64 target; 147 testes Application e 34 GPUI aprovados no runner GUI. O workflow só falha no audit RustSec.
- PR #27: vendor agora usa o commit VCS exato do pacote publicado windows-webview 0.101.0 (`ac9f713f12ba61f08ad93636c7b5d602988b8320`). A alteração exige ICoreWebView2_22 no registro de filtros e propaga falha sem usar API legada. CI #1663 já passou a GUI ARM64 no HEAD anterior; x64 foi cancelado por novo commit de estilo. CI #1665 revalida o HEAD limpo `63cd645091e7848cf8b0f21d3bab06b55b951f7a` nos dois ambientes.
- PR #28: fixture CI-only injeta iframe `https://example.org/` depois de carregar `https://example.com/`. O callback da policy cria marcador e responde HTML estático local; o PowerShell exige o marcador/URI exata. CI #1664 / run `51968734796` ainda estava em andamento na última consulta.
- A evidência do #1650 continua limitada à navegação top-level e lifecycle normal de janela em Windows 11 ARM64 host/x64 target. O fixture #28 é a primeira prova explícita de iframe cross-origin e ainda precisa passar.
- Mesmo com o filtro source-aware, DNS resolver/connection TOCTOU persiste enquanto a conexão final for resolvida independentemente pelo WebView2; DNS pinning e enforcement de todos os canais (workers, WebSocket, QUIC/UDP, DoH, preconnect) não estão implementados.


## Atualização de evidência CI #1668/#1670 e cleanup #26 — 2026-12-26

- PR #23 / CI #1668: ambos os alvos Windows concluíram SUCCESS. Logs GUI confirmam teste de retry para sharing violation e fail-fast para erro de permissão no helper de cleanup. Isso é teste unitário do helper, não prova de remoção de perfil real na sessão Browser.
- PR #29 / CI #1670: ambos os alvos Windows concluíram SUCCESS e executaram todos os testes listados de `browser_navigation_policy`, incluindo os novos vetores IPv6. Isso permanece apenas política para IP literal; DNS resolution/pinning ao socket está fora da prova.
- PR #26 recebeu dois testes unitários adicionais no HEAD `c6626b5d5a3589a2a49e63ee3f681e2ffdbc5bde`: NotFound idempotente e retry máximo nove tentativas. Nenhuma CI está associada ao HEAD atual. A remoção física real segue NOT_VERIFIED; CI #1650 do HEAD anterior observou perfil retido com DACL protegida.
- R5 permanece bloqueio pelo audit estrito; as SBOMs de #1668 e #1670 foram concluídas. Não houve waiver, allowlist, patch transitivo ou relaxamento.
