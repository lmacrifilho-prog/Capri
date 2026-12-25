# HANDOFF M0012 — pós-CI #1588 / supply chain — 2026-12-25

- Repositório `lmacrifilho-prog/Capri`; branch `mission/M0012-discovery-integration`. **Código avaliado:** `352eeab4f3ab4497f94b30e438432a281b06a90b` (correção isolada dos caminhos dos SBOMs). Commits seguintes desta sequência são apenas sincronização documental.
- **CI #1588 / run `51857840875` (PR #22):** checkout/toolchain e instalação de ferramentas PASS; geração/validação CycloneDX 1.6 PASS nos quatro pacotes (468/58/59/153 componentes); upload PASS (artifact `17876851976`); `cargo audit --file Cargo.lock --deny warnings` FAIL por duas warnings `unmaintained`. Jobs Windows x64 e Windows 11 GUI deste run terminaram CANCELLED; não contabilizar como PASS.
- **CI #1587 / run `51857835741` (push):** SBOM PASS e artifact `17877161226`; RustSec FAIL pelos mesmos dois advisories; job Windows x64 ainda IN_PROGRESS na última consulta; GUI foi SKIPPED por ser evento push.
- RustSec examinou 699 dependências; `paste 1.0.15` (RUSTSEC-2024-0436) e `ttf-parser 0.25.1` (RUSTSEC-2026-0192), ambos `unmaintained` e sem versão corrigida indicada. Não foi adicionada ignore-list nem alterado `--deny warnings`.
- O grafo inverso do Cargo.lock aponta GPUI/image/ravif/rav1e para `paste` e GPUI/fontdb/usvg para `ttf-parser`; ainda falta comprovar a presença no grafo normal/build efetivo de Windows x64, pois o lockfile pode incluir dependências opcionais.
- Revisão CycloneDX: 25 ocorrências de dependências transitivas com metadados não-SPDX preservados como nome de licença; os quatro pacotes Capri não declaram `license` e não foi encontrada escolha de licença do produto. Não normalizar metadados nem atribuir licença sem confirmação do titular.
- Evidência: `07_STATE/EVIDENCE/M0012/CI-RUN-51857840875-SUPPLY-CHAIN-2026-12-25.md`. **M0012-R5: OPEN — AUDIT BLOCKED.**
- ACs continuam **7/7 PASS apenas no escopo estreito documentado**; missão continua **IN_PROGRESS / NOT_READY_FOR_DONE**. FR-014 Browser continua Must/pendente; CR-0001 aguarda decisão; resíduos DNS/runtime R2/R8 ainda exigem mitigação ou aceitação explícita.
- PR #22 continua Draft/open, base `mission/M0012-capability-negotiation`; PR #16 segue reportada `dirty` apesar de compare base/head indicar ahead 15 / behind 0 — estado inconsistente a revalidar, não presumir resolvido.
- `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`. Nenhum merge, fechamento de PR, release, alteração da baseline, grant Sensitive/Destructive ou aceitação de advisory foi realizado.

## Ações realizadas nesta sessão

- Corrigido o validador de caminhos SBOM em `.github/workflows/windows-ci.yml` no commit de código `352eeab4f3ab4497f94b30e438432a281b06a90b`.
- Criado relatório detalhado da auditoria em `07_STATE/EVIDENCE/M0012/CI-RUN-51857840875-SUPPLY-CHAIN-2026-12-25.md`.
- Atualizado M0012-R5 para OPEN — AUDIT BLOCKED.
- Nenhuma licença foi escolhida, advisory ignorado, PR mesclada ou baseline alterada.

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
