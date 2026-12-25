# PROMPT DE CONTINUIDADE — CAPRI / M0012

Continue diretamente a M0012 no GitHub. Outros agentes podem trabalhar simultaneamente; antes de cada escrita, releia branch HEAD, PR e os arquivos a alterar, use lease por expected SHA e nunca force-push.

## Estado validado — 2026-12-25
- Repo `lmacrifilho-prog/Capri`; branch `mission/M0012-discovery-integration`; HEAD de código validado `1a0a82943f717a9d26d911eafe9f09683620265c`.
- PR #22 Draft, aberta e não mesclada; base `mission/M0012-capability-negotiation`; empilhada sobre PR #21. `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`.
- CI #1577 / run `51832659455`: **2/2 SUCCESS**, Windows x64 + Windows 11 ARM64/target x64. Rustfmt, Clippy `-D warnings`, 361 testes workspace por ambiente, Release e smoke GUI; Ollama real 1/1 no x64.
- Artefato #17867094258 inspecionado: fixture MCP Disabled, nenhuma ação de discovery/review/revogação acionada; processo finalizou com ExitCode 0.
- M0012: **7/7 AC PASS; 0 FAIL; 0 NOT_VERIFIED**.
- AC-02 PASS no escopo de registro guardado: contrato humano-aprovado + policy local → ToolManifest MCP protegido no Dispatcher; stale/revogado e binding atual rejeitados antes do executor. Sem `tools/call`/`resources/read`.
- AC-07 PASS limitado ao desafio HTTP 401 `WWW-Authenticate: Bearer error="invalid_token"` com indicação de expiração. O cliente rejeita fail-closed, sem Authorization/Cookie e sem retry/refresh. Nenhum token real é enviado; OAuth/bearer e lifecycle de secrets continuam fora do escopo por DEC-020.

## Próximos gates técnicos
1. Ampliar testes negativos do registro Dispatcher: aprovação ausente, policy ausente, servidor revogado, policy alterada/stale, revisão/fingerprint stale e ToolId duplicado.
2. Exercitar o guard após revogação e alteração/revogação de policy; confirmar auditoria Rejected e zero executor em todos os caminhos.
3. Fechar o fluxo de produto/UI para policy local explícita e registro no Dispatcher; o botão Aprovar isolado nunca cria grants ou habilita execução.
4. Formalizar a política de resources: catálogo separado, revisão vinculada à fingerprint e nenhuma leitura até um gate explícito próprio.
5. Fazer auditoria de dependências/feature graph, licenças, advisories e SBOM.
6. Planejar browser somente com perfil dedicado vazio, sem cookies/sessões pessoais; nenhuma sessão pessoal.
7. Não adicionar OAuth/bearer/segredos nem alterar DEC-020 sem Change Request/ADR e aprovação humana específica.

## Guardrails
- Sem `tools/call` ou `resources/read` nesta fase. Sem OAuth/bearer/secrets e sem STDIO/child process sem decisão própria.
- B-008 permanece GATED; não conceder Sensitive/Destructive.
- Reexecutar Rustfmt, Clippy `-D warnings`, workspace tests --locked, Release e CI Windows x64 + Windows 11 ARM64/target x64 quando houver alteração de código; inspecionar captura GUI.
- Antes de cada escrita, reconciliar agentes concorrentes e usar expected-SHA lease. Nunca force-push.
- Não alterar `main`, não mesclar/fechar PR, não publicar release, não converter PR para Ready sem autorização humana expressa.
