# PROMPT DE CONTINUIDADE — CAPRI / M0012

Continue exclusivamente M0012 no repositório `lmacrifilho-prog/Capri`.

## Entrada obrigatória
Leia `AGENTS.md`, `AI_RULES.md`, `README.md`, `QUICK_REFERENCE.md`, `01_GOVERNANCE/DECISION_LOG.md`, `02_PRODUCT/REQUIREMENTS.md`, `02_PRODUCT/ACCEPTANCE_TRACEABILITY.md`, `03_ARCHITECTURE/MCP_AND_BROWSER_INTEGRATION.md`, `04_ROADMAP/ROADMAP.md` e `06_WORKFLOW/CHAT_HANDOFF_PROTOCOL.md`. Depois leia `CURRENT_CONTEXT.md`, este handoff, `PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md`, a missão M0012 e a evidência Canary. Reconfirme o HEAD real da branch de integração, PR #32, `main`, workflows e artefatos; os SHAs abaixo são referência histórica.

## Estado atual
- Branch: `integration/M0012-browser-supply-chain`; HEAD pré-atualização documental `2e93fa2d64288d09b18619e9d6f66435f1926780` (consulte HEAD após o handoff).
- PR #32 Draft/open/mergeable/não mesclada; base `mission/M0012-discovery-integration`.
- `main` `4940282a88f95b113654cf379df26d96cdd484f2`, intocada.
- M0012: **IN_PROGRESS / NOT_READY_FOR_DONE**. 7/7 AC PASS apenas no slice MCP. FR-014 Browser é Must, R6 OPEN/BLOCKED.
- CI integrada #1752 / run `52528250615`: Windows x64 PASS, RustSec/SBOM PASS, Windows 11 GUI FAIL fechado (`enabled=false`); job `162514901782`. Feature graph #52528250717 SUCCESS.

## Pesquisa positiva isolada
- Branch `research/M0012-webview2-fsa-picker-probes`, commit `60187eb25013209d3009a6e4cf93458c119ce54a`; CI #52565732733 SUCCESS.
- Windows Server 2022 x64 nativo, Rust 1.100.1/MSVC x64, WebView2 Preview/Canary x64 Microsoft-signed `162.0.4494.0`.
- Evento browser-process `type=openFile`, sem `backendNodeId`/`requestId`; ownership da política `mode=cancel` comprovado contra terceira sessão CDP.
- Os três pickers FSA, em origem segura/gesto de usuário, produziram eventos `openFile`, `saveFile`, `directory` e as Promises terminaram em `AbortError`.
- Navegação após prova por proxy DNS-pinado, cleanup do perfil e encerramento limpo passaram.
- Artifact #18165615174; SHA-256 `9847c4ccba083f1ed01ecca90c5a2c7ff74dd109e28d2708e4ea7c125094a953`; relatório `07_STATE/EVIDENCE/M0012/CI-RUN-52565732733-CANARY162-FSA-PICKERS-2026-12-29.md`.

**Limite:** Canary Preview 162 foi testado só no Windows Server 2022 x64. Não prova Windows 11 ARM64/target x64 nem Evergreen/Stable de produção. Não integrar a branch experimental divergente inteira, não trocar o runtime de produção por Preview e não enfraquecer o gate.

## Próxima ação
Crie branch de pesquisa a partir do HEAD atualizado da integração e workflow específico para `windows-11-arm`. Instale/selecione par Edge Canary + WebView2 Preview **x64** da mesma versão 162; valide Authenticode Microsoft, arquitetura e runtime incorporado. Use Rust 1.100.1 + target x64, MSVC host ARM64/target x64 (`VsDevCmd -arch=x64 -host_arch=arm64`). Recompile e execute a mesma prova: ownership CDP, evento browser-process, os três FSA pickers, proxy DNS-pinado, navegação após prova, screenshot, cleanup. Mantenha o job Evergreen existente sem alteração e fail-closed. Se Preview passar em Win11, R6 ainda exige caminho de suporte seguro no Evergreen/Stable de produção ou decisão humana formal e aprovada; não promover por inferência.

## Riscos e decisões
- R2: worker DNS contido por deadline/permit único, mas `ToSocketAddrs` não é cancelável à força; manter residual.
- R5 OPEN: titular deve decidir licença dos quatro crates Capri (`capri-desktop`, `capri-domain`, `capri-application`, `capri-infrastructure`); não inferir.
- R6 OPEN/BLOCKED: Preview positivo no Server 2022 x64, falta Windows 11 ARM64 e Evergreen/Stable.
- R8 parcialmente mitigado, residual DNS.
- CR-0001 DRAFT/AWAITING HUMAN DECISION; FR-014 permanece Must.
- B-008 GATED: sem `tools/call`, `resources/read`, OAuth/bearer, STDIO, browser pessoal ou grants Sensitive/Destructive.
- DEC-020: MCP Streamable HTTP controlado, sem OAuth/bearer, STDIO ou execução automática; tools requerem revisão e enforcement local (ToolDispatcher, Policy Engine, approval broker e audit).

Não marcar M0012 DONE, não mover PR #32 para Ready, não mesclar, fechar PR, publicar release, alterar baseline ou `main` sem aprovação humana. Ao atualizar, revisar diff/CI/artefatos e manter CURRENT_CONTEXT, PROJECT_STATE, MISSION_BOARD, RISK_REGISTER, handoff e este prompt coerentes.
