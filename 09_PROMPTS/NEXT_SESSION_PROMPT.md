# PROMPT DE CONTINUIDADE — CAPRI / M0012

Continue diretamente a M0012 no GitHub. Repositório `lmacrifilho-prog/Capri`; branch `mission/M0012-discovery-integration`; último HEAD conhecido `7d5847ad7ac6a79680861241a03f270d1e0db6f4`. Outros agentes podem trabalhar simultaneamente: antes de cada escrita, releia branch HEAD/PR/arquivos, use `expected_sha`, fast-forward somente e nunca force-push.

## Snapshot validado — 2026-12-25
- CI PR #1594 / run `51859224284`: Windows x64 + Windows 11 GUI SUCCESS; supply-chain FAIL. Total 2/3 jobs SUCCESS.
- Windows x64: 361 testes workspace + 1 `skill_catalog_import`, Release e Ollama real com streaming `/api/chat` PASS.
- Windows 11 GUI: workspace/import/Release/smoke PASS. Artifact `17878020993` (28 arquivos), SHA-256 `0c8a2226d1c1c7026c32352ec4a20c4e01cc3921ceda21e56a6d2275a06ea4e8`; MCP fixture Disabled/sem conexão, controles não acionados; Agents Approval/Reject/Resume separados; foreground activation não concedida.
- SBOMs CycloneDX 1.6 dos quatro pacotes PASS (468/58/59/153 componentes); artifact `17877342119`. `cargo audit --file Cargo.lock --deny warnings` FAIL para RUSTSEC-2024-0436 (`paste 1.0.15`) e RUSTSEC-2026-0192 (`ttf-parser 0.25.1`). Não ignorar advisories e não enfraquecer o gate.
- Cargo tree target `x86_64-pc-windows-msvc`, root `capri-desktop`, edges `normal,build`: `paste` não está no grafo efetivo; `ttf-parser` está presente via GPUI e renderer Windows. A audit global examina o Cargo.lock inteiro e continua bloqueando.
- 25 metadados de licença transitivos não-SPDX; quatro crates Capri sem `license`. Licença do produto não presumida.
- PR #22 Draft/open, mergeable, HEAD `7d5847a`; PR #16 Draft/open, mergeable, HEAD `43cf5721079c94f94a420580bf6d3895a2c23625`. CI #1596 GUI PASS; x64 ainda em execução na última consulta. CI #1595 x64 também estava em execução. `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`.
- M0012 IN_PROGRESS / NOT_READY_FOR_DONE; 7/7 AC PASS apenas no slice MCP delimitado. Browser FR-014 continua Must e ausente; CR-0001 aguarda decisão. R2/R8 DNS blocking resolver tem residual. R5 audit bloqueado. B-008 GATED.

## Próximas ações prioritárias
1. Poll CI #1595/#1596 e registrar somente resultados completos; não supor sucesso pelo estado mergeable.
2. Investigar correção upstream de `ttf-parser`: GPUI declara `ttf-parser` como dependência normal. Avaliar migração upstream para `skrifa`/fontations com testes API/Windows; não substituir por override incompatível.
3. Manter `cargo audit --deny warnings`; sem ignore-list, override ou aceitação de advisories sem decisão expressa.
4. Fechar análise das licenças: investigar upstream para 25 strings não-SPDX, não normalizar automaticamente; obter decisão humana sobre licença dos quatro crates Capri.
5. Resolver CR-0001 e FR-014 Browser por decisão humana. Não alterar baseline, não usar perfil/cookies pessoais. Se CR não aprovada, browser continua gate de M0012.
6. Mitigar R2/R8 testando resolver DNS assíncrono e compatibilidade Windows hosts/VPN/split DNS/NRPT; validar timeout/cancelamento/leaks. Não declarar cancelamento total sem prova. Alternativa requer testes e avaliação de supply chain.
7. Reconciliar PR #16–#22 em ordem; comparar diffs/base/head para detectar conflitos; nunca force-push nem mesclar sem autorização.
8. Reexecutar CI Windows x64 + Windows 11 GUI no HEAD documental atualizado e inspecionar artefatos; atualizar Project State, Mission Board, Risk Register e handoff.
9. Não marcar M0012 DONE enquanto Browser/CR, R5, R2/R8, DoD e revisão humana estiverem pendentes.

## Guardrails
- Sem `tools/call`, `resources/read`, OAuth/bearer/secrets, STDIO/child process ou browser pessoal.
- B-008 permanece GATED; sem grants Sensitive/Destructive.
- Antes de cada write, revalidar HEAD e usar expected-SHA lease; nunca force-push.
- Não alterar `main`, não mesclar/fechar PR, não publicar release e não converter PR Draft para Ready sem autorização humana expressa.