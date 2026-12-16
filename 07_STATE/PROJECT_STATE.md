# Estado persistente do projeto Capri

**Versão do playbook:** 2.1.0  
**Data da atualização:** 2026-12-14  
**Fase atual:** P00 — Descoberta e controle  
**Missão ativa:** nenhuma  
**Última missão concluída:** M0001 — DONE  
**Implementação funcional confirmada:** 0,0%  
**Branch principal:** main  
**HEAD de main:** b9ebbb4d28e12b7018e58d2079afd39b888fd7bf  
**PR de encerramento da M0001:** #2 — MERGED  
**PR de fechamento:** pendente de revisão e merge.

## Decisões vigentes

- Aplicação desktop Capri até 1.0.
- Rust + GPUI.
- ChatGPT no navegador como interface de desenvolvimento.
- Repositório privado macrifilho13-netizen/Capri.
- Branch por missão, PR e merge somente com aprovação humana.
- Windows 10 22H2 como alvo de compatibilidade; Windows 11 secundário, com risco de suporte.
- Painel próprio de desenvolvimento/operação integrado.
- Playbook exclusivamente Markdown.
- DEC-011: AC-M0001-02 avalia a preservação do estado remoto GitHub. Working tree local permanece NOT_VERIFIED e não é declarada limpa.

## Estado remoto do produto

| Área | Estado observado |
|---|---|
| Repositório | Privado, acessível via integração GitHub |
| Branch main | HEAD b9ebbb4d28e12b7018e58d2079afd39b888fd7bf |
| Snapshot auditado | 123 Markdown; 13 diretórios |
| Código Rust / Cargo | Não encontrado no snapshot auditado |
| GPUI app | Não encontrada no snapshot auditado |
| Build e testes de aplicação | Não identificados |
| GitHub Actions | Nenhum workflow encontrado no snapshot auditado |
| Working tree local | NOT_VERIFIED |
| Providers, conversa, tools, skills e agents | Não implementados no snapshot auditado |
| Browser/MCP | Não implementados no snapshot auditado |
| Computer Use | Não implementado no snapshot auditado |
| Painel | Requisito aprovado; implementação não encontrada |

## Estado das missões

- M0001: DONE — 6/6 critérios PASS; documentação integrada em main pela PR #2.
- M0002: BLOCKED / não iniciada — dependência M0001 satisfeita, mas aguarda instrução explícita do usuário.
- M0003–M0019: BLOCKED pelas dependências da DAG e pela não autorização de início.

## Riscos e limitações

1. Working tree local e alterações não publicadas permanecem NOT_VERIFIED; antes de qualquer modificação futura, obter baseline explícita.
2. Estratégia de suporte/segurança para Windows 10 22H2, ESU/LTSC e Windows 11.
3. GPUI pré-1.0 requer versão/revisão fixada.
4. Segurança, credenciais, tools/agents, Computer Use, storage, supply chain e distribuição permanecem riscos de produto.
5. Snapshot auditado não contém CI ou testes de aplicação; sua definição é trabalho de missão futura.

## Histórico

| Data | Alteração | Evidência |
|---|---|---|
| 2026-12-14 | Diagnóstico remoto M0001 concluído | 07_STATE/EVIDENCE/M0001/DIAGNOSTIC_REPORT.md |
| 2026-12-14 | DEC-011 aprovada e aplicada | 01_GOVERNANCE/DECISION_LOG.md |
| 2026-12-14 | PR #2 mesclada; M0001 declarada DONE | b9ebbb4d28e12b7018e58d2079afd39b888fd7bf |

