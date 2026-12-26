# HANDOFF M0012 — progresso e revisão Browser — 2026-12-26

**Tipo:** MISSION_INCOMPLETE  
**Missão:** M0012 — Integração externa, navegador e MCP  
**Produto:** Capri 1.0 — desktop Rust + GPUI  
**Repositório:** lmacrifilho-prog/Capri  
**Branch de missão:** mission/M0012-discovery-integration  
**HEAD de base/implementação inspecionado:** e38b119ac9c9248cdc040594e0d8169dd34b9dac  
**Branch desta atualização documental:** docs/M0012-browser-implementation-audit  
**HEAD documental conhecido:** 981922d92c8f5b68309776fd7c10bbafe3e69d2c  
**Main:** 4940282a88f95b113654cf379df26d96cdd484f2 (não alterada).  
**Status:** IN_PROGRESS / NOT_READY_FOR_DONE.

## 1. Estado executivo

M0012 não foi encerrada. Os 7/7 Acceptance Criteria marcados PASS na missão cobrem somente o slice MCP delimitado: registry, Streamable HTTP discovery, inventário/revisão, revogação e guard no ToolDispatcher. Eles não significam que FR-014 Browser foi completado, nem que os gates do Definition of Done foram fechados.

A implementação Browser foi parcialmente codificada no HEAD M0012: port Application, abertura explícita na UI, adapter Windows WebView2, perfil privado com ACL e algumas restrições de navegação/capabilities. Foi feita uma revisão estática e corrigidos os registros que diziam que não havia código Browser. A implementação não está validada end-to-end, e o risco de DNS rebinding para sub-recursos permanece porque a política não resolve DNS nem fixa IP ao socket.

## 2. Branches e PRs verificadas

| PR | Branch / destino | HEAD | Estado | Escopo |
|---|---|---|---|---|
| #22 | mission/M0012-capability-negotiation → branch de missão anterior | e38b119ac9c9248cdc040594e0d8169dd34b9dac | Draft/open | Incremento central M0012; MCP e parte do código Browser |
| #23 | fix/M0012-webview2-package-hash → mission/M0012-discovery-integration | 8f8e3a524a1a65837e7071d89f7ff049c0308320 | Draft/open, mergeable na última consulta | Fallback seguro para SHA-512 do pacote WebView2 via metadados NuGet oficiais; filtro CI fix/** |
| #24 | test/M0012-browser-ui-explicit-launch → mission/M0012-discovery-integration | 095816de4d75b16507a04e83c3e935bd91841bc1 | Draft/open, mergeable na última consulta | Teste GPUI Windows que valida clique explícito/port, sem rede e sem instanciar WebView2 real |
| #25 | branch documental docs/M0012-browser-implementation-audit | consultar a branch antes de escrever | ainda não criada | esta revisão estática, correções de estado e handoff |

Nenhuma PR foi mesclada ou fechada. Nenhuma foi convertida de Draft para Ready. Não houve force-push. Main permanece inalterada.

**Cuidado de pilha:** #24 foi rebaseada via alteração do destino para mission/M0012-discovery-integration e contém incremento de código do loader e do teste UI. #23 também é Draft contra a mesma base. Antes de qualquer integração futura, comparar os diffs completos, commits e merge-bases para evitar duplicação ou perda do commit/CI filter. Não mesclar sem autorização humana.

## 3. CI e testes conhecidos

### PR #23 — CI #1634 / run 51937057660
URL: https://github.com/lmacrifilho-prog/Capri/actions/runs/51937057660

- HEAD validado: 8f8e3a524a1a65837e7071d89f7ff049c0308320.
- Job RustSec/SBOM terminou FAIL. As quatro SBOMs CycloneDX 1.6 foram geradas e validadas: desktop 468 componentes, domain 58, application 59, infrastructure 153. Artifact 17908540288, SHA-256 d0a907e96fe924e89e89f2507bfa29b110c611bc5ba749d444eacbe0fb30e2e4.
- cargo audit --file Cargo.lock --deny warnings encontrou RUSTSEC-2024-0436 (paste 1.0.15, unmaintained) e RUSTSEC-2026-0192 (ttf-parser 0.25.1, unmaintained). A saída atual do advisory declara “No fixed upgrade is available!” para ambos. O gate continua intacto.
- Na última consulta, jobs Windows x64 e Windows 11 ARM64/target x64 ainda estavam in_progress; consultar estado/logs atualizados.
- O fallback de metadata/hash, PE architecture e Authenticode passou naquele job x64, mas o smoke foi abortado pelo wrapper. O run #1638 deve revalidar o caminho completo depois da correção.

### PR #24 — CI #1636 e #1637
- #1636 / run 51937166538 falhou nos dois jobs Windows antes de compilar/executar testes, porque cargo fmt --all -- --check encontrou diferenças no teste novo. Foi aplicado o diff exigido pelo rustfmt.
- #1637 / run 51937298104, HEAD 095816de4d75b16507a04e83c3e935bd91841bc1: na última consulta, jobs Windows x64, GUI Windows 11 ARM64/target x64 e RustSec/SBOM estavam in_progress. Consultar agora; não alegar PASS até conclusão.
- O teste novo usa um recording port e verifica: render do workspace não chama o port; vazio e whitespace/tab não chamam; clique explícito com URL HTTPS aparada faz uma chamada; UI apresenta feedback e limpa o editor. Não testa rede, WebView2 real, DNS ou lifecycle de janela.

### Histórico anterior
- CI #1594: Windows x64 e GUI SUCCESS; supply-chain FAIL.
- 7/7 AC-M0012 PASS dentro do slice MCP após CI #1577; não expande esse PASS ao Browser.
- R5 continua OPEN — AUDIT BLOCKED; nenhuma advisory ignore/waiver foi criada.

## 4. Revisão Browser — fatos estáticos

Relatório detalhado: 07_STATE/EVIDENCE/M0012/BROWSER-IMPLEMENTATION-REVIEW-2026-12-26.md.

Componentes inspecionados:
- crates/capri-application/src/browser.rs: BrowserLaunchPort e BrowserLaunchService; rejeita entrada vazia e delega intenção explícita.
- apps/capri-desktop/src/lib.rs: workspace Browser; abre por clique/Enter, não na renderização.
- apps/capri-desktop/src/main.rs: compõe WebView2BrowserAdapter no Windows.
- crates/capri-infrastructure/src/browser_webview.rs: nova janela WebView2 em thread separada, pasta de dados própria, private mode, SSO/extensões desabilitados, web messages/host objects/DevTools/autofill/password autosave/context menus/dialogs/external drop bloqueados, popups/downloads/permissões negados.
- crates/capri-infrastructure/src/windows_provider_profile_storage.rs: cria LocalAppData/Capri/BrowserProfiles/Session-* com DACL privada aplicada atomicamente e audita ACL.
- crates/capri-infrastructure/src/browser_navigation_policy.rs: exige HTTPS, nega userinfo e destino local/privado/reservado, permite nova origem top-level somente com gesto do usuário e nega redirects cross-origin.

Limites obrigatórios:
- permits_web_resource_url não resolve DNS, não valida todos os IPs e não fixa IP ao socket: DNS rebinding de sub-recurso permanece aberto.
- Smoke atual da CI valida somente a janela principal Capri e rotas; não encontra/captura/fecha a janela WebView2 “Capri — Navegador isolado”.
- Sem evidência end-to-end de WebView2 runtime disponível em Windows runners/Windows 10 22H2, sessão real, navegação, shutdown, cleanup e ACL após encerramento.
- O adapter cria uma thread e descarta o join handle. Se diretório permanecer bloqueado após a sessão, é mantido ACL-protected e reportado; lifecycle automatizado ainda é necessário.
- Downloads e permissões são negados, não há implementação segura de upload/download/auth/cookies. Browser pessoal não pode ser usado.
- Não promover Browser para PASS a partir de inspeção estática ou do teste com recorder.

## 5. Riscos e decisões abertas

- R5 — supply chain: audit global bloqueado por dois advisories unmaintained; SBOM PASS, revisão de licenças ainda pendente (25 metadados transitivos não-SPDX e 4 crates próprias sem license). Não corrigir com allowlist, ignore, downgrade de --deny warnings ou falsa classificação de licença.
- R2/R8 — DNS/runtime: resolver do SO bloqueante e não cancelável à força; timeout 5s, uma vaga global e bounded shutdown apenas limitam impacto, mas não provam cancelamento.
- R6 — Browser: agora descrito corretamente como implementação parcial / não runtime-verified; DNS rebinding de sub-recurso permanece.
- CR-0001: DRAFT — AWAITING HUMAN DECISION; propõe transferir Browser a uma missão futura mantendo FR-014 Must. Não aprovar, rejeitar ou alterar baseline sem decisão explícita.
- B-008: GATED. Nenhum tools/call, resources/read, OAuth/bearer, STDIO/child process, sessões pessoais, cookies pessoais ou grants Sensitive/Destructive.

## 6. Arquivos documentais atualizados nesta sessão

Na branch docs/M0012-browser-implementation-audit:
- Criado 07_STATE/EVIDENCE/M0012/BROWSER-IMPLEMENTATION-REVIEW-2026-12-26.md.
- Atualizado 07_STATE/EVIDENCE/M0012/CLOSEOUT-READINESS-2026-12-25.md para distinguir código parcial de entrega validada.
- Atualizado 07_STATE/CHANGE_REQUESTS/CR-0001-DEFER-BROWSER-SLICE.md sem aprovar decisão.
- Atualizado cabeçalho e adicionado seção à 05_MISSIONS/M0012_INTEGRACAO_EXTERNA_E_NAVEGADOR_MCP.md.
- Acrescentado snapshot de risco em 07_STATE/RISK_REGISTER.md.
- Prependido snapshot de 2026-12-26 a 07_STATE/CURRENT_CONTEXT.md, PROJECT_STATE.md e MISSION_BOARD.md.
- Este handoff e 09_PROMPTS/NEXT_SESSION_PROMPT.md são os artefatos finais desta transferência.
- A branch documental foi criada a partir do HEAD e38b119; não modificar a branch de missão diretamente. A CI/PR documental deve ser inspecionada depois da abertura.

## 7. Próximas ações exatas

1. Consultar PR #23, PR #24, branches e CI #1634/#1637 no GitHub antes de qualquer escrita; confirmar HEADs e status atuais.
2. Abrir os logs completos dos jobs Windows que terminarem. No #1634, verificar se o fallback NuGet aparece e a assinatura/arquitetura passa. Se não funcionar, corrigir somente por feed oficial e verificações criptográficas completas.
3. No #1637, verificar Rustfmt, Clippy, build e execução do teste browser_launch_requires_explicit_click_and_delegates_typed_https_url; corrigir falhas reais e disparar CI nova.
4. Inspecionar status da auditoria R5; se os advisories permanecerem, manter gate aberto e investigar a cadeia transitiva/upstream de ttf-parser; não adicionar ignores.
5. Implementar planejamento do smoke real da janela WebView2 em novo incremento isolado após o teste UI passar. Abrir janela separada, validar título/HWND e captura, executar somente URL fixture pública, fechar a janela, verificar cleanup/ACL e garantir que a sessão não persista.
6. Projetar mitigação DNS robusta para top-level e sub-recursos com validação de todas respostas DNS e pinning ao socket; criar testes de rebinding/redirect. Não tratar a allowlist de URLs como DNS protection.
7. Reconciliar a pilha de PRs e documentar merge-base/diff; sem merge/ready/close ou mudança de main sem aprovação.
8. Revalidar documentos e CI no último HEAD integrado antes de qualquer decisão de encerramento.

## 8. Regras operacionais

- Ler AGENTS.md, AI_RULES.md, QUICK_REFERENCE.md, CURRENT_CONTEXT.md, PROJECT_STATE.md, MISSION_BOARD.md, RISK_REGISTER.md, BACKLOG.md, DECISION_REGISTER.md, 01_GOVERNANCE/DECISION_LOG.md, missão M0012 e governança antes de iniciar.
- Antes de cada write: reler branch HEAD, arquivo, PR base/head e alterações de outros agentes. Usar SHA atual como lease; nunca force-push.
- Preservar mudanças de outros agentes; não sobrescrever commits desconhecidos.
- Não merge/fechar PR, converter Draft para Ready, alterar main, publicar release, aprovar CR ou aceitar risco sem autorização humana específica.
- Uma missão por vez. Esta é retomada M0012; não iniciar missão futura.
- Nunca transformar NOT_VERIFIED em PASS por inspeção, compilação parcial ou status mergeable=true.
- Ao terminar a próxima sessão, atualizar Project State, Mission Board, Current Context, Risk Register, backlog se aplicável, novo handoff e NEXT_SESSION_PROMPT integral.

**Primeiro passo do próximo chat:** consultar novamente o estado remoto e os logs dos workflows #1634 e #1637 nos HEADs indicados, reconciliar os resultados com este snapshot e só então escolher a próxima alteração.


## Revalidação CI e correção do wrapper PowerShell — 2026-12-26

- Runs antigos #1634 (PR #23) e #1637 (PR #24) foram concluídos/cancelados após atualização de commit. Em #1634, o fallback NuGet comprovou SHA-512 e preparou WebView2Loader.dll x64 com SHA-256 DD047A017443D2464760E48A135908E95A87D4B2A08E12E2B60CE54D94596044. A falha imediata era o wrapper ler LASTEXITCODE após invocar um .ps1, reutilizando código nativo anterior, apesar da invocação ter terminado com PASS.
- Corrigido nos branches #23 e #24: o workflow captura $? imediatamente após a invocação do prepare-webview2-loader.ps1 e testa o booleano capturado, sem remover verificações internas do script.
- Novas execuções no HEAD atualizado: #1638 / run 51937937750 para PR #23 (head 228b95695a488d9967de312311a25ff2c0ecb857) e #1639 / run 51937944787 para PR #24 (head 9efd54f0894ac02df2aa7d3dd668941467f18a8f). As duas estavam in_progress na última consulta.
- #1634 e #1637 tiveram RustSec/SBOM FAIL por RUSTSEC-2024-0436 e RUSTSEC-2026-0192; SBOMs foram geradas nos dois. #1638/#1639 precisam provar novamente jobs Windows e manter R5 aberto enquanto audit negar.


## Atualização operacional — PRs #23–#26 e CI #1638/#1643/#1644 — 2026-12-26

Estado remoto confirmado:
- PR #23 Draft/open, HEAD 228b95695a488d9967de312311a25ff2c0ecb857, base mission/M0012-discovery-integration. O fallback NuGet teve sucesso no job GUI x64; o wrapper PowerShell foi corrigido para capturar $? imediatamente. Run #1638 / 51937937750 segue em andamento, com audit R5 já falhando pelos advisories e jobs Windows ainda ativos.
- PR #24 Draft/open, HEAD f6964aefed04d463d886ea8eee9d889bf595e509, base mission/M0012-discovery-integration. O teste GPUI agora rola o content_scroll até o final e exige que o painel Browser esteja montado antes de clicar. Run #1644 / 51939185954 segue em andamento; consultar jobs Windows e logs após conclusão.
- PR #25 Draft/open, HEAD anterior 8cee03fdc8d89ce4621150aa65f37d15bca51932 quando consultada; a branch foi atualizada em seguida com mais estado das PRs/runtime smoke. Consultar HEAD atual.
- PR #26 Draft/open, HEAD b19195f0dbb73da4ed48fce91b698b3f67dfc57b, base fix/M0012-webview2-package-hash. Introduz feature CI-only para iniciar uma janela WebView2 isolada, localizar o HWND por PID/título, capturar a janela separada, fechar sem terminar a janela principal e validar cleanup ou DACL restrita do perfil. Run #1643 / 51938790851 segue em andamento; RustSec/SBOM já falhou, mas jobs Windows ainda estavam ativos.
- A branch main continua 4940282a88f95b113654cf379df26d96cdd484f2; nenhuma PR foi mesclada ou marcada Ready.

A execução #1640 da PR #24 foi substituída durante o teste pelo commit de viewport; não usar sua falha de upload de artifact como resultado funcional. Os logs ativos dos jobs não estavam disponíveis para leitura (BlobNotFound enquanto executando); consultar novamente após término. Não aguardar em silêncio: continuar inspeção/correção em branches que não conflitem com os agentes.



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


## Handoff revisado — resultados finais #1668/#1670 e HEAD #26 — 2026-12-26

### Evidências concluídas
- PR #23 / CI #1668 / run `51988850828`: Windows x64 + Windows 11 ARM64 host/x64 target SUCCESS. O job GUI executou e aprovou `does_not_retry_permission_errors` e `retries_transient_sharing_violations_until_profile_is_removed`. RustSec/SBOM: audit FAIL; SBOMs completas e publicadas.
- PR #29 / CI #1670 / run `51989459600`: Windows x64 + Windows 11 ARM64 host/x64 target SUCCESS. Ambos executaram os testes da policy IPv6, todos PASS. RustSec/SBOM é o único job em failure.

### Estado não verificado
- PR #26 HEAD `c6626b5d5a3589a2a49e63ee3f681e2ffdbc5bde`: adicionados testes de NotFound idempotente e retry limitado a nove tentativas para Win32 32/33. Ainda sem CI associada ao SHA. Não declarar esses testes executados; solicitar novo run pelo GitHub Actions/trigger disponível fora da integração atual. CI #1650 prova somente o HEAD anterior; perfil ficou retido e DACL protegida foi validada.
- DNS policy da PR #29 só filtra endereços IP literais; domínio público ainda pode resolver para IP privado ou mudar resposta entre verificação e conexão. É necessária fronteira de rede que controle a conexão efetiva, não somente pre-resolve ou callbacks WebView2.

### Gates ativos
1. R5 RustSec: `paste 1.0.15` e `ttf-parser 0.25.1` sem patched release. Avaliar `pastey`/ `macro_paste` isoladamente; GPUI 0.3.0 requer `ttf-parser ^0.25`, portanto migração para `skrifa` precisa de adaptação de font stack/upstream. Não aplicar waiver/override ad hoc.
2. Browser: DNS rebinding/socket pinning, redirects adversariais, service/shared workers, crash recovery, Windows 10 22H2 e host Windows x64.
3. Governance: FR-014 Must; CR-0001 aguarda decisão; M0012 permanece IN_PROGRESS / NOT_READY_FOR_DONE.

Nenhuma PR foi mesclada. As PRs #23–#29 permanecem Draft/open; main permanece `4940282a88f95b113654cf379df26d96cdd484f2`.

## Handoff incremental — PR #26 alinhada e CI #1673 — 2026-12-26

- PR #26 HEAD `7beddce1045a92380130376fce5897b361d8ac50`; base #23 HEAD `a2432abe8d40a36840a37d5da512141892ced9f0`; `ahead_by=17`, `behind_by=0`, GitHub `mergeable=true`. Sincronização em `f1991bc666c3a7368ba93c13626ea7961b5cda7f` preservou histórico de ambos os lados; rustfmt corrigido em `9f8459e94fa45f555020bca475be543b8880690b`.
- Run #1671 (`52025075462`) cancelada ao avançar branch, mas revelou rustfmt. Run #1672 (`52025228369`) cancelada após outro avanço. Run #1673 (`52025293874`) valida o HEAD atual; jobs x64, ARM64 GUI e RustSec estavam em andamento na última consulta.
- Acompanhar #1673. Nos logs, conferir testes `profile_cleanup_tests::treats_missing_profile_directory_as_success_without_retry` e `caps_transient_lock_retries_at_nine_attempts`; conferir BrowserSession real: URL/título, janela, WM_CLOSE, processo host e perfil removido fisicamente ou DACL protegida. Não confundir fallback DACL com cleanup físico.
- Não presumir source-kind filter da #27 dentro da #26. Proxy Chromium não é boundary de produção: browser flags são instáveis e `proxy-server` é limitado a HTTP/HTTPS; WebResourceRequested deferral é candidato a host relay, ainda sem cobertura de canais não HTTP.


## R5 — direção upstream identificada — 2026-12-26

A versão publicada GPUI 0.3.0 no Capri traz `ttf-parser` direto. A branch atual upstream GPUI (`dae5f99965b8da7f845223060411f6ad9058de72`) já moveu o parser principal para `skrifa 0.50` e usa `resvg/usvg 0.51`; o lock ainda recebe `ttf-parser` do `cosmic-text 0.19.0 -> fontdb 0.23`. A upstream cosmic-text PR [#526](https://github.com/pop-os/cosmic-text/pull/526) foi mergeada em 20-09-2026 e a branch main do cosmic-text já declara fontdb 0.24, que remove ttf-parser. A release publicada cosmic-text 0.19.0 ainda está em fontdb 0.23. Próximo passo seguro: avaliar pin upstream explícito em uma PR isolada, regenerar Cargo.lock via Cargo, executar text-system tests/goldens em Windows/Linux/macOS e auditar árvore completa. Não fazer atualização manual do lock nem aplicar waiver.

Para `paste`, GPUI desativa AVIF, mas a aresta opcional image->ravif->rav1e continua no lock e o audit estrito acusa pacote; precisa de solução upstream para remover essa aresta do lock, não de waiver.

## Último resultado parcial CI #1673 — 2026-12-26 23:37 UTC

Run `52025293874` valida HEAD #26 `7beddce1045a92380130376fce5897b361d8ac50`. Job RustSec/SBOM concluiu FAILURE no `cargo audit --deny warnings`; auditoria do grafo ativo Windows x64 passou e quatro SBOMs CycloneDX foram validadas/publicadas (desktop 468, domain 58, application 59, infrastructure 153; artifact ID `17942556477`). Advisories exatos: RUSTSEC-2024-0436 `paste` e RUSTSEC-2026-0192 `ttf-parser`. Jobs Windows x64 e ARM64 GUI seguem em execução no último snapshot; ainda não marcar testes novos nem cleanup real como PASS.