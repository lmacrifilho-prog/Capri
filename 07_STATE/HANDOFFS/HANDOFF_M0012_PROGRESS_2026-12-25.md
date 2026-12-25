# HANDOFF M0012 — 2026-12-25

## Estado
- Repositório `lmacrifilho-prog/Capri`; branch `mission/M0012-discovery-integration`; HEAD de código validado `cc17f9a96cab2f7c22298982a71eb0877ff44a04`.
- PR #22 Draft e aberta, empilhada sobre #21; base `mission/M0012-capability-negotiation`. Não mesclar nem fechar.
- CI #1565 / run `51790390208`: 2/2 SUCCESS, Windows x64 e Windows 11 ARM64 host/target x64.
- Artefato #17851330282 inspecionado; captura MCP mostra a tela real e servidor Disabled; nenhuma descoberta/revisão foi acionada durante captura.
- `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`.
- ACs: 5/7 PASS; AC-02 e AC-07 NOT_VERIFIED. M0012 permanece IN_PROGRESS.

## Entrega validada
Registry local Disabled, catálogo de tools/resources, Pending + revisão humana, fingerprints/revisões, política de execução local, Streamable HTTP RMCP client-only, reqwest/Rustls, DNS/IP pinning, redirects/proxies off, limites e timeouts, discovery por clique/permit one-shot, capabilities independentes e tela GPUI de servidores MCP.

## Riscos que permanecem
- AC-02: sem ligação final do contrato aprovado ao ToolManifest/ToolDispatcher; continuar sem execução remota.
- AC-07: sem autenticação implementada, não há teste de token expirado.
- Browser/perfil dedicado não implementado.
- Supply-chain audit completa de grafo/licenças/advisories/SBOM pendente.
- Resolver do SO é bloqueante e não pode ser cancelado à força. Gate DNS limita a uma vaga; worker pode permanecer até a chamada terminar.

## Próximo gate
Ligar contrato aprovado e política local ao ToolDispatcher em modo fail-closed, sem habilitar remote call por padrão. Revalidar servidor/revisão/fingerprint/schema/policy/permissions imediatamente antes do limite final. Testar stale/revogado, policy/grant ausente, mismatch de permissão, input/output oversized e garantir zero rede/chamada em qualquer falha. Preservar B-008 GATED e não conceder Sensitive/Destructive. Depois tratar browser em perfil dedicado.

## Governança
Outros agentes trabalham em paralelo: reconferir HEAD antes de toda escrita e usar expected-SHA lease. Não alterar main, não mesclar, não fechar PR e não publicar release.
