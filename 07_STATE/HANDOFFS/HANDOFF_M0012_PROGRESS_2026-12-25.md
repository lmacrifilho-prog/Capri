# HANDOFF M0012 — pós-CI #1579 — 2026-12-25

## Estado validado
- Repo `lmacrifilho-prog/Capri`; branch `mission/M0012-discovery-integration`.
- Último snapshot validado por CI: `823129e6adc67558a09f21c3784aa0266201013b`; a evidência desta CI está sendo sincronizada em um novo commit documental.
- CI #1579 / run [51837092615](https://github.com/lmacrifilho-prog/Capri/actions/runs/51837092615): **2/2 SUCCESS**; Windows 11 Enterprise ARM64/target x64 e Windows x64 MSVC/Rust 1.100.1.
- 361 testes centrais do workspace aprovados em cada ambiente (144 + 33 + 2 + 66 + 116), mais teste de importação do catálogo em cada um; x64 também aprovou smoke de crate e Ollama real. Rustfmt, Clippy `-D warnings` e Release build passaram.
- Evidência GUI: artefato #17869705103, 875.432 bytes, SHA-256 `6d3d829a7008a837306e9801767555f97c4ede7cc75018e491e3bad592182f67`. Tela MCP mostra fixture Disabled; nenhum botão de discovery/review/revoke foi acionado. Tab/Enter validaram navegação para “Painel operacional”; foreground activation não concedida pelo runner.
- CI #1578 / run [51835691410](https://github.com/lmacrifilho-prog/Capri/actions/runs/51835691410): **CANCELLED por supersessão**, não falha.
- ACs: **7/7 PASS** dentro dos limites explícitos. AC-07 continua limitado à rejeição fail-closed do desafio HTTP 401 `invalid_token`, sem token real/OAuth.
- PR #22 Draft/open; revalidada como mergeable clean. PR #16 continua reportada `mergeable=false / dirty`. `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`.

## Gates restantes para DONE
1. Decidir CR-0001: preservar FR-014 como Must e separar Browser para missão futura, ou manter M0012 aberta e implementar perfil Browser isolado nesta missão. Não aplicar CR sem aprovação.
2. Completar auditoria formal de supply chain: dependências transitivas/feature graph, fontes, licenças e notices, advisories e SBOM.
3. Mitigar ou obter aceitação explícita dos resíduos R2/R8 (resolver DNS bloqueante não cancelável à força).
4. Reconciliar PRs empilhadas #16–#22: PR #16 dirty; verificar cada merge-base/snapshot e preservar commits. Não usar force-push.
5. Executar CI 2/2 no último HEAD após esta sincronização documental e novamente no HEAD final integrado.
6. Revisão final do DoD e autorização humana específica para converter Draft, mesclar PRs ou fechar a missão.

## Limites
- Não habilitar `tools/call`, `resources/read`, OAuth/bearer/credentials, STDIO/child process ou browser pessoal.
- Não conceder Sensitive/Destructive; B-008 permanece GATED.
- Não alterar FR-014/baseline nem marcar browser N/A até CR aprovada.
- M0012 permanece **IN_PROGRESS / NOT_READY_FOR_DONE** até todos os gates aplicáveis serem satisfeitos.
- Não mesclar/fechar PR, alterar `main` ou publicar release sem autorização específica.
