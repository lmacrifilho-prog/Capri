# Registro de handoffs entre chats

Esta pasta contém o histórico persistente das transferências de contexto. Cada arquivo documenta uma missão concluída, interrompida ou bloqueada e o contexto transferido ao novo chat.

## Regras

- Criar um arquivo por transição significativa, usando nome como `HANDOFF_M0001_TO_M0002.md`.
- Para retomada da mesma missão, usar `HANDOFF_M0004_RESUME_01.md`, `..._02.md` etc.
- Não sobrescrever handoffs antigos; são registros históricos.
- A fotografia mais atual deve estar em `../CURRENT_CONTEXT.md`.
- O prompt pronto para colar no chat seguinte deve estar em `../../09_PROMPTS/NEXT_SESSION_PROMPT.md`.
- O registro deve seguir `../../08_TEMPLATES/HANDOFF_TEMPLATE.md`.
- Não armazenar tokens, credenciais, cookies, segredos ou dados pessoais desnecessários.
- Handoffs não substituem evidências por critério. Eles apenas apontam para elas.

## Histórico

| Handoff | Tipo | Missão de origem | Missão de destino | Data | Estado |
|---|---|---|---|---|---|
| Baseline inicial | Estado inicial | — | M0001 | 2026-12-14 | Preparado; nenhuma missão executada nessa transição |
| HANDOFF_M0002_RESUME_01_2026-12-14.md | Resume / IN_REVIEW | M0002 | M0002 | 2026-12-14 | Registro histórico anterior à integração da PR #4 |
| HANDOFF_M0002_CLOSEOUT_01_2026-12-14.md | MISSION_COMPLETE | M0002 | M0003 | 2026-12-14 | PR #4/#5 integradas; M0002 7/7 PASS |
| HANDOFF_M0003_REVIEW_01_2026-12-14.md | MISSION_IN_PROGRESS / IN_REVIEW | M0003 | M0003 | 2026-12-14 | Arquitetura documental pronta; 7/7 PASS; aguardando revisão e merge autorizado |
| HANDOFF_M0003_CLOSEOUT_01_2026-12-15.md | MISSION_COMPLETE | M0003 | M0004 | 2026-12-15 | PR #7 integrada em main; M0003 DONE 7/7 PASS documental |
| HANDOFF_M0004_REVIEW_01_2026-12-15.md | MISSION_INCOMPLETE / IN_REVIEW | M0004 | M0004 | 2026-12-15 | 6/6 AC PASS; PR #8 OPEN; run #5 push e run #8 pull_request SUCCESS; M0005 não iniciada |
