# PROMPT DE CONTINUIDADE — CAPRI / M0012

Continue exclusivamente a missão M0012 no repositório oficial `lmacrifilho-prog/Capri`.

## Regra de continuidade

Antes de qualquer escrita, confirme via GitHub a branch/HEAD, PR #32, `main`, execuções Actions, artifacts e os SHAs dos arquivos. Não presuma que runs pendentes ainda correspondem ao HEAD atual. Não repita ações não idempotentes sem verificar os efeitos anteriores.

## Documentos obrigatórios

Leia integralmente `AGENTS.md`, `AI_RULES.md`, `README.md`, `QUICK_REFERENCE.md`, governança/DoD/security/human approvals/decision log, requisitos/traceability, arquitetura MCP/Browser, roadmap/gates, `CURRENT_CONTEXT.md`, `PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md`, `BACKLOG.md`, a missão M0012, handoff mais recente e evidências M0012.

## Estado confirmado no último handoff (revalidar)

- Branch: `integration/M0012-browser-supply-chain`.
- PR #32: Draft/open/não mesclada; base `mission/M0012-discovery-integration`.
- HEAD de código da PR: `40f2f04d7f76ec2473d2255af3e14bed7ef73257`; Cargo.lock blob SHA `068c3f5d38cdfa1ea320cf9e70643ae2eb13d904`.
- `main`: `4940282a88f95b113654cf379df26d96cdd484f2`, intocada.
- M0012 `IN_PROGRESS / NOT_READY_FOR_DONE`; 7/7 AC PASS apenas no slice MCP. FR-014 Browser/R6 continua Must e OPEN/BLOCKED.
- DNS Browser e MCP compartilham `shared_dns_resolution_gate()`, um worker process-wide. Timeout não libera a vaga enquanto worker bloqueante permanece. Browser testa empty/dedup/32/33. R2/R8 são residuais porque o resolver do SO não pode ser cancelado à força.
- Canary/Preview 162 passou em Windows 11 ARM64 com os três FSA pickers cancelados; isso não prova Evergreen/Stable.
- Stable 159.0.4402.78 está no workflow isolado [#52870849641](https://github.com/lmacrifilho-prog/Capri/actions/runs/52870849641). O job instala Evergreen, configura Capri como único proprietário de `cancel=true`, usa uma segunda sessão CDP read-only para observar e testa HTML `input[type=file]` + `showOpenFilePicker` + `showSaveFilePicker` + `showDirectoryPicker`. Cada FSA API precisa emitir o evento legado esperado e rejeitar com `AbortError` e mensagem exata. Na última consulta, o job ainda estava em fmt/lint/test/build; nenhum resultado funcional.
- **Não equiparar** legacy `cancel=true` renderer a `mode="cancel"` browser-process. Mesmo PASS de Stable legado requer análise de segurança/arquitetura e não fecha FR-014 automaticamente.
- Remediação supply chain [#52869045330](https://github.com/lmacrifilho-prog/Capri/actions/runs/52869045330) concluiu 3/3 SUCCESS: audit RustSec com `zbus`/`zbus_macros` 6.11.1, 4 SBOMs CycloneDX 1.6, Windows x64 workspace/tests/Release, 139 infra tests, real Ollama, window lifecycle e compilação AVIF. Commit fonte `5c7334c` altera só Cargo.lock; blob validado foi aplicado à PR por commit `40f2f04`. Evidência: `07_STATE/EVIDENCE/M0012/ZBUS-LOCKFILE-REMEDIATION-2026-12-31.md`.
- CI integrada no HEAD corrigido [#52872680126](https://github.com/lmacrifilho-prog/Capri/actions/runs/52872680126) e feature graph [#52872680241](https://github.com/lmacrifilho-prog/Capri/actions/runs/52872680241); consultar status atual, runs mais novas substituem as antigas.
- R5 OPEN: quatro crates Capri sem license declarada (`capri-desktop`, `capri-domain`, `capri-application`, `capri-infrastructure`); somente titular decide, não inferir.
- CR-0001 DRAFT/AWAITING HUMAN DECISION; B-008 GATED, sem tools remotas, OAuth/bearer, STDIO, browser pessoal ou grants Sensitive/Destructive.

## Próximas ações prioritárias

1. Consultar status e job steps de CI #52872680126 (ou run mais recente no HEAD atual). Confirmar RustSec audit, quatro SBOMs, Windows x64, Windows 11 GUI/Evergreen e feature graph. Corrigir falhas reais da cópia atual sem misturar conclusões de runs supersedidas.
2. Consultar Stable #52870849641; confirmar se o build passou e o probe chegou a executar. Se completou, inspecionar artifact (runtime identity, embedded schema, file chooser policy/event, HTML probe, FSA probes, screenshot, proxy e cleanup). Distinguir HTML de cada FSA API. Se qualquer picker não for cancelado com os dados exatos, manter Browser fail-closed e arquivar a falha.
3. Mesmo que Stable `cancel=true` passe, analisar se a proteção renderer/legacy satisfaz o limite de segurança exigido para Capri 1.0. Não declarar equivalência a `mode="cancel"` browser-process sem revisão do protocolo/código e decisão atualizada. Não alterar gate de produção somente por teste experimental.
4. Se PR CI passar, ainda reconciliar PR chain, R5, R2/R8, FR-014/R6 e CR-0001. Não fechar M0012 até DoD completo e decisão humana.
5. Manter snapshots, board, handoff, prompt, missão e risk register sincronizados.

## Restrições

- Não alterar `main`, mesclar PR #32, marcar Ready, fechar PR, publicar release ou aceitar risco/advisory sem aprovação humana explícita aplicável.
- Não promover AC/R2/R5/R6/R8 para PASS sem evidência correspondente.
- Manter Browser fail-closed se runtime não provar a política; não relaxar TLS, proxy, DNS pinning ou autorização.
- Não assumir que `cancel=true` é substituto de `mode=cancel`.
- Não preencher licenças dos quatro crates internos sem decisão do titular.
- Continuar exclusivamente M0012; não iniciar M0013 antes de M0012 DONE.

