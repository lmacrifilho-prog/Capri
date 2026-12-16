# Quadro de missões — M0001 em revisão

**Atualizado em:** 2026-12-14  
**Branch com esta atualização:** mission/M0001-repository-diagnostic  
**Base:** 87746ec1822ac9d6ae9d87d529ceab2cfd3a5710  
**Progresso local M0001:** 100% (6/6 critérios PASS)  
**Progresso global do roadmap:** 0,0%; nenhuma missão está marcada DONE. M0001 tem critérios completos, mas segue IN_REVIEW até a revisão humana da PR.

| ID | Fase | Estado | Local % | Dependências | Observação |
|---|---|---:|---:|---|---|
| M0001 | P00 | IN_REVIEW | 100% | — | 6/6 AC PASS no escopo aprovado por DEC-011; working tree local continua NOT_VERIFIED e fora do AC-02 |
| M0002 | P00 | BLOCKED | 0,0% | M0001 | Requisitos; não iniciar |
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

- M0001 está IN_REVIEW; os 100% representam os seis critérios aprovados, não conclusão ou liberação automática de dependências.
- AC-M0001-02 foi formalmente revisado e aprovado no escopo remoto pela DEC-011; o estado local continua explicitamente NOT_VERIFIED.
- M0002 só poderá ser READY depois de M0001 DONE, conforme evidência e DAG.
- O global permanece 0,0% enquanto nenhuma missão estiver marcada DONE.
- A branch main não recebeu estas alterações; esta fotografia está em branch para revisão humana.
