# Quadro de missões — encerramento M0001

**Atualizado em:** 2026-12-14  
**Branch com esta atualização:** mission/M0001-closeout  
**Base:** b9ebbb4d28e12b7018e58d2079afd39b888fd7bf  
**M0001:** DONE — 100% (6/6 critérios PASS).

| ID | Fase | Estado | Local % | Dependências | Observação |
|---|---|---:|---:|---|---|
| M0001 | P00 | DONE | 100% | — | Diagnóstico concluído e integrado em main pela PR #2; DEC-011 aplicada |
| M0002 | P00 | BLOCKED | 0,0% | M0001 | Dependência satisfeita; não iniciar sem instrução explícita do usuário |
| M0003 | P00 | BLOCKED | 0,0% | M0002 | Arquitetura |
| M0004 | P01 | BLOCKED | 0,0% | M0003 | Ambiente |
| M0005 | P01 | BLOCKED | 0,0% | M0004 | Fundação GPUI |
| M0006 | P02 | BLOCKED | 0,0% | M0005 | Shell |
| M0007 | P02 | BLOCKED | 0,0% | M0005, M0003 | Providers |
| M0008 | P02 | BLOCKED | 0,0% | M0006, M0007 | Conversação |
| M0009 | P03 | BLOCKED | 0,0% | M0003, M0008 | Tools |
| M0010 | P03 | BLOCKED | 0,0% | M0009 | Skills |
| M0011 | P03 | BLOCKED | 0,0% | M0009, M0010 | Agents/tasks |
| M0012 | P03 | BLOCKED | 0,0% | M0009, M0011 | Browser/MCP |
| M0013 | P04 | BLOCKED | 0,0% | M0003, M0004, M0009 | Computer Use read-only |
| M0014 | P04 | BLOCKED | 0,0% | M0013, M0011 | Computer Use controlado |
| M0015 | P04 | BLOCKED | 0,0% | M0006, M0011, M0013 | Painel |
| M0016 | P05 | BLOCKED | 0,0% | M0002, M0007, M0008 | Voz/avatar |
| M0017 | P06 | BLOCKED | 0,0% | M0012, M0014, M0015, M0016 | QA/security |
| M0018 | P06 | BLOCKED | 0,0% | M0004, M0005, M0017 | Distribuição |
| M0019 | P06 | BLOCKED | 0,0% | M0018 | Release |

## Regras de leitura

- DONE significa critérios e entregáveis da missão concluídos; não significa que a Capri 1.0 esteja implementada.
- M0001 concluiu diagnóstico remoto, documentação, evidências e integração em main. A working tree local permanece NOT_VERIFIED.
- M0002 está com a dependência M0001 satisfeita, mas sua execução está suspensa até instrução explícita do usuário.
- Não iniciar automaticamente missões futuras.
