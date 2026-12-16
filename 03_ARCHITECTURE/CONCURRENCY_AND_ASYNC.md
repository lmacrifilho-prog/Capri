# Concorrência, tarefas assíncronas e lifecycle — M0003

## Owners

- GPUI main thread: input, render, state projection e event scheduling somente.
- Application task supervisor: possui tarefas de use case, deadline, cancellation e lifecycle.
- Infrastructure workers: provider network, storage, parsing pesado, hashing e ferramentas.
- Windows UIA worker: thread MTA dedicado sem janela própria, responsável pelo ciclo de vida dos objetos COM UIA.
- SQLite: um writer lógico serializado; readers controlados; nenhuma conexão ou transaction mantida durante espera externa.

## Task contract

Toda task possui id, parent, correlation ID, created/deadline, cancellation token, state, resource budget e capability context. Estados conceituais:
CREATED → QUEUED → RUNNING → WAITING_APPROVAL → RUNNING → SUCCEEDED/FAILED/CANCELLED/TIMED_OUT/UNKNOWN/BLOCKED.

Transições inválidas são rejeitadas. Resultado tardio não sobrescreve estado terminal ou estado de cancelamento confirmado.

## Rules

- Nunca bloquear event/render thread GPUI.
- Não manter lock durante network I/O, await, callback ou tool adapter.
- Limitar concorrência global e por provider/tool/agent.
- Propagar cancel/deadline até o adapter quando suportado.
- Cancelamento best-effort é exibido como REQUESTED até confirmação.
- Side effect incerto não é repetido sem idempotency key verificada.
- Agent parent cancela children, mas registra falha parcial.
- Shutdown fecha entrada, cancela tasks compatíveis, conclui transações e persiste status; timeout gera diagnóstico e estado explícito.
- UI Automation e event handlers COM pertencem ao mesmo worker MTA owner; não distribuir COM pointers por múltiplas threads.
- Dados de UIA publicados para GPUI são snapshots serializados e locator IDs opacos, com revalidação antes de uso.

Runtime/executor concreto fica para M0004 após a API real GPUI ser fixada. Não assumir que Tokio, smol ou outro runtime está aprovado por este documento.

## Testes posteriores

Queue cheia, limite de concorrência, cancellation imediato/tardio, shutdown com task ativa, resposta fora de ordem, UIA worker encerrado, provider ignorando cancel, SQLite busy/lock, crash durante transaction e retry que não pode duplicar efeito.
