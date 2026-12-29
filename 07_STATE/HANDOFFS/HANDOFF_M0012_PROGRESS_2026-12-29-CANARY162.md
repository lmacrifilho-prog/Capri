# HANDOFF M0012 — 2026-12-29 — Canary 162 / continuidade Browser

## Estado
- Repositório: `lmacrifilho-prog/Capri`; missão M0012, **IN_PROGRESS / NOT_READY_FOR_DONE**.
- 7/7 AC PASS são apenas do slice MCP; FR-014 Browser permanece Must e R6 OPEN/BLOCKED.
- PR #32 Draft/open/mergeable/não mesclada; branch `integration/M0012-browser-supply-chain`; base `mission/M0012-discovery-integration`.
- HEAD pré-atualização documental: `2e93fa2d64288d09b18619e9d6f66435f1926780`; revalidar ao retomar.
- `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`.

## Evidências verificadas
1. CI integrada #1752 / run `52528250615`: Windows x64 SUCCESS; RustSec/SBOM SUCCESS; Windows 11 GUI FAILURE no gate do file chooser (`enabled=false`). A falha foi fail-closed. Feature graph #52528250717 SUCCESS.
2. Pesquisa isolada `research/M0012-webview2-fsa-picker-probes`, commit `60187eb25013209d3009a6e4cf93458c119ce54a`; CI #52565732733 SUCCESS.
3. Ambiente: Windows Server 2022 x64 nativo, Rust 1.100.1/MSVC x64, runtime Microsoft-signed WebView2 Preview/Canary x64 `162.0.4494.0`.
4. A aplicação recebeu evento browser-process `Page.fileChooserOpened` com `type=openFile`, sem `backendNodeId`/`requestId`. Uma terceira sessão CDP não conseguiu substituir a política `mode=cancel`.
5. `showOpenFilePicker`, `showSaveFilePicker`, `showDirectoryPicker` testados separadamente em origem segura com gesto de usuário; eventos `openFile`, `saveFile`, `directory` e Promise `AbortError`.
6. Navegação posterior por proxy DNS-pinado, cleanup do perfil e encerramento com ExitCode 0 passaram.
7. Artifact #18165615174, SHA-256 `9847c4ccba083f1ed01ecca90c5a2c7ff74dd109e28d2708e4ea7c125094a953`; evidência completa `07_STATE/EVIDENCE/M0012/CI-RUN-52565732733-CANARY162-FSA-PICKERS-2026-12-29.md`.

## Limites
- Positivo apenas Canary Preview 162 em Windows Server 2022 x64; não prova Windows 11 ARM64/target x64.
- Evergreen/Stable integrado no Windows 11 ainda falha (`enabled=false`); não tratar Preview como runtime suportado de produção.
- R5 OPEN: decisões do titular ainda faltam para licença dos quatro crates internos; não inferir.
- R2/R8: contenção do worker DNS está comprovada, mas `ToSocketAddrs` não é cancelável à força; manter residual.
- CR-0001 DRAFT/AWAITING HUMAN DECISION; FR-014 continua Must; B-008 GATED, sem `tools/call`, `resources/read`, OAuth/bearer, STDIO, Browser pessoal ou grants Sensitive/Destructive.

## Próxima ação prioritária
Criar branch/workflow de pesquisa isolado a partir do HEAD atualizado da integração e rodar a prova Canary 162 x64 em runner `windows-11-arm`:
- validar assinatura Microsoft e arquitetura x64 dos binários Edge e WebView2, mesma versão e runtime efetivamente carregado;
- configurar Rust 1.100.1 com target x64 e MSVC host ARM64 / target x64;
- repetir ownership CDP, evento browser-process, três FSA pickers, proxy DNS-pinado, navegação pós-prova, screenshot e cleanup.
Não alterar o workflow Evergreen que continua como gate de produção. Mesmo que Preview passe em Windows 11, R6 não fica automaticamente PASS sem caminho seguro para Evergreen/Stable ou decisão aprovada de suporte/requisito.

Antes de qualquer escrita, reler regras e governança, reconferir HEAD/PR/CI/artefatos e preservar alterações concorrentes. Nunca force-push, merge, feche PR, publique release, altere baseline ou mude `main` sem autorização humana.
