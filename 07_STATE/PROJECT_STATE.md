# Estado persistente do projeto Capri

**Versão do playbook:** 2.1.0  
**Data da atualização:** 2026-12-14  
**Fase atual:** P00 — Descoberta e controle  
**Missão ativa:** M0003 — Arquitetura de referência e decisões técnicas (IN_REVIEW)  
**Última missão concluída:** M0002 — DONE (M0001 também DONE)  
**M0002:** DONE — 7/7 critérios PASS; PR #4 e PR #5 integradas e verificadas
**M0003:** IN_REVIEW — 7/7 critérios PASS documental; branch de missão e PR em revisão  
**Baseline aprovada:** CAPRI-1.0-RB-0.1 — ratificada por DEC-012 (2026-12-14)  
**Implementação funcional confirmada:** 0,0%  
**Branch principal:** main  
**HEAD atual verificado de main após PR #5:** b7288368d53eeb72cc72c6b7be70b75e6a47ee80  
**Branch da missão concluída:** mission/M0002-requirements-baseline
**Branch de sincronização documental do encerramento:** mission/M0002-closeout
**Branch da M0003:** mission/M0003-architecture-reference

## Decisões vigentes

- Aplicação desktop Capri até 1.0.
- Rust + GPUI.
- ChatGPT no navegador como interface de desenvolvimento.
- Repositório privado macrifilho13-netizen/Capri.
- Branch por missão, PR e merge somente com aprovação humana.
- Windows 10 22H2 como alvo de compatibilidade; Windows 11 secundário, com risco de suporte (DEC-006).
- Painel próprio de desenvolvimento/operação integrado.
- Playbook exclusivamente Markdown.
- DEC-011: AC-M0001-02 avalia preservação do estado remoto GitHub; working tree local segue NOT_VERIFIED.
- DEC-012 registra a aprovação da baseline; detalhes de implementação listados em `OPEN_PRODUCT_DECISIONS.md` continuam pendentes e não foram tacitamente escolhidos.

## Estado remoto do produto após M0001

| Área | Estado observado no snapshot auditado |
|---|---|
| Repositório | Privado, acessível via integração GitHub |
| Código Rust / Cargo | Não encontrado |
| Aplicação GPUI | Não encontrada |
| Build/testes de aplicação | Não identificados |
| GitHub Actions | Nenhum workflow encontrado |
| Providers, conversa, tools, Skills, agents | Não implementados no snapshot auditado |
| Browser/MCP | Não implementados no snapshot auditado |
| Computer Use | Não implementado no snapshot auditado |
| Painel | Requisito aprovado; implementação não encontrada |
| Working tree local original | NOT_VERIFIED |

## Estado das missões

- M0001: DONE — 6/6 critérios PASS; PR #2 e PR #3 integradas em main.
- M0002: DONE — baseline aprovada; AC-M0002-01..07 PASS; PR #4 integrada em main (commit e401f4e46dfcb754f5b3b8429025d1525c8d2314).
- M0003: IN_REVIEW — 7/7 critérios PASS documental; arquitetura e ADRs preparados na branch mission/M0003-architecture-reference; PR em revisão/aguardando integração autorizada.
- M0004–M0019: BLOCKED pelas dependências ainda não concluídas; nenhuma iniciada.

## Riscos e limitações

1. Working tree local e alterações não publicadas permanecem NOT_VERIFIED.
2. Windows 10 22H2 exige comunicação precisa de lifecycle/ESU e decisão de release.
3. GPUI pré-1.0 requer revisão e pin em missão de arquitetura/fundação.
4. Segurança, credenciais, tools/agents, Computer Use, storage, supply chain e distribuição permanecem riscos de produto.
5. Snapshot auditado não contém CI ou testes de aplicação.
6. Decisões materiais da baseline permanecem pendentes em OPEN_PRODUCT_DECISIONS.md.
7. ADR-CAPRI-016 mantém criptografia adicional, retenção e backup como decisões PROPOSED do responsável de produto.
8. Os contratos arquiteturais ainda não foram implementados nem testados em runtime.

## Histórico

| Data | Alteração | Evidência |
|---|---|---|
| 2026-12-14 | M0001 diagnóstico remoto concluído | 07_STATE/EVIDENCE/M0001/DIAGNOSTIC_REPORT.md |
| 2026-12-14 | DEC-011 aprovada e aplicada | 01_GOVERNANCE/DECISION_LOG.md |
| 2026-12-14 | PR #2 e PR #3 mescladas; M0001 DONE | 6ad03478ae23a64c860ed96446a3ef36ee9e7c99 |
| 2026-12-14 | M0002 iniciada; baseline v0.1 preparada | 07_STATE/EVIDENCE/M0002/ACCEPTANCE_MATRIX.md |
| 2026-12-14 | Usuário aprovou AC-M0002-07; baseline ratificada por DEC-012 | 01_GOVERNANCE/DECISION_LOG.md |
| 2026-12-14 | PR #4 mesclada e main verificada; M0002 concluída (7/7 PASS) | e401f4e46dfcb754f5b3b8429025d1525c8d2314 |
| 2026-12-14 | PR #5 mesclada; estado da M0002 sincronizado; main HEAD b7288368d53eeb72cc72c6b7be70b75e6a47ee80 | GitHub |
| 2026-12-14 | M0003 iniciada; arquitetura documental, ADRs e evidências 7/7 preparados | mission/M0003-architecture-reference |
