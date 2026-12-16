# Estado persistente do projeto Capri

**Versão do playbook:** 2.1.0  
**Data da atualização:** 2026-12-15  
**Fase atual:** P01 — Fundação  
**Missão ativa:** nenhuma — M0003 concluída; M0004 READY, ainda não iniciada  
**Última missão concluída:** M0003 — DONE (M0001 e M0002 também DONE)  
**M0001:** DONE — 6/6 critérios PASS; PR #2 e PR #3 integradas  
**M0002:** DONE — 7/7 critérios PASS; PR #4 e PR #5 integradas  
**M0003:** DONE — 7/7 critérios PASS documental; PR #6 integrada em main  
**Baseline aprovada:** CAPRI-1.0-RB-0.1 — ratificada por DEC-012 (2026-12-14)  
**Implementação funcional confirmada:** 0,0%  
**Branch principal:** main  
**HEAD atual verificado de main:** 83ad6ad7bd0ab062a4dfc764822f6f8968c48247  
**Branch da M0003:** mission/M0003-architecture-reference  
**Branch de closeout M0003:** mission/M0003-closeout (esta PR)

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
- DEC-012 registra a aprovação da baseline; detalhes de implementação listados em OPEN_PRODUCT_DECISIONS.md continuam pendentes e não foram tacitamente escolhidos.
- M0003 foi concluída documentalmente após revisão e merge da PR #6. Riscos técnicos futuros permanecem rastreados e atribuídos às missões correspondentes.

## Estado remoto do produto

O inventário técnico inicial de M0001 continua válido como fotografia daquele momento. M0003 acrescentou arquitetura e decisões em Markdown, sem adicionar aplicação executável.

| Área | Estado verificado |
|---|---|
| Repositório | Privado, acessível via integração GitHub |
| Código Rust / Cargo | Não encontrado no snapshot documental M0003 |
| Aplicação GPUI | Não encontrada |
| Build/testes de aplicação | Não identificados/executados |
| GitHub Actions | Nenhum workflow encontrado no snapshot auditado |
| Providers, conversa, tools, Skills, agents | Não implementados |
| Browser/MCP | Não implementados |
| Computer Use | Arquitetura documentada; implementação não verificada |
| Painel | Requisito aprovado; implementação não encontrada |
| Working tree local original | NOT_VERIFIED |

## Estado das missões

- M0001: DONE — 6/6 critérios PASS; PR #2 e PR #3 integradas em main.
- M0002: DONE — baseline aprovada; AC-M0002-01..07 PASS; PR #4 e #5 integradas.
- M0003: DONE — AC-M0003-01..07: 7/7 PASS documental; PR #6 mesclada; merge commit 83ad6ad7bd0ab062a4dfc764822f6f8968c48247.
- M0004: READY — dependência M0003 satisfeita; ambiente/fundação ainda não iniciado; exige comando explícito do usuário.
- M0005–M0019: BLOCKED pelas dependências da DAG; nenhuma iniciada.

## Riscos e limitações

1. Working tree local e alterações não publicadas permanecem NOT_VERIFIED.
2. Windows 10 22H2 exige comunicação precisa de lifecycle/ESU e decisão de release.
3. GPUI pré-1.0 requer revisão e pin; compatibilidade runtime em Windows 10 22H2 depende de teste real em M0005.
4. Segurança, credenciais, tools/agents, Computer Use, storage, supply chain e distribuição permanecem riscos de produto.
5. Não há evidência de CI ou testes de aplicação executados.
6. Decisões materiais da baseline permanecem rastreadas em OPEN_PRODUCT_DECISIONS.md.
7. ADR-CAPRI-016 mantém criptografia adicional, retenção e backup como decisões PROPOSED do responsável de produto.
8. CREDENTIALW.Persist permanece OPEN em ADR-CAPRI-013 e deve ser resolvido antes da aceitação do adapter de credenciais.
9. Contratos arquiteturais ainda não foram implementados nem testados em runtime.

## Histórico

| Data | Alteração | Evidência |
|---|---|---|
| 2026-12-14 | M0001 diagnóstico remoto concluído | 07_STATE/EVIDENCE/M0001/DIAGNOSTIC_REPORT.md |
| 2026-12-14 | DEC-011 aprovada e aplicada | 01_GOVERNANCE/DECISION_LOG.md |
| 2026-12-14 | PR #2 e PR #3 mescladas; M0001 DONE | 6ad03478ae23a64c860ed96446a3ef36ee9e7c99 |
| 2026-12-14 | PR #4 e #5 mescladas; M0002 DONE | b7288368d53eeb72cc72c6b7be70b75e6a47ee80 |
| 2026-12-15 | PR #6 mesclada; M0003 concluída documentalmente; main atualizada | 83ad6ad7bd0ab062a4dfc764822f6f8968c48247 |
| 2026-12-15 | Closeout documental M0003 preparado em branch/PR separada; merge pendente de autorização específica | mission/M0003-closeout |

