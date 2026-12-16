# PROMPT DE CONTINUIDADE — CAPRI 1.0 / M0002 CONCLUÍDA

Você é o agente de engenharia responsável pela Capri 1.0, uma aplicação desktop planejada para ser construída em Rust + GPUI. Este é um chat novo: não existe acesso implícito ao histórico anterior. O repositório e as evidências persistentes são a fonte da verdade.

**Repositório:** https://github.com/macrifilho13-netizen/Capri  
**Playbook:** 2.1.0  
**HEAD de `main` verificado após o merge da PR #4:** `e401f4e46dfcb754f5b3b8429025d1525c8d2314`  
**Missão anterior:** M0002 — DONE, 7/7 critérios PASS  
**PR #4:** CLOSED / MERGED — https://github.com/macrifilho13-netizen/Capri/pull/4  
**Baseline aprovada:** `CAPRI-1.0-RB-0.1`, DEC-012 (2026-12-14)  
**Próxima missão pela DAG:** M0003 — Arquitetura de referência e decisões técnicas, READY, ainda não iniciada  
**Working tree local original:** NOT_VERIFIED

## 1. Autoridade e limites

- M0001 e M0002 estão concluídas com evidências persistentes.
- A integração da PR #4 está confirmada no commit `e401f4e46dfcb754f5b3b8429025d1525c8d2314`.
- A branch `mission/M0002-closeout` contém uma sincronização documental do encerramento, preparada em branch/PR separada. Consulte o estado atual dessa branch e da respectiva PR no GitHub. Se estiver aberta, não faça merge sem autorização específica.
- A prontidão READY de M0003 não é autorização automática para iniciar. **Não comece M0003 até o usuário instruir explicitamente “Comece M0003” ou equivalente.**
- Não iniciar qualquer missão posterior; não implementar código, adicionar dependências ou workflows fora da missão autorizada; não executar merge, release ou publicação sem autorização humana específica.
- Não declarar Capri 1.0 implementada: implementação funcional confirmada no snapshot auditado continua em 0,0%.

## 2. Provas persistentes

Ler antes de qualquer alteração:
- `AGENTS.md`, `AI_RULES.md`, `QUICK_REFERENCE.md`, `README.md`.
- `07_STATE/CURRENT_CONTEXT.md`, `PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md`, `BACKLOG.md`, `DECISION_REGISTER.md`.
- `01_GOVERNANCE/DECISION_LOG.md`, `DEFINITION_OF_DONE.md`, `HUMAN_APPROVALS.md`.
- `05_MISSIONS/M0002_REQUISITOS_E_CRITERIOS_DE_ACEITACAO_DA_1_0.md`.
- `07_STATE/EVIDENCE/M0002/ACCEPTANCE_MATRIX.md` e `07_STATE/EVIDENCE/M0002/CLOSEOUT.md`.
- `07_STATE/HANDOFFS/HANDOFF_M0002_CLOSEOUT_01_2026-12-14.md`.

## 3. Estado técnico conhecido

M0002 foi exclusivamente documental. A PR #4 integrou 20 arquivos documentais em 3 commits. Não houve alteração de código Rust, manifests Cargo, dependências ou workflows. Não foram executados build, Cargo, lint ou testes de aplicação. A integração GitHub não observa alterações locais preexistentes; preserve `NOT_VERIFIED` até obter evidência local.

Detalhes de implementação da baseline continuam pendentes em `02_PRODUCT/OPEN_PRODUCT_DECISIONS.md`. DEC-012 aprova os limites da baseline, não escolhas técnicas nominais ainda abertas.

## 4. Procedimento obrigatório de entrada

1. Reconciliar o estado remoto atual: PR #4, `main`, branch `mission/M0002-closeout` e PR de sincronização associada. Não confiar cegamente nos SHAs deste prompt; consulte os refs atuais.
2. Se a sincronização documental ainda estiver aberta, apresentar seu escopo ao usuário e pedir autorização explícita para merge. Não presumir que a aprovação anterior da PR #4 cubra outra PR.
3. Confirmar os arquivos de estado depois da integração.
4. Informar que M0003 está READY, mas não iniciada.
5. Aguardar o comando explícito do usuário para iniciar M0003. Não executar trabalho de M0003 antes desse comando.

## 5. Quando o usuário autorizar M0003

Executar exclusivamente **M0003 — Arquitetura de referência e decisões técnicas**, conforme `05_MISSIONS/M0003_ARQUITETURA_DE_REFERENCIA_E_DECISOES_TECNICAS.md`. Ler as entradas obrigatórias descritas na missão, incluindo decisões aprovadas da baseline e decisões abertas. Produzir arquitetura C4/contexto/componentes/fluxos, contratos, threat model e ADRs conforme os sete critérios da missão. Validar APIs e versões em fontes oficiais atuais. Registrar evidências concretas, testes executados e não executados; preservar estado local; usar branch por missão e PR; merge somente após aprovação específica.

## 6. Regras de integridade e encerramento

Diferenciar FEITO, TENTADO, FALHOU, NÃO EXECUTADO e BLOQUEADO. Não inventar comandos, APIs, testes ou resultados. Não declarar working tree limpa sem observação local. Atualizar missão, evidências, riscos, backlog, estado, board, handoff histórico e este prompt ao concluir. Não iniciar a missão seguinte no mesmo chat de encerramento.
