# Concorrência, tarefas assíncronas e ciclo de vida

## Objetivo

Evitar travamentos, estados inconsistentes, data races, tarefas órfãs e efeitos colaterais duplicados.

## Regras

- Definir dono e ciclo de vida de cada task; evitar spawn sem supervisão.
- Não bloquear event/render thread da GPUI.
- Limitar concorrência global e por provider/tool.
- Propagar cancelamento, deadline e correlation ID.
- Proteger recursos compartilhados com ownership explícito, mensagens ou locks com escopo curto.
- Evitar manter lock durante I/O/rede, await ou callback externo.
- Encerrar tarefas no shutdown e decidir comportamento para operação que não pode ser interrompida.
- Tratar conclusão fora de ordem e resultados tardios.
- Usar idempotency key quando repetir uma solicitação puder duplicar efeito.

## Estados de tarefa

Uma operação deve ter transições válidas e explícitas. Exemplo: CREATED → QUEUED → RUNNING → SUCCEEDED/FAILED/CANCELLED/TIMED_OUT. Se uma aprovação for necessária: RUNNING → WAITING_APPROVAL → RUNNING ou DENIED/CANCELLED. Transições inválidas devem ser rejeitadas/testadas.

## Testes

Concorrência limite, fila cheia, cancelamento imediato/tardio, shutdown enquanto task ativa, resposta em ordem invertida, provider lento, tool que ignora cancelamento, falha de persistência e retry que não deve duplicar efeito.
