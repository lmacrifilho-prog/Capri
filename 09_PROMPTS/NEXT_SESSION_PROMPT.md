# PROMPT DE CONTINUIDADE — CAPRI / M0012

Continue a M0012 no GitHub. Outros agentes trabalham em paralelo; antes de cada escrita, confira o HEAD atual, compare com o SHA esperado e preserve alterações concorrentes.

## Estado conhecido — 2026-12-25
- Repo: `lmacrifilho-prog/Capri`.
- Branch: `mission/M0012-discovery-integration`.
- Último HEAD de código validado: `cc17f9a96cab2f7c22298982a71eb0877ff44a04`.
- PR #22: Draft, aberta, não mesclada; base `mission/M0012-capability-negotiation`, empilhada sobre #21.
- PR #21 também Draft; `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`.
- CI #1565 / run `51790390208`: 2/2 SUCCESS; Rustfmt, Clippy -D warnings, 358 testes de workspace por job, Release e Ollama real. Captura MCP dedicada inspecionada.
- M0012: **5/7 AC PASS; 0 FAIL; 2 NOT_VERIFIED** (AC-02 e AC-07). Não fechar missão.
- B-008 GATED; sem grants Sensitive/Destructive.

## Próximo gate
Ligar o contrato MCP aprovado e a política local ao limite de registro do ToolDispatcher/ToolManifest em modo fail-closed, sem habilitar remote calls por padrão. Revalidar servidor/revisão/fingerprint/schema/policy/permissões no limite final. Adicionar testes de rejeição para contrato stale/revogado, approval ausente, policy/grant ausente, permission mismatch, input/output oversized e garantir zero rede/chamada em qualquer falha. Não habilitar ferramenta sensível/destrutiva; B-008 continua obrigatório.

## Guardrails
- Continuar sem `tools/call` até gate explícito e aprovação humana separada.
- Sem OAuth/bearer/secret, sem STDIO/child process e sem browser em perfil pessoal. Browser futuro exige perfil dedicado.
- M0012-R5 supply chain review e R6 browser continuam abertos; R8 tem residual de resolver bloqueante não cancelável.
- Rodar Rustfmt, Clippy `-D warnings`, workspace tests --locked, Release e CI Windows x64 + Windows 11 ARM64/target x64; inspecionar artefato MCP.
- Reavaliar ACs no HEAD exato; manter AC-02/AC-07 NOT_VERIFIED até cumprir os respectivos gates.
- Não alterar `main`, não mesclar/fechar PR, não publicar release nem converter PR para Ready sem autorização humana expressa.
