# Contexto atual da Capri — M0003 em revisão

**Atualizado em:** 2026-12-15 (America/Sao_Paulo)  
**Playbook:** 2.1.0  
**Tipo de transferência:** MISSION_IN_PROGRESS / IN_REVIEW  
**Missão ativa:** M0003 — Arquitetura de referência e decisões técnicas  
**Estado:** IN_REVIEW — AC-M0003-01..07: 7/7 PASS documental; esclarecimentos de revisão registrados  
**Branch:** mission/M0003-architecture-reference  
**Base de main:** b7288368d53eeb72cc72c6b7be70b75e6a47ee80  
**HEAD anterior às correções documentais da revisão:** 15264a720118a1716ed2b640d782cd675c844b17  
**Implementação funcional confirmada:** 0,0%; M0003 não criou código.

## 1. Estado das missões

- M0001: DONE, 6/6 PASS.
- M0002: DONE, 7/7 PASS; PR #4 e #5 integradas.
- M0003: IN_REVIEW, 7/7 PASS documental; branch própria; PR #6 aberta, sem merge.
- M0004–M0019: permanecem bloqueadas pelas dependências.

## 2. Arquitetura entregue

Documento canônico: 03_ARCHITECTURE/REFERENCE_ARCHITECTURE_1_0.md.

Topologia de referência: modular monolith de quatro crates no mesmo processo:
- capri-domain: regras e invariantes puros;
- capri-application: use cases, ports, policy e contratos;
- capri-infrastructure: adapters concretos;
- capri-desktop: GPUI, Presentation e composition root.

Policy central e único Effect Dispatcher; provider egress com gate de dados separado. SQLite é a engine local de referência. Windows Credential Manager guarda credenciais de provider por referência opaca; a seleção do SecretStore está aprovada, mas o campo CREDENTIALW.Persist permanece OPEN. UI Automation fica em worker COM MTA; GPUI não recebe ponteiros COM.

Computer Use preserva UI Automation como fonte semântica preferencial e OCR local como fallback estritamente condicionado: região/janela explícita, resultado não confiável, sem egress/retenção por padrão e sujeito à mesma policy/approval.

## 3. ADRs

- ADR-CAPRI-010..015: APPROVED no escopo técnico da missão, com a subdecisão Persist do ADR-013 ainda OPEN.
- ADR-CAPRI-016: PROPOSED — criptografia adicional, retenção e backup aguardam decisão explícita do responsável de produto.

## 4. Evidências e correções da revisão

07_STATE/EVIDENCE/M0003 contém AC-M0003-01.md até AC-M0003-07.md. Os sete critérios estão PASS no nível arquitetural/documental.

A revisão documental da PR #6 identificou e agora registra:
- OCR como fallback local, delimitado e não confiável para Computer Use;
- CREDENTIALW.Persist como subdecisão OPEN, sem escolha implícita, com testes de sessão/perfil atribuídos a M0004/M0007;
- compatibilidade GPUI runtime no Windows 10 22H2 NOT_VERIFIED até build/smoke test real em M0005.

Nenhum build, Cargo, lint, unit test, integration test ou teste de runtime foi executado. Não existem alegações de implementação concluída.

## 5. Decisões e riscos ainda abertos

- M0004 deve fixar Rust/MSVC/Windows SDK, versão pareada GPUI/gpui_platform, wrapper SQLite e versão embutida; auditar semântica do Credential Manager.
- M0005 deve criar workspace e validar build/janela em Windows real, incluindo Windows 10 22H2 x64 e Windows 11 x64.
- M0007 deve resolver a subdecisão CREDENTIALW.Persist antes da aceitação do adapter, com testes de logoff/login e perfil.
- M0009 implementará Policy/Dispatcher e testes de side effects.
- M0013/M0014 validarão Computer Use, UI Automation e o fallback OCR em ambiente real.
- Retenção temporal, backup recorrente, retention de backups e criptografia adicional de histórico permanecem decisão do responsável de produto em ADR-CAPRI-016/PD-M0002-02.
- Working tree local original permanece NOT_VERIFIED.
- Windows 10 22H2 mantém risco de lifecycle documentado em DEC-006.

## 6. Próximo passo e autoridade

Revisar as atualizações da PR #6 e confirmar que a branch permanece sobre a base esperada. Merge requer autorização humana específica; não inferir a partir da revisão documental.

M0004 permanece BLOCKED até M0003 ser integrada e formalmente DONE. Mesmo após isso, exigir instrução explícita do usuário para iniciar M0004. Não implementar código de missão futura neste handoff.
