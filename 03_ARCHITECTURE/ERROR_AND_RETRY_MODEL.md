# Modelo de erros, retries e cancelamento

## Famílias de erro

- Validation: input/contract inválido.
- Authentication: credencial ausente/inválida.
- Authorization: policy negou operação.
- RateLimit/Quota: provedor limitou uso.
- Network/Timeout: conectividade ou prazo.
- Provider: serviço/modelo retornou erro.
- Persistence: leitura, escrita ou migração falhou.
- CapabilityUnavailable: SO/API não oferece recurso.
- Cancelled: usuário/sistema cancelou.
- Internal: falha inesperada com correlation ID.

## Política de retry

Retry só quando operação for idempotente ou tiver chave/idempotency token documentado. Não repetir automaticamente ações externas potencialmente duplicáveis. Aplicar backoff limitado, jitter, máximo de tentativas e respeito a Retry-After quando confiável. Não realizar retry cego em tool actions, envio ou escrita.

## Cancelamento

Toda operação longa deve ter dono e cancel token. Cancelamento precisa ser propagado a provider/task/adapter quando possível. Se não for possível interromper a chamada externa, marcar como `CANCELLATION_REQUESTED` e relatar conclusão tardia, sem fingir que parou.

## Estado parcial

Streaming interrompido deve ser preservado como incompleto ou descartado por decisão de produto explícita. Nunca apresentar partial response como completa.

## Shutdown

Fechar novos trabalhos, sinalizar cancelamento, aguardar limite configurado, persistir estado consistente e encerrar. Timeout de shutdown deve produzir diagnóstico e evitar corrupção.
