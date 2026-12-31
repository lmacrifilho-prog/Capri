# Handoff — M0012 para M0012

- Identificador do handoff: HANDOFF_M0012_PROGRESS_2026-12-30_DNS_STABLE_ZBUS
- Data/hora/fuso: 2026-12-30, BRT (21:35 aproximado no último snapshot; confirmar timestamp exato no próximo acesso)
- Versão do playbook: 2.1.0 (referência documental do projeto; reconfirmar se mudou)
- Tipo: `MISSION_INCOMPLETE`
- Chat de origem: retomada contínua da M0012
- Próximo chat: novo chat independente

## 1. Resumo executivo

A M0012 avançou em três frentes. (1) O Browser e MCP passaram a usar o mesmo gate DNS process-wide com um único worker bloqueante, e foram acrescentados testes de limite de respostas no Browser. O feature graph passou. (2) O diagnóstico Canary/Preview 162 passou em Windows 11 ARM64 nativo, inclusive os três FSA pickers, mas isso não habilita a declarar suporte de produção. (3) Foi identificada a causa do audit failure da PR #32: `zbus 6.9.0 / RUSTSEC-2026-0740`; a branch isolada atualizou para 6.11.1 e passou RustSec/SBOM, mas ainda falta validar o exato lockfile em Windows/AVIF.

A missão permanece `IN_PROGRESS / NOT_READY_FOR_DONE`; PR #32 não foi mesclada; `main` não foi alterada.

## 2. Missão encerrada/interrompida

- ID/título: M0012 — Integração externa, navegador e MCP.
- Estado final: `IN_PROGRESS / NOT_READY_FOR_DONE`.
- Critérios PASS: 7/7 AC somente no slice MCP documentado.
- Critérios FAIL: nenhum AC formal reprovado neste handoff; os gates Browser/supply-chain em CI podem falhar sem promover AC.
- Critérios NOT_VERIFIED: Browser FR-014/R6, R5/license review, risco residual DNS R2/R8 e DoD geral.
- Critérios N/A_APPROVED: nenhum novo.

## 3. Estado do repositório observado

- Repositório: `lmacrifilho-prog/Capri`.
- Branch: `integration/M0012-browser-supply-chain`.
- Commit documental observado: `032b685c31e57fcb8dc32330f9a9663614e4f0f4`.
- HEAD executável em validação: `64885e35dceb7f81f04e47c5d415131ff70b99a9`.
- Working tree: não observável via API GitHub; não afirmar estado local.
- PR/checks: PR #32 Draft/open/não mesclada, base `mission/M0012-discovery-integration`; CI #52871161072 estava ativa no último snapshot; PR CI #52870521707 foi supersedida/cancelada, com audit failure por zbus 6.9.0; feature graph #52870521647 SUCCESS.
- Main: `4940282a88f95b113654cf379df26d96cdd484f2`, inalterada.
- Ambiente: GitHub Actions Windows x64, Windows 11 ARM64 e Windows Server 2022 x64; toolchain Rust 1.100.1/MSVC quando descrito.
- Permissões confirmadas: GitHub Primary tem admin/push para o repositório. Nenhum merge/release foi realizado.

## 4. Alterações e entregáveis

| Caminho | Tipo de alteração | Motivo | Evidência |
|---|---|---|---|
| `crates/capri-infrastructure/src/dns_resolution_gate.rs` | Novo singleton de semaphore process-wide + teste de exclusão mútua | Compartilhar o limite entre Browser e MCP | Código na branch de integração; feature graph #52870521647 SUCCESS; CI funcional #52871161072 ainda em andamento |
| `crates/capri-infrastructure/src/browser_network_proxy.rs` | Gate compartilhado + testes de vazio/dedup/32/33 e retenção worker | Limitar DNS e prevenir fan-out após timeout | HEAD de código 64885e3; CI #52871161072 |
| `crates/capri-infrastructure/src/mcp_streamable_http.rs` | Gate compartilhado | Unificar resolução DNS entre transports | HEAD de código 64885e3; CI #52871161072 |
| `07_STATE/PROJECT_STATE.md` | Snapshot renovado | Preservar estado de validação e bloqueios | Commit 9b192de |
| `07_STATE/CURRENT_CONTEXT.md` | Contexto atual renovado | Continuidade entre chats | Commit 84f8852 |
| `05_MISSIONS/M0012_INTEGRACAO_EXTERNA_E_NAVEGADOR_MCP.md` | Estado atualizado + seção 27 | Registrar DNS, Browser e zbus | Commit 8ff9194 |
| `07_STATE/RISK_REGISTER.md` | Estados R2/R5/R6/R8 reconciliados | Não fechar risco sem prova | Commit 032b685 |
| `07_STATE/EVIDENCE/M0012/CI-RUN-52853293665-CANARY162-WINDOWS11-ARM64-2026-12-30.md` | Novo relatório | Evidência experimental Canary 162 ARM64 | Artifact #18288215186 |
| `.github/workflows/m0012-zbus-lock-remediation.yml` na branch remediação | Correção de Bash/PowerShell + validação condicional de lockfile | Permitir audit e teste com zbus corrigido | Commit 33e8ef0; run #52869045330 |

## 5. Ações e resultados

| Ação/comando | Resultado real | Código de saída | Observação |
|---|---|---:|---|
| Remediação `cargo update -p zbus --precise 6.11.1` em CI | PASS | 0 | Atualizou zbus e família transitiva |
| `cargo audit --file Cargo.lock --deny warnings` na branch remediação | PASS | 0 | 679 dependências; sem advisory reportado |
| SBOM CycloneDX 1.6 × 4 na branch remediação | PASS | 0 | 456/58/59/154 componentes; artifact #18290675358 |
| Windows workspace/AVIF com lockfile exato | IN_PROGRESS | — | Job #163671300119 |
| Canary 162 Windows 11 ARM64 com Browser/FSA | PASS | 0 | CI #52853293665; Preview apenas |
| Feature graph paste/ravif/rav1e | PASS | 0 | CI #52870521647 |
| PR audit com lockfile antigo | FAIL | 1 | zbus 6.9.0 / RUSTSEC-2026-0740 |
| Stable cancel=true anterior | Interrompido antes do probe | 1 | Run #52852566002 falhou apenas em Rustfmt |
| Stable cancel=true retry | IN_PROGRESS | — | CI #52870849641, job #163675663296 |
| CI PR #32 head documental | IN_PROGRESS | — | Run #52871161072; x64, GUI e audit |

## 6. Testes e validações

- Passaram: shared DNS gate compile/feature graph; Canary/Preview 162 Windows11 ARM64 FSA; RustSec/SBOM no branch remediação zbus; normalização de 25 ocorrências SPDX de terceiros; feature graph sem caminho para paste/ravif/rav1e.
- Falharam: audit da PR com lockfile antigo, por zbus 6.9.0; a remediação é isolada. CI #52870521707 teve seus jobs Windows cancelados por supersessão e audit fail.
- Não executados/concluídos: Stable Evergreen 159 test funcional cancel=true + FSA; Windows x64/AVIF com zbus 6.11.1; CI integral do HEAD documental #52871161072.
- Limitações: teste DNS não cancela ToSocketAddrs; Preview 162 não é Evergreen/Stable; FSA precisa de três APIs; licenças internas pendem do titular.

## 7. Decisões, riscos e bloqueios

- R2: mitigado com residual; um slot global previne fan-out, mas resolver bloqueado pode reter o slot.
- R5: OPEN, licenças dos quatro crates Capri não definidas.
- R6 / FR-014 Browser: OPEN/BLOCKED; Stable159 sem mode; Canary162 positivo é somente Preview.
- R8: parcialmente mitigado, residual DNS/NRPT/VPN/split DNS.
- CR-0001 DRAFT/AWAITING HUMAN DECISION; não alterar escopo.
- B-008 GATED; DEC-020 preservada; sem tools remotas, OAuth/bearer ou STDIO.
- Nenhum merge, release, main change, risco aceito ou critério promovido.

## 8. Dependências para a próxima missão

| Dependência | Critérios exigidos | Evidência persistente | Liberada? |
|---|---|---|---|
| M0012 Browser R6 | Evergreen/Stable aprovado com app-owned browser-process cancellation, HTML + 3 FSA pickers e proxy | CI #52870849641 e CI integrada posterior | Não |
| M0012 R5 | Decisão de licença das quatro crates + supply-chain audit no mesmo lockfile | CI #52869045330 + decisão do titular | Não |
| M0012 R2/R8 | Resolução DNS contida + residual resolvido/aceito formalmente | shared gate, testes e risk register | Parcial, não liberada |
| PR chain | Reconciliar PRs e CI final do HEAD | PR #32 / CI #52871161072 | Não |

## 9. Missão do próximo chat

- ID/título: M0012 — Integração externa, navegador e MCP.
- Por que é a próxima missão válida: M0012 não concluiu DoD; não iniciar M0013.
- Objetivo: fechar os gates Browser, supply chain e riscos residuais mantendo security fail-closed.
- Primeiro passo seguro: consultar #52870849641, #52869045330, #52871161072; inspecionar jobs/steps/logs; só aplicar lockfile após Windows/AVIF PASS.
- Documentos a ler: CURRENT_CONTEXT, PROJECT_STATE, MISSION_BOARD, RISK_REGISTER, BACKLOG, missão M0012, evidência Canary e esse handoff.
- Restrições: não alterar main, mesclar PR #32, alterar licença interna ou relaxar política.

## 10. Instruções que o próximo chat não pode perder

- Usar repo oficial `lmacrifilho-prog/Capri`; não usar o repo fork antigo.
- Revalidar branch/HEAD antes de qualquer escrita.
- Não tratar cancelled/superseded como testes funcionais fail.
- Não integrar Cargo.lock sem validar Windows x64/AVIF sobre a mesma cópia auditada.
- Não usar `cancel=true` como substituto de `mode="cancel"` sem prova HTML + FSA.
- Não habilitar navegador em runtime que não passa prova.
- Não presumir licenças para os quatro crates.
- Manter M0012 IN_PROGRESS e todos os gates abertos até evidência.

## 11. Checklist de consistência

- [x] PROJECT_STATE.md atualizado.
- [x] MISSION_BOARD.md atualizado.
- [x] CURRENT_CONTEXT.md atualizado.
- [x] Relatório M0012 atualizado.
- [x] Evidência Canary persistente.
- [x] RISK_REGISTER.md e BACKLOG.md atualizados (backlog ainda precisa do commit nesta sessão).
- [ ] README handoff index atualizado.
- [ ] NEXT_SESSION_PROMPT.md atualizado.


## Addendum — 2026-12-31 BRT: zbus resolvido na CI e lockfile aplicado à PR

- A CI #52869045330 terminou **3/3 SUCCESS**. RustSec audit sem advisory com zbus/zbus_macros 6.11.1; quatro SBOMs CycloneDX 1.6; Windows x64 workspace, tests, Release, 139 infra tests, real Ollama, native window lifecycle e compilação AVIF passaram.
- O commit fonte #5c7334c altera somente Cargo.lock; blob SHA validado `068c3f5d38cdfa1ea320cf9e70643ae2eb13d904`. Esse conteúdo exato foi aplicado à branch integrada por commit #40f2f04.
- Evidência: `07_STATE/EVIDENCE/M0012/ZBUS-LOCKFILE-REMEDIATION-2026-12-31.md`.
- Nova PR CI no HEAD corrigido: #52872680126; feature graph #52872680241. Revalidar status atual.
- Stable 159 #52870849641 continuava em fmt/lint/test/build. O harness foi inspecionado e efetivamente testa HTML e os três FSA pickers; Capri é o único configurador de `cancel=true`, o observador não altera política, cada picker exige evento + Promise AbortError + mensagem exata. Nenhum resultado funcional foi emitido ainda.
- PR #32 continua Draft/open; main inalterada; M0012 IN_PROGRESS/NOT_READY_FOR_DONE. R5/R6/R2/R8 continuam abertos/residuais; sem promoção de critérios.
