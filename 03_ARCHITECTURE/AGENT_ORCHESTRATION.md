# Orquestração de agentes e tarefas

## Conceitos

Agent run é uma execução delimitada; Task é trabalho rastreável; Subtask tem parent e dependências. Orchestrator controla estados, recursos e delegação. Agentes não são processos confiáveis nem donos de políticas.

## Estado de execução

`QUEUED`, `READY`, `RUNNING`, `WAITING_APPROVAL`, `CANCELLING`, `SUCCEEDED`, `FAILED`, `CANCELLED`, `TIMED_OUT`, `BLOCKED`.

## Limites obrigatórios

- máximo de profundidade de delegação;
- limite de concorrência;
- token/time budget ou limite equivalente verificável;
- tamanho máximo de contexto/output;
- allowlist de tools e capabilities por agente;
- deadline e cancellation;
- prevenção de ciclos/dependências;
- política de retries;
- checkpoints e recuperação;
- detecção de tarefa estagnada sem inventar conclusão.

## Delegação

Passar somente objetivo, contexto necessário, ferramentas autorizadas, limites e contrato de retorno. Não passar secrets nem todo histórico. Output do agente é proposta; tool execution passa novamente pela policy.

## Falhas

Falha parcial não marca tarefa pai como sucesso. Repetição deve ser idempotente ou exigir confirmação. Cancelamento de pai propaga a filhos.
