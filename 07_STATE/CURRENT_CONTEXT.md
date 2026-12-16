# Contexto atual da Capri — M0003 concluída; M0004 aguardando autorização

**Atualizado em:** 2026-12-15 (America/Sao_Paulo)  
**Playbook:** 2.1.0  
**Tipo de transferência:** MISSION_COMPLETE / READY_NEXT  
**Missão ativa:** nenhuma  
**Última missão concluída:** M0003 — Arquitetura de referência e decisões técnicas  
**Estado da M0003:** DONE — AC-M0003-01..07: 7/7 PASS documental; PR #6 integrada  
**PR integrada:** https://github.com/macrifilho13-netizen/Capri/pull/6  
**Merge commit / HEAD verificado de main:** 83ad6ad7bd0ab062a4dfc764822f6f8968c48247  
**Branch de closeout documental:** mission/M0003-closeout (PR de sincronização pendente de revisão/merge)  
**Próxima missão disponível:** M0004 — READY, NOT_STARTED  
**Implementação funcional confirmada:** 0,0%; M0003 foi documental e não criou código.

## 1. Estado das missões

- M0001: DONE, 6/6 PASS.
- M0002: DONE, 7/7 PASS.
- M0003: DONE, 7/7 PASS documental; PR #6 mesclada e main verificada no commit 83ad6ad7bd0ab062a4dfc764822f6f8968c48247.
- M0004: READY, dependência M0003 satisfeita; ainda não iniciada. A instrução explícita para começar continua necessária.
- M0005–M0019: BLOCKED pelas dependências da DAG.

## 2. Arquitetura entregue

Documento canônico: 03_ARCHITECTURE/REFERENCE_ARCHITECTURE_1_0.md.

Topologia de referência: modular monolith de quatro crates no mesmo processo:
- capri-domain: regras e invariantes puros;
- capri-application: use cases, ports, policy e contratos;
- capri-infrastructure: adapters concretos;
- capri-desktop: GPUI, Presentation e composition root.

Policy central e único Effect Dispatcher; provider egress com gate de dados separado. SQLite é a engine local de referência. Windows Credential Manager guarda credenciais de provider por referência opaca; seleção do SecretStore aprovada, mas CREDENTIALW.Persist permanece OPEN. UI Automation fica em worker COM MTA; GPUI não recebe ponteiros COM.

Computer Use preserva UI Automation como fonte semântica preferencial e OCR local como fallback estritamente condicionado: região/janela explícita, resultado não confiável, sem egress/retenção por padrão e sujeito à mesma policy/approval.

## 3. ADRs e riscos transferidos

- ADR-CAPRI-010..015: decisões técnicas aprovadas no escopo da M0003; CREDENTIALW.Persist do ADR-013 permanece subdecisão OPEN.
- ADR-CAPRI-016: PROPOSED — criptografia adicional, retenção e backup aguardam decisão explícita do responsável de produto.
- GPUI runtime no Windows 10 22H2: NOT_VERIFIED até teste real em M0005.
- OCR: fallback documentado; validação real M0013/M0014.
- CREDENTIALW.Persist: resolver antes da aceitação do adapter em M0007, com testes de sessão/logoff/perfil.
- Working tree local original permanece NOT_VERIFIED.

## 4. Evidências e revisão

07_STATE/EVIDENCE/M0003 contém AC-M0003-01.md até AC-M0003-07.md, todos PASS no nível arquitetural/documental. A PR #6 recebeu revisão documental, correções nos três pontos e foi integrada mediante autorização explícita do usuário. O commit integrado é 83ad6ad7bd0ab062a4dfc764822f6f8968c48247.

Nenhum build, Cargo, lint, unit test, integration test, ou teste Windows/GPUI/UIA/OCR/CredMan/SQLite runtime foi executado na M0003. Não declarar funcionalidade implementada.

## 5. Próximo passo e autoridade

M0003 está formalmente marcada DONE nos registros de closeout nesta branch e PR de sincronização. A PR #6 já está em main; a PR de closeout somente sincroniza board, estado, missão, riscos, handoff e próximo prompt.

M0004 está READY, mas NOT_STARTED. Exigir instrução explícita do usuário para iniciar M0004. Não iniciar missão futura automaticamente e não fazer merge da PR de closeout sem autorização humana específica.
