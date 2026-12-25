# HANDOFF M0012 — 2026-12-25

## Estado validado
- Repo `lmacrifilho-prog/Capri`; branch `mission/M0012-discovery-integration`; HEAD de código validado `06cfc2c2df8701a7c1723a9dec16895aeda48f8a`.
- PR #22 Draft, aberta, base `mission/M0012-capability-negotiation`, empilhada sobre #21; não mesclar/fechar.
- CI #1572 / run `51827529052`: **2/2 SUCCESS**, Windows x64 e Windows 11 ARM64/target x64.
- 360 testes workspace por job, Rustfmt, Clippy `-D warnings`, Release; smoke toolchain 1/1; Ollama real 1/1 no x64.
- Artefato #17865681566 inspecionado, SHA-256 `d96cf024e4ae419f72ca66b4d91309f9c051c97f4c4164145d4ece85404509ae`; fixture MCP Disabled, nenhuma ação de discovery/review clicada.
- ACs: **6/7 PASS; 0 FAIL; 1 NOT_VERIFIED (AC-07 auth expirada)**. M0012 continua IN_PROGRESS.
- `main` = `4940282a88f95b113654cf379df26d96cdd484f2`.

## Entrega AC-02
- `ToolOrigin::McpServer`; namespace `mcp-*` reservado no ToolRegistry comum.
- `register_reviewed_tool_with_dispatcher` exige contrato humano-aprovado e policy local persistida para compor manifest guardado.
- Guard revalida binding/policy a cada dispatch. Stale/revogado retorna `McpBindingInvalid`; binding atual retorna `McpExecutionDisabled` antes do executor.
- Testes confirmam zero chamadas ao executor e auditoria Rejected.
- AC-02 PASS é relativo a registro guardado; não habilita execução remota. Aprovação UI isolada não gera grant nem registro automaticamente. Resources ficam em catálogo separado; sem leitura implementada.

## Pendências
- AC-07 NOT_VERIFIED: não há OAuth/credenciais para testar expiração/refresh.
- Nenhum `tools/call`/`resources/read`; execução remota desativada.
- Browser/perfil isolado não implementado.
- Supply-chain audit completa de feature graph, licenças/advisories e SBOM pendente.
- Resolver do SO é bloqueante e não pode ser abortado à força; DNS deadline + gate limitam impacto, sem cancelar o resolver.
- B-008 GATED; nenhum grant Sensitive/Destructive.

## Próximos gates
1. Testes negativos de registro com aprovação/policy ausente, servidor revogado, policy alterada, stale fingerprint/revision e ToolId duplicado.
2. Exercitar guard após revogação e policy stale; verificar audit Rejected e zero executor.
3. Fechar integração do fluxo de UI para policy local explícita e registro Dispatcher, mantendo `McpExecutionDisabled`.
4. Resources: manter catalogados/revisados; só implementar read após gate explícito.
5. Auditar dependências/licenças/advisories/SBOM.
6. Browser apenas em perfil dedicado vazio.
7. AC-07 só muda após teste real de auth expirada ou CR/N/A formal aprovada.

## Governança
Rechecar HEAD antes de cada escrita e usar expected-SHA lease. Não alterar `main`, não mesclar/fechar PR, não publicar release e não conceder Sensitive/Destructive.
