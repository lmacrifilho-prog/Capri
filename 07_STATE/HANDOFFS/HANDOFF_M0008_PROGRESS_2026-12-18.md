# Handoff — M0008 concluída — 2026-12-18

## Estado remoto

- Repo: https://github.com/lmacrifilho-prog/Capri
- Branch: `mission/M0008-conversation-context-history`
- Main/base: `4940282a88f95b113654cf379df26d96cdd484f2` — sem alteração da M0008.
- HEAD de implementação validado: `1f1de18dce5a152aa6ebb6f7d761e53c043de37c`.
- PR #7: aberta, Draft, não mesclada.
- M0008: **DONE — 7/7 AC PASS**.
- Working tree local: NOT_VERIFIED.
- M0006/M0007 DONE e integradas; M0009 não iniciada.

## Entrega

Domain/Application de conversa, ContextSnapshot, cancelamento, SQLite, adapter local Ollama NDJSON e interface GPUI com histórico/composer/status/perfil, renomear e excluir. A renomeação preserva rascunho/cursor. Exclusão é transacional, com cascade, bloqueio Streaming e confirmação. DEC-017 aprovou retenção, exclusão, ausência de backup/sync gerenciados, ausência de criptografia própria adicional e sem anexos. DEC-018 resolveu seleção de perfil Ready após startup sem hot-swap durante geração.

## Validação

- CI #505: https://github.com/lmacrifilho-prog/Capri/actions/runs/50382768222; 2/2 SUCCESS no HEAD `1f1de18dce5a152aa6ebb6f7d761e53c043de37c`.
- Windows x64 job `155439768204`: 145 testes de workspace + smoke toolchain; fmt, Clippy e release build.
- Windows 11 job `155439769133`: 145 testes, smoke janela, capturas e upload.
- Artifact ID 17265167584: https://github.com/lmacrifilho-prog/Capri/actions/runs/50382768222/artifacts/17265167584.
- Fichas AC-01..07, CI report e renomeação em `07_STATE/EVIDENCE/M0008/`.

## Limitações abertas

Ollama real não testado; composer GPUI não testado manualmente; sem orçamento numérico de tokens; sem disk-full/power-loss real ou latência quantitativa; sem Windows 10 22H2 / Windows x64 gráfico nativo nesta CI. Riscos M0008-R2/R3/R4 OPEN, R5 mitigado com limitações, R6 aceito por DEC-017.

Próximo passo: revisão do diff/PR #7. Manter Draft até autorização humana de merge. Não alterar main nem iniciar M0009 sem autorização.
