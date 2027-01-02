# M0013 — composição GPUI do observador read-only (2027-01-02)

## Escopo deste incremento

- Branch: `mission/M0013-local-observer-gpui`, baseada no HEAD `5a186d719fc4d009284d17e4c7f19715215ee6be` da branch M0013 principal.
- PR de integração: Draft empilhada sobre `mission/M0013-uia-read-only-inspection`; depende da PR #42 e não altera `main`.
- Composição: `ApplicationRuntime` possui estado explícito `NotConfigured/Ready/Unavailable` para `ReadOnlyDesktopService`. O bootstrap Windows tenta iniciar `WindowsReadOnlyDesktopAdapter` uma única vez; falha registra `Unavailable`, sem fallback.
- UI: a rota Computer Use enumera janelas e inspeciona árvore UIA somente após ação explícita. O adapter roda via `background_executor`, com timeout de 8 s; renderização não chama o adapter.
- A tela apresenta label sintético de processo/PID/dimensão e tipo/profundidade de controle; não renderiza AccessibleName/AutomationId.
- Nenhum snapshot é conectado ao provider, modelo, histórico, armazenamento, ferramentas ou orquestração.
- Ao sair/trocar de rota, a view limpa a lista/árvore e incrementa uma geração para rejeitar resultados assíncronos obsoletos. Campos textuais dos snapshots Domain são zeroizados em `Drop`.
- Captura WGC não é exposta enquanto R11/CR-0001 não tiver solução aprovada e validada. OCR permanece não implementado.

## Limites de aceitação

- Esta é uma alteração de código proposta. Rustfmt, Clippy, testes workspace e smoke Windows precisam passar na CI desta branch.
- AC-M0013-04 permanece `NOT_VERIFIED`: a UI local evita encaminhamento ao provider por construção, mas faltam testes end-to-end de logs/persistência/provider e ciclo de vida no runner.
- AC-M0013-01 permanece `NOT_VERIFIED`: falta fixture com fingerprint/event log before/after independente.
- R5 (fixture password), R7 (lockfile versionado), R9 (auditoria supply-chain completa) e R11 (FramePool resize) continuam abertos.
- `zeroize` cobre campos textuais dos snapshots Domain no Drop; não representa apagamento forense de cópias internas de GPUI/OS nem de memória do driver.

## Testes adicionados

- Application: composição e estados de disponibilidade do serviço read-only.
- GPUI state: limpeza dos snapshots e invalidação de resultados assíncronos quando a rota é abandonada.
