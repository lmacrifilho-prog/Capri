# Contrato de provedores de modelo — M0003

## Responsabilidade do Provider Gateway

Normalizar o ciclo de chamada sem fingir que providers oferecem capabilities iguais. O gateway recebe configuração sem segredo, uma referência de segredo e um request já aprovado pelo egress/data-scope policy.

## Port mínimo

- validate_config(profile) → ConfigValidation
- discover_capabilities(profile) → CapabilitySet
- complete(request, deadline, cancellation) → Completion
- stream(request, deadline, cancellation) → stream de eventos tipados, quando suportado
- cancel(request_id) → CancelOutcome, quando suportado
- health/check connection → resultado sem registrar conteúdo ou credencial

Não tornar embeddings, image generation, audio, multimodal, tool-calling ou structured output implícitos.

## Capability discovery

CapabilitySet deve registrar, por provider/model/endpoint e data da verificação:
- streaming;
- tool calling;
- structured output;
- input multimodal por tipo;
- output multimodal por tipo;
- context limit quando fornecido;
- usage/rate-limit metadata;
- cancellation semântica;
- formatos e roles aceitos.

Capability desconhecida é unsupported até prova. Nunca inferir apenas pelo nome do modelo.

## Request/response

Request contém messages/context selecionados, parâmetros suportados, request ID/correlation ID e deadline. Não contém secret no DTO comum. Secret é resolvido somente dentro do adapter de transporte.

Stream events: Started, Delta, Usage(optional), Completed, Failed, Cancelled/CancelRequested, OutcomeUnknown. Evento deve ter sequência e request ID. Partial não é final.

Response valida schema, tamanho, encoding, finish reason e metadados. Output do provider é conteúdo não confiável; tool call é proposta sujeita a registry/policy.

## Segurança e privacidade

- Somente provider configurado pelo usuário recebe conteúdo.
- Enviar somente o contexto selecionado pelo Context Composer e autorizado pelo egress policy.
- Nunca mandar segredo, token, environment, arquivos ou clipboard por conveniência.
- Não logar Authorization, URL com query secret, payload integral ou response sensível.
- Endpoint custom é default-deny até validação de origem/TLS/policy.
- Network retry só para request seguro/idempotente; não duplicar tool side effect.
- Rate limit respeita Retry-After quando confiável e budget finito.

## Cancelamento e erros

Cancelamento é best-effort quando provider não garante abort. Exibir cancellation requested até confirmação. Timeout em request de geração pode ter outcome unknown; não reportar como cancelado se provider pode ter continuado. Erros mapeiam para Authentication, Authorization, RateLimit, Network, Timeout, Provider, Validation, Cancelled e Internal.

## Testes de contrato futuros

Schema inválido, capability ausente, stream fora de ordem, EOF prematuro, cancelamento ignorado, timeout, quota, auth expirada, payload grande, endpoint TLS inválido, redaction de secret e provider que retorna tool call malformada.
