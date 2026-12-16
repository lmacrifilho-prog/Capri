# Observabilidade e diagnóstico

## Eventos

Lifecycle, provider request, generation, tool invocation, approval, skill load/enable, agent task, computer-use observation/action, persistence, update e shutdown.

## Campos comuns

Timestamp, severity, component, event name, correlation ID, operation ID, status, duration, error category e versão. Conteúdo/prompt/output por padrão deve ser omitido ou minimizado.

## Regras

- Separar log técnico, audit event e analytics; consentimento e retenção não são intercambiáveis.
- Nunca logar token, senha, Authorization header, secret de tool ou clipboard integral.
- Sanitizar CR/LF para evitar log injection e limitar payload.
- Usar IDs para correlacionar sem expor conteúdo.
- UI mostra estados reais e atualizados; não simular progresso.
- Exportação diagnóstica faz preview e sanitização antes de salvar/enviar.

## Métricas candidatas

Falha/latência de provider, tempo para primeiro token, cancelamento, tool success/failure, queue wait, crash, startup e memória. Definir baseline e privacidade antes de coletar.
