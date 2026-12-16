# ADR-CAPRI-015 — UI Automation em worker COM MTA dedicado

- Estado: APPROVED — decisão de arquitetura para o adapter Windows.
- Data: 2026-12-14.
- Responsáveis/aprovador: Engenharia Capri.
- Missões relacionadas: M0003, M0004, M0013, M0014, M0017.

## Contexto e problema

Computer Use 1.0 permite OBSERVE e ASSISTED_ACTION sob aprovação. UI Automation é COM e pode travar a UI se chamadas forem feitas no thread de apresentação; interfaces COM têm afinidade de apartment.

## Drivers

NFR-004, FR-015, segurança de alvo, responsividade e separação do ciclo de vida COM.

## Opções consideradas

### A — Chamadas UIA no thread GPUI
Não aceitável: risco de bloqueio, reentrância e interferência com event/render.

### B — Worker COM MTA dedicado
Mantém ciclo de vida COM em um owner, com snapshots serializados para aplicação/UI.

### C — Helper process externo
Pode isolar melhor falhas, mas introduz IPC, autenticação, deployment e superfície extra sem necessidade demonstrada na 1.0.

## Decisão

Adotar B. Um worker supervisionado inicializa COM com COINIT_MULTITHREADED, mantém objetos UIA no próprio apartment e executa enumeração/consulta/verificação. Ele publica snapshots tipados e IDs opacos, não ponteiros COM. Antes de cada ação, revalida janela, PID, locator e estado do elemento.

Todas as operações mutáveis seguem Policy/Approval/Dispatcher e o limite ASSISTED_ACTION. OBSERVE não pode chamar métodos que alterem UI. UAC e secure desktop não podem ser automatizados para contornar controles.

## Consequências positivas

UI permanece responsiva, COM ownership é explícito e alvo pode ser revalidado antes da ação.

## Consequências negativas/trade-offs

Worker requer fila, backpressure, shutdown, tratamento de COM error e stale element. Testes precisam usar Windows real e controles com patterns diferentes.

## Segurança/privacidade/compatibilidade

Snapshot de acessibilidade pode expor texto pessoal; minimizar campos e não reter screenshot/árvore por padrão. Target ambíguo ou stale resulta em UNKNOWN e interrompe a cadeia.

## Plano de migração/rollback

M0013 implementa OBSERVE e testes sem mutação; M0014 implementa ação individual e kill switch. Helper process permanece alternativa futura, somente com ADR/CR.

## Evidências e fontes

- https://learn.microsoft.com/en-us/windows/win32/winauto/uiauto-uiautomationoverview
- https://learn.microsoft.com/en-us/windows/win32/winauto/uiauto-threading
- 03_ARCHITECTURE/COMPUTER_USE_ARCHITECTURE.md
- 03_ARCHITECTURE/WINDOWS_INTEGRATION.md

## Revisão futura / gatilho

Rever diante de deadlocks persistentes, provider incompatível, isolamento insuficiente ou requisito comprovado para helper process.
