# Quadro de missões — M0003 em revisão

**Atualizado em:** 2026-12-14  
**Branch integrada da M0002:** mission/M0002-requirements-baseline
**Branch da M0003:** mission/M0003-architecture-reference
**HEAD verificado de main:** b7288368d53eeb72cc72c6b7be70b75e6a47ee80  
**M0001:** DONE — 100% (6/6 PASS).  
**M0002:** DONE — 7/7 PASS; PR #4 integrada e verificada em main.
**M0003:** IN_REVIEW — 7/7 PASS documental; arquitetura e ADRs preparados; PR em revisão, merge depende de aprovação específica.

| ID | Fase | Estado | Progresso documental | Dependências | Observação |
|---|---|---|---:|---|---|
| M0001 | P00 | DONE | 100% | — | Diagnóstico concluído; PR #2/#3 integradas |
| M0002 | P00 | DONE | 100% (7/7 PASS) | M0001 DONE | Baseline CAPRI-1.0-RB-0.1 aprovada por DEC-012; PR #4 integrada em main; closeout em EVIDENCE/M0002/CLOSEOUT.md |
| M0003 | P00 | IN_REVIEW | 100% documental (7/7 PASS) | M0002 DONE | Arquitetura C4, quatro crates, contracts, threat model, storage, Windows/UIA e ADRs; PR em revisão |
| M0004 | P01 | BLOCKED | 0% | M0003 | Ambiente |
| M0005 | P01 | BLOCKED | 0% | M0004 | Fundação GPUI |
| M0006 | P02 | BLOCKED | 0% | M0005 | Shell |
| M0007 | P02 | BLOCKED | 0% | M0005, M0003 | Providers |
| M0008 | P02 | BLOCKED | 0% | M0006, M0007 | Conversação |
| M0009 | P03 | BLOCKED | 0% | M0003, M0008 | Tools |
| M0010 | P03 | BLOCKED | 0% | M0009 | Skills |
| M0011 | P03 | BLOCKED | 0% | M0009, M0010 | Agents/tasks |
| M0012 | P03 | BLOCKED | 0% | M0009, M0011 | Browser/MCP |
| M0013 | P04 | BLOCKED | 0% | M0003, M0004, M0009 | Computer Use read-only |
| M0014 | P04 | BLOCKED | 0% | M0013, M0011 | Computer Use controlado |
| M0015 | P04 | BLOCKED | 0% | M0006, M0011, M0013 | Painel |
| M0016 | P05 | BLOCKED | 0% | M0002, M0007, M0008 | Voz/avatar |
| M0017 | P06 | BLOCKED | 0% | M0012, M0014, M0015, M0016 | QA/security |
| M0018 | P06 | BLOCKED | 0% | M0004, M0005, M0017 | Distribuição |
| M0019 | P06 | BLOCKED | 0% | M0018 | Release |

## Regras de leitura

- DONE exige critérios e entregáveis concluídos; não significa que Capri 1.0 esteja implementada.
- A porcentagem documental é separada da implementação funcional.
- Propostas em OPEN_PRODUCT_DECISIONS.md não são decisões aprovadas.
- M0002 só passa a DONE após a integração autorizada da PR #4 e verificação do estado resultante em main; condição satisfeita em e401f4e46dfcb754f5b3b8429025d1525c8d2314.
- READY significa dependências satisfeitas, não autorização automática para começar; exigir instrução explícita do usuário.
- M0004 permanece BLOCKED até M0003 DONE; integração de M0003 requer aprovação humana específica.
- READY/IN_REVIEW não autoriza iniciar missão futura; exigir instrução explícita do usuário.
- Não iniciar automaticamente missão futura.
