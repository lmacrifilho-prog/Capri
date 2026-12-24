# PROMPT DE CONTINUIDADE — CAPRI / M0012

Reconcilie o estado real no GitHub antes de editar. Há agentes paralelos; preserve todas as alterações concorrentes. Confirme HEAD, base, PRs e CI usando SHA esperado.

## Snapshot em 2026-12-24

- Repositório: lmacrifilho-prog/Capri
- Missão ativa: M0012 — Integração externa, navegador e MCP.
- Branch: `mission/M0012-external-browser-mcp`; criada a partir de `5284c50a5e525fe2db7d963769384f17390ed964`.
- M0011: DONE, 7/7 AC PASS, review APPROVED, CI #1221 2/2 SUCCESS; PR #13 merged na branch M0009 pelo commit `5284c50a5e525fe2db7d963769384f17390ed964`.
- M0009/M0011 estão integradas na branch `mission/M0009-controlled-tool-execution`; main continua `4940282a88f95b113654cf379df26d96cdd484f2`.
- PR #14: Draft, aberta, base `mission/M0009-controlled-tool-execution`; HEAD atual `5277ef69fd32baa4185a94e1cd94e35c0c317a58`; código do registry local `18129e2200aa6e86cc034cb3cdbda98cf15751dc`.
- M0012: primeiro slice de registry Domain/Application/SQLite/Windows implementado; 0/7 AC PASS, 7 NOT_VERIFIED; nenhum servidor/credencial conectado.
- Pesquisa inicial: `07_STATE/EVIDENCE/M0012/SCOPE-AND-THREAT-REVIEW-2026-12-24.md`.
- PD-M0002-05 permanece OPEN. FR-014 limita integrações a configuração explícita e desabilitada por padrão. Não mudar baseline sem CR e aprovação.

## CI pendente — conferir antes de novas alterações

- PR CI #1227 / run 51629636168 (Windows x64 e Windows 11 ARM64/target x64): IN_PROGRESS no último snapshot.
- Push CI #1226 / run 51629627444: IN_PROGRESS no x64; job Windows 11 skipped para o evento push.
- As primeiras runs #1224/#1225 pararam em Rustfmt; diff aplicado no commit 18129e2. Não afirmar build/test PASS até os dois jobs da PR terminarem e logs/artefato serem inspecionados.

## Primeiro gate: confirmar escopo e arquitetura real

Leia README, AGENTS, AI_RULES, QUICK_REFERENCE, Operating Contract, Definition of Done, Security Rules, Human Approvals, Decision Log, Product Vision, V1 Scope, Requirements, Acceptance Traceability, Architecture Principles, MCP_AND_BROWSER_INTEGRATION, Tool Execution Model, Provider Contract, Windows Integration, Roadmap, Phase Gates, Project State, Mission Board, Risk Register e a missão M0012.

Investigue no código:
- ToolRegistry/ToolManifest/ToolDispatcher/ToolPolicyEngine/approval ledger e audit existentes.
- Composição de ApplicationRuntime e ciclo de vida async/GPUI/threads.
- Persistência SQLite, ACL privada e integração Windows Credential Manager já existente.
- HTTP/TLS/URL libraries e dependency graph atuais; não presumir que existem.
- Como invalidar approvals e futuras chamadas de um servidor revogado.

## Proposta inicial (não é decisão já aprovada)

- Cliente MCP, não servidor. Avaliar Streamable HTTP como primeiro transporte.
- `tools/list` e `tools/call`; `resources/list/read` somente leitura. Sem prompts/sampling/elicitation/subscriptions inicialmente.
- Não ativar STDIO/child-process antes de comando e argumentos exatos, publisher/proveniência, consentimento, sandbox e shutdown verificável.
- HTTP: HTTPS, origin allowlist, bloqueio DNS/IP privado por padrão, redirects off ou revalidados, TLS, timeouts e limites de corpo/concorrência.
- Auth: segredo vinculado ao servidor e guardado no SO. Nunca repassar tokens de provider/Browser. OAuth só com resource/audience/issuer validation e sem token passthrough.
- Browser: perfil dedicado isolado; nunca compartilhar automaticamente cookies, senhas, extensões ou sessão do browser pessoal.
- Toda tool remota precisa de revisão de schema/capabilities e passa pelo ToolDispatcher/Policy Engine; alterações de versão/schema invalidam approval.
- SDK candidato: official `rmcp` 3.17.0. Não adicionar até auditar features e dependências; a feature `auth` traz `chrono`, marcado unmaintained por RUSTSEC-2026-0543.

## Execução autorizada

Executar exclusivamente M0012. Comece fechando o escopo dentro de FR-014, documente CR/ADR se necessário, e então implemente em increments:
1. Registry/configuração persistente de servidor no estado Disabled.
2. Conectar sem side effects e inspecionar capabilities/schema.
3. Revisão humana, enable/disable/revoke e invalidação de approval.
4. Transporte com TLS/redirect/SSRF/timeout/output bounds.
5. Integração com ToolDispatcher e resources read-only.
6. Testes negativos e smoke em servidor MCP local/isolado.
7. Browser profile controlado na extensão permitida pela baseline.

Não conceder B-008 Sensitive/Destructive, não herdar permissões, não ativar servidor automaticamente, não fazer merge nem alterar main. Nenhum AC vira PASS sem evidência. Se uma capability exceder a baseline, mantenha-a desligada e registre a decisão necessária.

Após cada incremento, revise diff, execute CI nos targets Windows já existentes, atualize AC/evidências, board, estado, riscos, backlog/decisões e este prompt. No fim, informe realizado, não executado, findings, comandos, resultados e riscos.


## Próximo gate M0012 — transporte seguro

Inspecionar novamente o HEAD da branch e alterações de agentes concorrentes. Implementar incrementalmente Streamable HTTP sob FR-014, com cliente e allowlist por servidor, resolução DNS e bloqueio de loopback/private/link-local, proteção contra DNS rebinding por pinning/revalidação no transporte, TLS obrigatório fora do loopback explicitamente configurado, redirects desabilitados ou revalidados, timeouts/limites de body/concorrência/cancelamento e nenhum repasse automático de Authorization. Ainda não conectar credenciais reais nem ativar servidores por padrão. Cada tool/resource remoto deve continuar passando pelo ToolDispatcher/Policy Engine e por aprovação humana. Não iniciar STDIO/child process nem alterar browser pessoal. Atualizar evidências; ACs permanecem NOT_VERIFIED até validação de cada comportamento ponta a ponta.
