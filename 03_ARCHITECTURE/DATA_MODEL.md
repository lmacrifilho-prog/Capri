# Modelo conceitual de dados — Capri 1.0

Os nomes são contratos conceituais; schema SQLite, serialização e migrations serão criados nas missões de implementação. DTOs persistidos não são automaticamente tipos de domínio.

## Entidades

| Entidade | Campos conceituais | Relações/invariantes |
|---|---|---|
| Conversation | id, title, created_at, updated_at, state, context_profile_id | possui Messages, Tasks e Invocations; delete alcança dados derivados. |
| Message | id, conversation_id, role/source, status, created_at, sequence | sequence monotônica por conversa; partial não é complete. |
| MessagePart | id, message_id, kind, payload_ref/text, source, metadata | tipo explícito; limite e schema por tipo. |
| ProviderProfile | id, provider_id, endpoint_id, model_id, capabilities, config_version, secret_ref | secret_ref opaca; nenhum secret no row. |
| SecretReference | id, provider_profile_id, vault_target, created_at | aponta para Windows Credential Manager; sem credential blob local. |
| ToolDefinition | id, version, origin, input_schema, output_schema, risk, capabilities, effects, timeout | versão/hash imutáveis durante invocation. |
| ToolInvocation | id, tool_id, tool_version, actor, operation_digest, state, started_at, finished_at, correlation_id | referência ao schema validado; resultado limitado e sanitizado. |
| OperationIntent | id, actor, target_fingerprint, arguments_digest, scope, risk, policy_version, deadline | snapshot imutável que será autorizado. |
| ApprovalRecord | id, intent_id, approver, decision, issued_at, expires_at, consumed_at, nonce_ref | single-use, expira e vincula à intent exata. |
| SkillDescriptor | id, version, origin, hash, license, requested_capabilities, status | import é inativo; update requer nova revisão. |
| AgentRun | id, objective_ref, parent_id, budget, capabilities, state, deadline | filho não recebe capability além do pai. |
| Task | id, run_id, parent_id, dependencies, state, cancel_state, result_ref | DAG sem ciclos; estados terminais explícitos. |
| Attachment | id, owner_id, opaque_name, mime, bytes, hash, origin, retention_class | conteúdo em diretório gerenciado; path não vem do modelo. |
| AuditEvent | id, timestamp, event_type, actor, operation_id, correlation_id, policy_result, sanitized_metadata | sem prompt/output integral por padrão. |
| SchemaMigration | version, checksum, applied_at, result | execução sequencial, idempotente, com evidência. |

## Integridade

- IDs estáveis e relações explícitas.
- FK constraints habilitadas em cada conexão e validação dos owners.
- Invocations apontam para snapshot/version/hash do ToolDefinition usado.
- Approval não representa sessão e não pode ser reutilizada.
- Tool output não pode atualizar Policy, Approval ou Security settings.
- Segredos não pertencem a Conversation, Settings, export comum ou AuditEvent.
- Mensagens em streaming têm estados equivalentes a PARTIAL, STREAMING, COMPLETED, CANCELLED, FAILED e UNKNOWN, sem mascarar incompletude.
- Excluir conversa inclui partes, referências a anexos, blobs, índices e cópias que a política aprovada cobrir.
- Retention class não é um prazo; duração e regra de expurgo continuam sob decisão do responsável de produto.

## Persistência e índices

SQLite é a engine local de referência conforme ADR-CAPRI-012. O schema físico e índices serão definidos na implementação de M0008. Planejar índices por conversation_id + sequence, created_at, status e foreign keys usadas; paginar timeline e eventos; limitar context retrieval e metadata de anexos. Não carregar histórico completo ou blobs em cada render.

## Serialização e versionamento

Schema persistido possui versionamento; payload externo tem versão e validação independente. Migrations são sequenciais e verificadas. Nenhum deserializador aceita campos privilegiados de arquivo externo como autoridade de policy.
