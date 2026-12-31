# HANDOFF M0012 — 2026-12-29

## Estado

- Repositório: `lmacrifilho-prog/Capri`.
- Branch integrada: `integration/M0012-browser-supply-chain`.
- HEAD: `fc598563823b2510f2337b0251a450a508dfc1b5` (o snapshot imediatamente anterior foi `f77b9f746a88b1224446f16ba60d2de1ed321c2a`, seguido por esta atualização do handoff/prompt).
- PR #32: Draft/open/mergeable/não mesclada; base `mission/M0012-discovery-integration`.
- `main` inalterada: `4940282a88f95b113654cf379df26d96cdd484f2`.
- M0012: `IN_PROGRESS / NOT_READY_FOR_DONE`; 7/7 AC PASS é somente slice MCP.

## Trabalho concluído nesta sessão

1. Branch experimental WebView2 `research/M0012-webview2-session-mode-ordered` atualizada com correções de tratamento de erro CDP, descoberta dinâmica do runtime Canary Microsoft-signed e consulta do schema pelo perfil WebView2 embutido. HEAD `789ddaba9702968381a063f83baf8ece690bc36d`. CI #52526271656 permanecia em fmt/Clippy/test/build sem resultado do probe.
2. Pesquisa DNS isolada #52391503285 passou em Windows x64 com fmt, Clippy, testes e Release. O teste determinístico comprova posse do permit no worker após timeout, bloqueia segundo worker e demonstra recuperação depois do worker terminar.
3. O helper foi extraído para `run_bounded_dns_lookup` na branch integrada, com o mesmo contrato de deadline/permit e o teste adicionado. Código commit `f41fdf669ec8fdd0480bdb1e4eec29b6e609cd49`.
4. Evidência `07_STATE/EVIDENCE/M0012/DNS-WORKER-BOUND-2026-12-29.md` e nota na missão adicionadas; commit documental intermediário `f77b9f746a88b1224446f16ba60d2de1ed321c2a`; HEAD documental atual `fc598563823b2510f2337b0251a450a508dfc1b5`.
5. Feature graph #52527530000 passou no código anterior e artefato #18146503299 indicou ausência de caminhos para `paste`, `ravif` e `rav1e`. Uma execução nova #52527845515 está em andamento para HEAD atual.

## CI atual na última consulta

- Windows CI PR #32: [#52527845417](https://github.com/lmacrifilho-prog/Capri/actions/runs/52527845417), em progresso; Windows x64 e Windows 11 em execução/inicialização; RustSec/SBOM em fila.
- Feature graph: [#52527845515](https://github.com/lmacrifilho-prog/Capri/actions/runs/52527845515), em progresso.
- WebView2 pesquisa: [#52526271656](https://github.com/lmacrifilho-prog/Capri/actions/runs/52526271656), em progresso na etapa longa de fmt/Clippy/test/build; sem evidência final de file chooser.

## Pendências

- R6/FR-014 Browser OPEN/BLOCKED; manter navegação desabilitada até prova de evento browser-process real.
- Cobertura individual dos três File System Access pickers ainda ausente.
- R2/R8 mitigados com residual; resolver de SO não é cancelável à força.
- R5 OPEN pela decisão de licença dos quatro pacotes próprios.
- CR-0001 segue DRAFT/AWAITING HUMAN DECISION; FR-014 Must.
- B-008 GATED; não habilitar execução MCP remota, OAuth, STDIO, browser pessoal ou grants sensíveis.
- Nenhum merge, release, aceite de advisory ou alteração de `main`.

## Próxima ação

Consultar #52527845417, #52527845515 e #52526271656; inspecionar jobs, logs e artefatos. Corrigir apenas falhas objetivas e manter a branch por missão, fast-forward only e sem merge sem aprovação humana.
