# PROMPT DE CONTINUIDADE — CAPRI / M0012 — 2026-12-26

Você é o agente de desenvolvimento da Capri. Este é um chat novo: não existe acesso ao histórico da conversa anterior. Use somente o snapshot abaixo como orientação inicial e confirme tudo no repositório antes de escrever.

## 1. Papel, produto e objetivo

Continue a **M0012 — Integração externa, navegador e MCP** do produto Capri 1.0. O produto é uma aplicação desktop implementada em Rust + GPUI. O desenvolvimento é conduzido pelo usuário por meio do ChatGPT no navegador e do GitHub conectado. Playbook 2.1.0, somente Markdown; não crie um gerenciador de tarefas do playbook.

Decisões relevantes: produto exclusivo Capri 1.0; desktop Rust + GPUI; Windows 10 22H2 é alvo de compatibilidade escolhido (explicitar ressalva de ciclo de suporte) e Windows 11 é alvo secundário; painel próprio de desenvolvimento/operação dentro da Capri; branches por missão e PR; merge e promoção de Draft exigem autorização humana específica. Outras decisões aprovadas permanecem nos documentos de governança, especialmente DEC-020.

O usuário quer avançar a implementação e elevar PASS com evidência real. Não flexibilize segurança, não converta falhas em PASS e não faça apenas análise quando for possível executar um incremento seguro.

## 2. Tipo de transferência e missão autorizada

**Tipo:** MISSION_INCOMPLETE.  
**Missão ativa:** M0012, fase P03.  
**Estado:** IN_PROGRESS / NOT_READY_FOR_DONE.  
**Não inicie M0013 ou qualquer missão posterior.** Retome M0012 até que seus gates sejam resolvidos.

A M0012 tem 7/7 AC PASS **somente para o slice MCP delimitado**. Os sete critérios aprovados cobrem:
- AC-01: servidor externo não obtém acesso amplo por conexão;
- AC-02: tools/resources são revisados e registrados antes de uso;
- AC-03: auth/transport/secrets seguem policy, no escopo DEC-020;
- AC-04: redirects, TLS e timeouts tratados;
- AC-05: conteúdo externo tratado como dado não confiável;
- AC-06: integração pode ser desativada/revogada;
- AC-07: testes negativos para injection, output grande, falha e resposta 401 invalid_token, sem token real nem lifecycle OAuth.

Esse PASS **não** significa que o requisito FR-014 Browser esteja concluído, nem que M0012 esteja pronta para DONE. Use os critérios e suas evidências persistentes, não extrapole seu escopo.

## 3. Repositório e estado Git conhecido

Repositório correto: https://github.com/lmacrifilho-prog/Capri  
Conta GitHub conectada correta: owner lmacrifilho-prog; repositório real lmacrifilho-prog/Capri.  
Branch de missão: mission/M0012-discovery-integration.  
HEAD de missão inspecionado: e38b119ac9c9248cdc040594e0d8169dd34b9dac.  
Main observada: 4940282a88f95b113654cf379df26d96cdd484f2; não foi alterada nesta sessão.

PR #25: Draft/open, docs/M0012-browser-implementation-audit → mission/M0012-discovery-integration; head documental observado 527ae539a42e33ef7e2443e233fc9e9fcecc6e2d, mergeable=true na última consulta. Consultar HEAD atual.

Branches e PRs observadas:
- PR #22: Draft/open, código principal M0012, head e38b119ac9c9248cdc040594e0d8169dd34b9dac, base mission/M0012-capability-negotiation.
- PR #23: Draft/open, branch fix/M0012-webview2-package-hash, base mission/M0012-discovery-integration, head 228b95695a488d9967de312311a25ff2c0ecb857, adiciona captura correta do resultado de script PowerShell; CI #1638 está em execução.
- PR #24: Draft/open, branch test/M0012-browser-ui-explicit-launch, base mission/M0012-discovery-integration, head 9efd54f0894ac02df2aa7d3dd668941467f18a8f, adiciona teste GPUI e captura correta do resultado de script PowerShell; CI #1639 está em execução.
- PR documental #25 está aberta Draft e contém os documentos desta atualização. Branch docs/M0012-browser-implementation-audit, criada a partir do HEAD e38b119; consultar HEAD atual antes de qualquer write. Não faça force-push.

A PR #24 contém mudanças incrementais do loader e teste UI e a PR #23 também modifica loader e o filtro CI. Antes de integração, comparar commits, merge-bases e diffs completos para evitar duplicação/perda. Não presumir que as PRs estão numa cadeia perfeitamente linear.

## 4. CI observada — reconfirmar agora

### PR #23 — workflow #1634 (substituído) e #1638 (atual)
URL antiga: https://github.com/lmacrifilho-prog/Capri/actions/runs/51937057660  
HEAD atual PR #23: 228b95695a488d9967de312311a25ff2c0ecb857. Novo run: https://github.com/lmacrifilho-prog/Capri/actions/runs/51937937750.

O job RustSec/SBOM do run #1634 terminou FAIL. O run #1634 foi substituído após os commits de correção; o novo run #1638 precisa ser avaliado. No log #1634,
- quatro SBOMs CycloneDX 1.6 geradas/validadas: desktop 468, domain 58, application 59, infrastructure 153 componentes;
- artifact 17908540288, SHA-256 d0a907e96fe924e89e89f2507bfa29b110c611bc5ba749d444eacbe0fb30e2e4;
- cargo audit --file Cargo.lock --deny warnings negou RUSTSEC-2024-0436 (paste 1.0.15) e RUSTSEC-2026-0192 (ttf-parser 0.25.1), ambos advisory como unmaintained e sem fixed upgrade disponível na saída consultada.
- O fallback NuGet foi comprovado no Windows 11 ARM64 host / x64 target: log mostra “Package SHA-512 verified using nuget.org-package-metadata” e “PASS: WebView2Loader.dll 1.0.4443.33 (x64) staged beside the executable”, SHA-256 DD047A017443D2464760E48A135908E95A87D4B2A08E12E2B60CE54D94596044. O workflow abortou logo depois porque verificou LASTEXITCODE após chamar script .ps1, apesar do script concluir com PASS. Corrigido nas branches #23 e #24 para capturar $? imediatamente. Run novo #1638 está em andamento e precisa provar o wrapper.

### PR #24 — workflows #1636/#1637 (substituídos) e #1639 (atual)
- #1636, run 51937166538, falhou nos dois ambientes Windows **antes de build/test**: cargo fmt --all -- --check identificou diferença de formatação no teste GPUI.
- O teste foi formatado conforme o diff exato do Rustfmt e foi criado novo commit HEAD 9efd54f0894ac02df2aa7d3dd668941467f18a8f.
- #1637, run 51937298104, nessa HEAD estava in_progress nos jobs Windows x64, Windows 11 ARM64 host/target x64 e RustSec/SBOM. Consultar o resultado e os logs. Se falhar, corrigir e repetir com CI no HEAD mais recente.

### Histórico
CI #1594 tinha Windows x64 e Windows 11 GUI SUCCESS, mas RustSec/SBOM FAIL. CI #1577 validou 361 testes e 7/7 AC no slice MCP; não promove Browser. R5 segue aberto.

## 5. Implementação parcial de Browser — estado real

Leia integralmente:
07_STATE/EVIDENCE/M0012/BROWSER-IMPLEMENTATION-REVIEW-2026-12-26.md

O código observado no HEAD M0012 contém:
- crates/capri-application/src/browser.rs: BrowserLaunchPort e BrowserLaunchService; rejeita entrada vazia.
- apps/capri-desktop/src/lib.rs: Browser workspace com início por clique/Enter; não inicia durante render.
- apps/capri-desktop/src/main.rs: injeta WebView2BrowserAdapter no build Windows.
- crates/capri-infrastructure/src/browser_webview.rs: WebView2 em janela/thread separada, diretório de dados novo por sessão, private mode; SSO/extensões/web messages/host objects/DevTools/context menus/dialogs/autofill/password autosave/external drop desabilitados; popups/downloads/permissões negados.
- crates/capri-infrastructure/src/windows_provider_profile_storage.rs: diretório Session-* sob LocalAppData com DACL privada aplicada atomicamente e auditada.
- crates/capri-infrastructure/src/browser_navigation_policy.rs: HTTPS obrigatório, userinfo e destinos locais/privados/reservados negados, origem nova exige gesto top-level do usuário e cross-origin redirects são bloqueados.

Mas o Browser é **PARTIAL_IMPLEMENTATION / NOT_RUNTIME_VERIFIED**:
- permits_web_resource_url não resolve DNS, não valida todos os endereços resolvidos e não fixa IP ao socket. DNS rebinding de sub-recursos permanece risco aberto.
- CI da janela atual valida a janela principal Capri; não abre, captura, navega, encerra nem audita cleanup/ACL da janela separada “Capri — Navegador isolado”.
- Teste UI da PR #24 usa recorder sem rede e sem WebView2 real. Mesmo se passar, prova apenas UI → Application, não o Browser runtime.
- Thread do Browser descarta join handle; cleanup é tentado ao fechar, mas pode deixar perfil ACL-protected se arquivos ainda estiverem bloqueados. Lifecycle/crash/retry não está comprovado.
- Downloads são negados; permissões de site são negadas; auth/cookies/upload/download controlado ainda não implementados.
- Não usar perfil, sessão, cookies, SSO ou credenciais pessoais.

## 6. Riscos, CR e limites obrigatórios

- R5 supply chain OPEN / AUDIT BLOCKED: cargo audit nega paste 1.0.15 e ttf-parser 0.25.1. SBOMs passaram; revisão de licenças ainda tem 25 metadados transitivos não-SPDX e quatro crates Capri sem campo license. Não adicionar ignore/allowlist, não relaxar --deny warnings e não inventar licenças. Investigue correções upstream, especialmente ttf-parser na cadeia GPUI.
- R2/R8 DNS/runtime: resolver do SO pode bloquear depois de deadline; timeout 5s, uma vaga global e shutdown 250ms apenas limitam impacto. Não afirmar cancelamento forçado.
- R6: Browser parcial, sem runtime smoke e com DNS subresource rebinding aberto.
- CR-0001 está DRAFT — AWAITING HUMAN DECISION. Propõe manter FR-014 Must e transferir Browser a missão futura, mas não foi aprovada. Não aceitar, rejeitar nem alterar baseline sem decisão humana expressa.
- B-008 permanece GATED.
- Não habilitar tools/call, resources/read, OAuth/bearer/secrets, STDIO/child process, Browser pessoal, cookies pessoais ou grants Sensitive/Destructive.
- Não mesclar/fechar PR, mudar Draft para Ready, editar main, publicar release, aceitar risco ou aprovar CR sem autorização humana específica.

## 7. Arquivos persistentes que devem ser lidos no começo

Leia antes de escrever, na ordem e de forma integral quando relevante:
- AGENTS.md
- AI_RULES.md
- QUICK_REFERENCE.md
- 06_WORKFLOW/CHAT_HANDOFF_PROTOCOL.md
- 01_GOVERNANCE/OPERATING_CONTRACT.md
- 01_GOVERNANCE/DEFINITION_OF_DONE.md
- 01_GOVERNANCE/SECURITY_RULES.md
- 01_GOVERNANCE/HUMAN_APPROVALS.md
- 01_GOVERNANCE/DECISION_LOG.md
- 02_PRODUCT/REQUIREMENTS.md
- 02_PRODUCT/ACCEPTANCE_TRACEABILITY.md
- 03_ARCHITECTURE/MCP_AND_BROWSER_INTEGRATION.md
- 04_ROADMAP/ROADMAP.md
- 04_ROADMAP/PHASE_GATES.md
- 05_MISSIONS/M0012_INTEGRACAO_EXTERNA_E_NAVEGADOR_MCP.md
- 07_STATE/CURRENT_CONTEXT.md
- 07_STATE/PROJECT_STATE.md
- 07_STATE/MISSION_BOARD.md
- 07_STATE/RISK_REGISTER.md
- 07_STATE/BACKLOG.md
- 07_STATE/DECISION_REGISTER.md
- 07_STATE/EVIDENCE/M0012/CLOSEOUT-READINESS-2026-12-25.md
- 07_STATE/EVIDENCE/M0012/BROWSER-IMPLEMENTATION-REVIEW-2026-12-26.md
- 07_STATE/CHANGE_REQUESTS/CR-0001-DEFER-BROWSER-SLICE.md
- 07_STATE/HANDOFFS/HANDOFF_M0012_PROGRESS_2026-12-26.md
- 09_PROMPTS/NEXT_SESSION_PROMPT.md

## 8. Primeiro procedimento obrigatório

1. Confirme que recebeu o prompt completo.
2. Verifique acesso GitHub e conta correta: repo lmacrifilho-prog/Capri. Se somente a conta stale macrifilho13-netizen estiver conectada, não use-a para escrita.
3. Consulte branch HEAD e estado das PRs #22, #23, #24 e docs/M0012-browser-implementation-audit. Consulte workflow #1634 e #1637, jobs e logs.
4. Compare os fatos com os snapshots. Se o estado remoto tiver avançado, a evidência mais recente do GitHub prevalece; atualize o resumo antes de editar arquivos.
5. Releia diffs dos agentes concorrentes antes de qualquer alteração. Faça uma mudança por vez e use SHA atual do arquivo como lease.
6. Se #1634/#1637 estiverem ativos, trabalhe em inspeção/código/documentação que não colida; não faça alterações conflitantes nem espere em silêncio.
7. Corrija falhas reais de CI, rode novamente no HEAD atualizado e mantenha NOT_VERIFIED até os jobs concluírem.
8. Depois, avance no smoke real da janela WebView2 e no planejamento/teste de DNS pinning para top-level/sub-recursos. Segurança primeiro; nenhum fallback permissivo.
9. Não comece missão futura.

## 9. Encerramento da próxima sessão

Ao interromper ou concluir a retomada M0012, atualize estado, riscos, evidências, Project State, Mission Board, Current Context, handoff novo e este NEXT_SESSION_PROMPT integralmente. Se M0012 continuar bloqueada/incompleta, o tipo de transferência permanece MISSION_INCOMPLETE ou BLOCKED, nunca MISSION_COMPLETE.

**Primeiro passo concreto:** consultar o resultado atual das execuções #1634 e #1637 e abrir os logs dos jobs Windows correspondentes antes de escolher qualquer write.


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


## Próximas ações após a atualização de 2026-12-26

1. Reconsultar PRs #23–#26 e HEADs reais. Confirmar workflows #1638 (loader), #1643 (runtime smoke) e #1644 (teste GPUI).
2. Analisar logs do Windows x64 e Windows 11 ARM64/target x64. Se o WebView2 smoke não abrir a janela separada, corrigir o adapter/CI sem enfraquecer verificações.
3. No #1644, confirmar se content_scroll.scroll_to_bottom monta o painel e permite clicar no botão; se falhar, inspecionar log e tornar o teste robusto sobre o comportamento real de scrolling.
4. Reexecutar workflows no HEAD atual depois de qualquer fix. RustSec continuará FAIL enquanto paste/ttf-parser permanecerem no grafo.
5. R5 exige solução upstream/patch compatível ou decisão formal de risco. O advisory de paste oferece pastey como alternativa, mas não substitua transitiva sem provar macro/API e licenciamento. ttf-parser 0.25 é declarado diretamente por GPUI 0.3.0; RustSec sugere skrifa, mas não é drop-in. Não introduzir patches improvisados no core GPUI.
6. O Browser smoke ainda não cobre DNS pinning/rebinding, conteúdo carregado ou crash recovery. Planejar enforcement de rede via proxy controlado com DNS validated + IP pinning para todas as requisições, ou restringir a capacidade fail-closed enquanto não existir arquitetura segura. Nunca considerar validação de hostname isoladamente como proteção DNS.
7. Atualizar PR #25 e handoff com resultados finais; M0012 continua ativa até resolver DoD, R5, DNS residual, Browser runtime e decisão humana.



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


## Continuidade pós-CI #1668/#1670 — 2026-12-26

Retomar M0012 sem alterar main e sem promover PRs Draft para Ready. Estado confirmado: #23/#1668 passou Windows x64 e ARM64 host/x64; os testes do helper de cleanup passaram. #29/#1670 passou os dois alvos e a suíte browser_navigation_policy; RustSec/SBOM é o único job vermelho nas duas execuções. #26 está no HEAD `c6626b5d5a3589a2a49e63ee3f681e2ffdbc5bde`, com testes novos para NotFound e retry máximo nove tentativas, mas não há CI associada a esse SHA. CI #1650 é evidência de HEAD antigo e não prova cleanup físico: perfil persistiu com DACL restrita.

Próximas ações: (1) obter e registrar uma CI para o HEAD atual da PR #26 e inspecionar o fixture BrowserSession, distinguindo remoção física de fallback ACL; (2) investigar R5 sem waiver: validar em sandbox substituição de `paste` por `pastey` ou `macro_paste` sob todos os feature sets efetivamente usados; estudar migração upstream GPUI/font stack de `ttf-parser` para `skrifa`; (3) projetar e provar enforcement DNS por proxy/fronteira que fixe o endereço do socket para todos os canais relevantes, incluindo redirects, sub-recursos, workers e conexões alternativas; (4) adicionar cobertura de redirects adversariais, workers, crash recovery e Windows 10 22H2/host x64.

Não aceitar DNS pre-resolve seguido de conexão WebView2 independente como pinning. Não alterar RUSTSEC audit, não inserir allowlist, waiver ou patch transitivo às cegas. Não habilitar OAuth, browser pessoal, downloads/uploads, STDIO, tools/call ou grants Sensitive/Destructive. Não aprovar CR-0001 nem encerrar M0012 sem autorização/critério formal. PRs #23–#29 seguem Draft/open; main SHA esperado permanece `4940282a88f95b113654cf379df26d96cdd484f2`.

## Continuidade após sincronização PR #26 — 2026-12-26

PR #26 HEAD atual: `7beddce1045a92380130376fce5897b361d8ac50`, mergeable true, Draft, 17 commits ahead/0 behind da base #23. A sincronização foi feita por commit com pais base #23 + antigo #26, preservando o histórico. Rustfmt foi corrigido após CI #1671; #1671 e #1672 canceladas ao avançar branch. CI #1673 / run `52025293874` valida o HEAD atual e estava em progresso no snapshot. Acompanhar até conclusão.

Na CI atual, verificar os dois testes novos do helper e o BrowserSession real; validar que o perfil some do disco ou, se persistir, que DACL esteja protegida e restrita aos SIDs esperados. Relatar os dois resultados separadamente. Não usar a CI #1650 como prova do cleanup atual. A PR #27 source-kind-aware continua separada e Draft.

Para DNS: prototipar primeiro o relay host-mediated com deferral e transporte que resolve + conecta ao IP aprovado; nunca retornar a requisição à rede independente do WebView2 como se estivesse pinada. Não utilizar `--proxy-server` como boundary: flags de WebView2 não são recomendadas em produção e proxy-server cobre somente HTTP/HTTPS. Provar cobertura de workers, redirects, WebSocket e demais canais ou bloquear egress via controle de SO. Sem waiver RustSec, sem merge e sem alterar main.