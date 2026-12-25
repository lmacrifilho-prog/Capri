## Snapshot vigente — M0012 — pós-CI #1588 / supply chain — 2026-12-25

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

## Próximos gates técnicos — prioridade atual

1. Consultar a conclusão do job Windows x64 da CI #1587; não inferir resultado do estado IN_PROGRESS. O job Windows 11 da #1588 terminou CANCELLED.
2. Provar o grafo ativo Windows x64 para `paste` e `ttf-parser` com `cargo tree --locked --workspace --target x86_64-pc-windows-msvc --edges normal,build --invert <crate>`; separar dependências opcionais e dev-only. Preservar a saída como evidência.
3. Avaliar alternativas/upstream sem substituir API ou enfraquecer o gate. Os advisories atuais não indicam versão corrigida; não adicionar ignore-list nem trocar `--deny warnings` sem aceitação explícita documentada.
4. Fechar revisão de licenças: obter decisão do titular para a licença Capri; conferir upstream/NOTICE para as 25 ocorrências transitivas com metadados não-SPDX. Não inventar licença nem converter automaticamente strings como `MIT/Apache-2.0`.
5. Resolver CR-0001/FR-014 Browser por decisão humana; não reclassificar Must nem usar sessão pessoal de navegador.
6. Tratar R2/R8: DNS `ToSocketAddrs` síncrono não é forçadamente cancelável; mitigar com estratégia testada ou obter aceitação explícita. Não reportar cancelamento total.
7. Revalidar PR #16 dirty/compare inconsistente e reconciliar #16–#22 em ordem, sem force-push.
8. Só marcar DONE depois de todos os gates do DoD e da aprovação humana exigida. Não mesclar PR, alterar main ou publicar release sem autorização específica.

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
