# Quadro de missões — M0004 em revisão

**Atualizado em:** 2026-12-15  
**Branch integrada da M0002:** mission/M0002-requirements-baseline  
**Branch integrada da M0003:** mission/M0003-architecture-reference  
**Branch de sincronização do closeout:** mission/M0003-closeout  
**HEAD verificado de main:** 3eab8a08f6e625ab51f4b0dee51218b7e3ca8ccc
**Branch ativa M0004:** mission/M0004-windows-reproducible  
**M0001:** DONE — 100% (6/6 PASS).  
**M0002:** DONE — 7/7 PASS.  
**M0003:** DONE — 7/7 PASS documental; PR #6 mesclada e verificada em main.  
**M0004:** IN_REVIEW — 6/6 PASS; correção de bootstrap Rust validada nos eventos push e pull_request; PR #8 aberta, sem merge.

| ID | Fase | Estado | Progresso documental | Dependências | Observação |
|---|---|---|---:|---|---|
| M0001 | P00 | DONE | 100% | — | Diagnóstico concluído; PR #2/#3 integradas |
| M0002 | P00 | DONE | 100% (7/7 PASS) | M0001 DONE | Baseline CAPRI-1.0-RB-0.1 aprovada; PR #4/#5 integradas |
| M0003 | P00 | DONE | 100% documental (7/7 PASS) | M0002 DONE | Arquitetura C4, quatro crates, contratos, threat model, storage, Windows/UIA e ADRs; PR #6 integrada no commit 83ad6ad7bd0ab062a4dfc764822f6f8968c48247 |
| M0004 | P01 | IN_REVIEW | 100% (6/6 PASS) | M0003 DONE | CI revalidada: runs #13/#14 no commit corretivo e #15/#16 após sincronização documental, todos SUCCESS; PR aberta, merge aguarda autorização |
| M0005 | P01 | BLOCKED | 0% | M0004 | Fundação GPUI; liberar somente após M0004 DONE/merge |
| M0006 | P02 | BLOCKED | 0% | M0005 | Shell |
| M0007 | P02 | BLOCKED | 0% | M0005, M0003 | Providers; M0003 satisfeita, M0005 pendente |
| M0008 | P02 | BLOCKED | 0% | M0006, M0007 | Conversação |
| M0009 | P03 | BLOCKED | 0% | M0003, M0008 | Tools; M0003 satisfeita, M0008 pendente |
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
- READY significa dependências satisfeitas, não autorização automática para começar; exigir instrução explícita do usuário.
- M0004 foi iniciada por autorização explícita e está IN_REVIEW; merge continua exigindo autorização humana específica.
- READY/IN_REVIEW não autoriza iniciar missão futura; exigir instrução explícita do usuário.
- Não iniciar automaticamente missão futura.
