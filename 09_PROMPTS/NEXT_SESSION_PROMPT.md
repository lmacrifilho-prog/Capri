# PROMPT DE CONTINUIDADE — CAPRI / M0012

Continue diretamente a M0012 no GitHub. Outros agentes podem trabalhar simultaneamente; antes de cada escrita, releia branch HEAD, PR e arquivos que serão alterados.

## Estado validado — 2026-12-25
- Repo `lmacrifilho-prog/Capri`; branch `mission/M0012-discovery-integration`; HEAD de código validado `06cfc2c2df8701a7c1723a9dec16895aeda48f8a`.
- PR #22 Draft, aberta e não mesclada; base `mission/M0012-capability-negotiation`, empilhada sobre PR #21. `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`.
- CI #1572 / run `51827529052`: **2/2 SUCCESS**, Windows x64 + Windows 11 ARM64/target x64; Rustfmt, Clippy `-D warnings`, 360 testes workspace por job, Release e smoke GUI. Ollama real 1/1 no x64.
- Artefato #17865681566 inspecionado; fixture MCP Disabled e nenhuma ação de discovery/review acionada durante captura.
- M0012: **6/7 AC PASS; 0 FAIL; 1 NOT_VERIFIED (AC-07)**.
- AC-02 PASS no escopo de registro guardado: contrato humano-aprovado + policy local → ToolManifest MCP no Dispatcher; stale/revogado/current denied antes do executor. Sem `tools/call`/`resources/read`.

## Próximo gate técnico
1. Adicionar testes negativos de registro: aprovação ausente, policy ausente, servidor revogado, policy alterada/stale, revisão/fingerprint stale e ToolId duplicado.
2. Exercitar guard após revogação e alteração/revogação de policy; confirmar auditoria Rejected e zero executor em todos os caminhos.
3. Fechar integração de produto/UI para policy local explícita e registro no Dispatcher (sem que o botão Aprovar, sozinho, crie grants). Não habilitar chamadas remotas; `McpExecutionDisabled` continua obrigatório.
4. Formalizar a política de resources: catálogo separado, revisão vinculada à fingerprint e nenhuma leitura até um gate explícito próprio.
5. Fazer audit completo de dependências/feature graph, licenças, advisories e SBOM; a saída de `cargo tree` não é substituto.
6. Browser só com perfil dedicado vazio, sem cookies/sessões pessoais.
7. AC-07 continua NOT_VERIFIED até auth expirada ser testada ou a mudança de critério receber aprovação/N/A formal.

## Guardrails
- Sem `tools/call` ou `resources/read` nesta fase. Sem OAuth/bearer/secrets e sem STDIO/child process sem decisão própria.
- B-008 permanece GATED; não conceder Sensitive/Destructive.
- Reexecutar Rustfmt, Clippy `-D warnings`, workspace tests --locked, Release e CI Windows x64 + Windows 11 ARM64/target x64. Inspecionar a captura.
- Antes de cada escrita, reconciliar agentes concorrentes e usar expected-SHA lease. Nunca force-push.
- Não alterar `main`, não mesclar/fechar PR, não publicar release, não converter PR para Ready sem autorização humana expressa.
