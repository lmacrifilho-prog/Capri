# HANDOFF M0012 — pós-CI #1594 e inspeção de artefato — 2026-12-25

- Branch `mission/M0012-discovery-integration`; HEAD `7d5847ad7ac6a79680861241a03f270d1e0db6f4`; `main` `4940282a88f95b113654cf379df26d96cdd484f2` inalterada.
- CI PR #1594 / run `51859224284`: Windows x64 `160330078520` SUCCESS, Windows 11 GUI `160330078266` SUCCESS, supply-chain `160330078687` FAIL. Total 2/3 jobs SUCCESS. CI push #1593: x64 SUCCESS, RustSec/SBOM FAIL, GUI skipped.
- #1594 x64: 361 testes workspace + 1 skill-catalog import, Release, Ollama oficial (modelo/identidade/streaming real `/api/chat`) e encerramento de janela com ExitCode 0.
- #1594 GUI: 361 testes workspace + 1 import, Release, smoke/capturas MCP/Agents e encerramento limpo. Artifact `17878020993`, 28 arquivos, SHA-256 `0c8a2226d1c1c7026c32352ec4a20c4e01cc3921ceda21e56a6d2275a06ea4e8`; MCP fixture Disabled e sem conexões; nenhum botão acionado; nenhum grant/execução ativado. Foreground activation não concedida.
- Supply-chain: os quatro SBOMs CycloneDX 1.6 passaram (468/58/59/153 componentes); artifact `17877342119`, SHA-256 `3beb480996e57036ec45d365dc62c4e171bd4a2316da0dc67ad3018bf2b7b9b6`. Cargo audit continua FAIL nos advisories `paste` e `ttf-parser` (unmaintained, sem versão corrigida indicada).
- Grafo normal/build Windows x64: `paste` sem caminho no grafo efetivo; `ttf-parser 0.25.1` presente via GPUI/renderer. A ausência de `paste` nesse target não remove o finding do Cargo.lock global. R5 OPEN — AUDIT BLOCKED.
- PR #16 corrigida e agora `mergeable=true`, head `43cf5721079c94f94a420580bf6d3895a2c23625`; CI #1596 GUI PASS e x64 pendente na última consulta. PR #22 Draft/open `mergeable=true`, head `7d5847a`. Sem merge.
- M0012 continua IN_PROGRESS / NOT_READY_FOR_DONE; 7/7 AC PASS apenas dentro do slice MCP. Browser Must/CR-0001, R2/R8 residual, R5 supply chain e revisão integrada ainda bloqueiam DONE.
- B-008 GATED; não habilitar `tools/call`, `resources/read`, OAuth/bearer, STDIO, browser pessoal nem grants Sensitive/Destructive. Não alterar baseline, não aceitar advisories nem mesclar PRs sem autorização específica.

## Próximos gates
1. Concluir auditoria/upstream path de `ttf-parser`; `gpui` depende dele normalmente, e `skrifa` não é substituição drop-in. Não aplicar override cego nem ignorar advisory.
2. Resolver CR-0001/FR-014 Browser por decisão humana ou manter M0012 aberta; não mudar o requisito Must por inferência.
3. Mitigar tecnicamente ou obter aceitação humana explícita para residual de DNS bloqueante R2/R8.
4. Revisar 25 metadados transitivos não-SPDX e solicitar decisão sobre licença dos quatro crates Capri.
5. Acompanhar CI #1595/#1596 da PR #16 e preservar a cadeia #16–#22; rodar CI no HEAD documental novo.
6. Fechar DoD e gates humanos antes de qualquer DONE/merge.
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
