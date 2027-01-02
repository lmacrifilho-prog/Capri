# Prompt de continuidade — Capri — M0013 — 2027-01-02

## Fonte de verdade

Use exclusivamente `lmacrifilho-prog/Capri`. Não consulte nem use `macrifilho13-netizen/Capri`.

- Branch: `mission/M0013-uia-read-only-inspection`.
- Código validado: `d9eb02b087f00cc87e6946ae8254b692e7a89b9b`.
- Main: `4940282a88f95b113654cf379df26d96cdd484f2`, inalterada.
- PR #42: aberta, Draft, não mesclada; base `mission/M0013-computer-use-read-only-isolated`.
- Runs atuais: #2066 push Windows x64 SUCCESS; #2067 pull_request Windows x64 SUCCESS + Windows 11 GUI SUCCESS.
- Evidência consolidada: `07_STATE/EVIDENCE/M0013/CI-RUN-2066-2067-2027-01-02.md`.
- Handoff: `07_STATE/HANDOFFS/HANDOFF_M0013_CI_2066_2067_2027-01-02.md`.

## Estado da missão

M0013 IN_PROGRESS; 0/6 AC PASS, 6/6 NOT_VERIFIED. M0003, M0004 e M0009 DONE; M0012 não é dependência. Não reabrir missões concluídas.

CI atual passou: 320 testes do workspace, 0 falhas, 2 ignored; integração real com Ollama passou; UIA live observou 19 elementos; WGC live no Windows 11 retornou um frame 1026×752 BGRA8 / 3.086.208 bytes. Observer read-only ocorreu em processo separado dos processos de screenshot/navegação. Guard de arquitetura passou.

## Próximas ações

1. **R11 — WGC resize allocation bound:** evidência complementar em `07_STATE/EVIDENCE/M0013/R11-BOUNDED-WGC-FRAMEPOOL-RESEARCH-2027-01-02.md`. `windows-capture 2.1.0` recria o pool automaticamente antes do callback da Capri. xcap 0.11.0 demonstra um ciclo manual, mas não limita o novo tamanho antes da próxima criação; também usa cursor-disable best-effort e unsafe interno, portanto não é substituto pronto. A direção técnica recomendada é validar `item.Size()` antes do pool inicial e cada `ContentSize` antes de qualquer `Recreate`, usando checked arithmetic para BGRA8 e retornando erro explícito/fail-closed quando exceder o limite. Manter opções de privacidade obrigatórias; não truncar/downsample silenciosamente. Qualquer fork/patch depende de auditoria R9, revisão de licença/origem e preservação de `forbid(unsafe_code)` nos crates Capri first-party. O limite deve ser descrito como teto dos bytes/dimensões solicitados ao pool, sem alegar controle do overhead interno do driver. Não alterar dependência crítica nem implementar a mudança antes de registrar a decisão técnica necessária.
2. **R7 — Cargo.lock:** Cargo gerou o mesmo lock em #2066/#2067 (169.346 bytes; SHA-256 `0a877e3117fa0c1281067745d756dd0fc3057b64feeb80ae45a033417829e267`). O arquivo versionado ainda é antigo. Incorporar o artefato autêntico de forma controlada e executar CI `--locked`. Não editar versões/checksums manualmente.
3. **R9 — supply chain:** concluir auditoria transitiva de licenças, advisories, manutenção, origem e SBOM.
4. **R5:** incluir fixture real de controle password para comprovar que getters de AutomationId/Name não são chamados.
5. Produzir/avaliar evidências individuais AC-M0013-01..06. Não converter CI agregado automaticamente em PASS.

## Riscos atualizados

- R1 CLOSED: matriz de runners validada; WGC live em Windows 11, Server 2022 UIA-only/fail-closed.
- R2 CLOSED: observer process isolado de screenshot/navegação.
- R6 CLOSED: guard UIA vendor revalidado no #2067.
- R10 CLOSED: cópia BGRA row-by-row já validada.
- R5 mitigado em código, fixture real pendente.
- R7, R9, R11 OPEN.

## Restrições

Preservar Rust + GPUI, camadas, Policy Engine, deny-by-default e fail-closed. Não introduzir `unsafe`, execução arbitrária de scripts, input, foco, clique, teclado, mouse ou API mutável em OBSERVE. Não enfraquecer guardas. Não alterar `main`, não mesclar, não publicar, não alterar acesso/branch protection e não mover PR #42 de Draft.
