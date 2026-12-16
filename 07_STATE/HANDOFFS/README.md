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
| HANDOFF_M0002_CLOSEOUT_01_2026-12-14.md | MISSION_COMPLETE | M0002 | M0003 (READY; não iniciada) | 2026-12-14 | PR #4 integrada; 7/7 PASS; main verificada no commit e401f4e46dfcb754f5b3b8429025d1525c8d2314 |
