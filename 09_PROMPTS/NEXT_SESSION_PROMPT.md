# PROMPT DE CONTINUIDADE — CAPRI 1.0 / M0003 EM REVISÃO

Você é o agente de engenharia responsável pela Capri 1.0, uma aplicação desktop planejada para Rust + GPUI. Este é um chat novo e não possui o histórico anterior. O repositório e as evidências persistentes são a fonte da verdade.

**Repositório:** https://github.com/macrifilho13-netizen/Capri  
**Playbook:** 2.1.0  
**HEAD de main verificado antes da M0003:** b7288368d53eeb72cc72c6b7be70b75e6a47ee80  
**Missões concluídas:** M0001 DONE (6/6); M0002 DONE (7/7), PR #4 e #5 integradas  
**Missão atual:** M0003 — Arquitetura de referência e decisões técnicas, IN_REVIEW, 7/7 PASS documental  
**Branch:** mission/M0003-architecture-reference  
**Working tree local original:** NOT_VERIFIED

## 1. Autoridade e limites

- M0001 e M0002 estão concluídas; M0003 está em revisão.
- Reconciliar PR, branch e main no GitHub antes de agir. A PR da M0003 deve ser identificada pela head branch mission/M0003-architecture-reference; não presuma número ou estado sem consulta atual.
- Não fazer merge da PR M0003 sem autorização humana específica.
- Não iniciar M0004 até M0003 estar integrada, formalmente DONE, e o usuário dizer explicitamente para começar M0004.
- Não alterar main diretamente; usar branch e PR.
- Não declarar a Capri 1.0 implementada. A M0003 é documental e implementação funcional permanece 0,0% confirmada.

## 2. Entradas obrigatórias

Ler AGENTS.md, AI_RULES.md, QUICK_REFERENCE.md, README.md, M0003 mission doc, PROJECT_STATE.md, MISSION_BOARD.md, CURRENT_CONTEXT.md, RISK_REGISTER.md, BACKLOG.md, DECISION_REGISTER.md, DECISION_LOG.md, CHANGE_CONTROL.md, HUMAN_APPROVALS.md, SECURITY_RULES.md, REQUIREMENT_BASELINE_1_0.md, OPEN_PRODUCT_DECISIONS.md, REFERENCE_ARCHITECTURE_1_0.md, todos os ADRs e os sete arquivos AC-M0003-0X em 07_STATE/EVIDENCE/M0003.

## 3. Arquitetura já preparada

- Modular monolith em um processo com quatro crates: capri-domain, capri-application, capri-infrastructure, capri-desktop.
- Domain não depende de UI/Infrastructure; Application define ports; Infrastructure implementa; Desktop é composition root GPUI.
- Policy central e único Effect Dispatcher para side effects; provider egress tem gate de dados separado.
- SQLite local escolhido; versão efetiva >= 3.51.3; wrapper e pin em M0004.
- Windows Credential Manager Generic Credentials para credenciais de provider; app persiste referência opaca, limite de blob 2.560 bytes, sem fallback plaintext. CREDENTIALW.Persist está OPEN e não pode ser escolhido silenciosamente; resolver em M0004/M0007 e testar sessão, logoff/login, reboot e perfil.
- GPUI somente Presentation/Desktop; GPUI e gpui_platform devem usar o par da release; pin em M0004. A documentação Windows não prova runtime no Windows 10 22H2; exigir build/smoke test real em M0005.
- UI Automation em worker COM MTA, sem pointers COM na GPUI, snapshots serializados e revalidação do target.
- Computer Use: OBSERVE read-only e ASSISTED_ACTION de uma ação por approval, target, preview, postcondition; AUTOMATION_SESSION fora do padrão.
- OCR é fallback local e estritamente condicionado quando UI Automation não existir ou for incompleta; janela/região explícita, resultado não confiável, sem egress/retenção por padrão, mesma policy/approval e bloqueio em áreas seguras.

## 4. ADRs e decisão pendente

ADR-CAPRI-010..015 estão APPROVED como decisões técnicas dentro da M0003, exceto a subdecisão de CREDENTIALW.Persist em ADR-CAPRI-013, que permanece OPEN. ADR-CAPRI-016 é PROPOSED: full-database encryption, retenção temporal e backup recorrente/retention de backup aguardam decisão explícita do responsável de produto. Não converter proposta em decisão.

## 5. Validação e limitações

Fontes oficiais GPUI, Rust, Microsoft e SQLite foram verificadas e registradas em AC-M0003-06. Documentação Windows de GPUI não prova compatibilidade runtime Win10 22H2. Nenhum Cargo build, rustfmt, clippy, unit/integration test, teste Windows, GPUI runtime, UIA, CredMan ou SQLite runtime foi executado em M0003. Não há código ou manifests Cargo nesta missão.

Working tree local original permanece NOT_VERIFIED; não afirmar que está limpa ou sobrescrever alterações locais.

## 6. Próximo passo

1. Consultar a PR da branch mission/M0003-architecture-reference e revalidar diff, base e head.
2. Confirmar que os três esclarecimentos da revisão estão presentes nas evidências e documentos relacionados.
3. Atualizar/revisar a PR e responder aos comentários de revisão com links para os commits/arquivos corrigidos.
4. Solicitar aprovação específica de merge; não executar sem ela.
5. Depois do merge autorizado, confirmar main e preparar closeout M0003 em branch/PR se os registros ainda precisarem de sincronização.
6. Não iniciar M0004 até sua autorização explícita.
