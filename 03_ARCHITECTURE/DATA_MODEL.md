# Modelo conceitual de dados

M0003/M0008 devem refinar o esquema real, nomes e formato. Entidades conceituais iniciais:

- `Conversation`: ID, título, datas, estado, policy/context profile.
- `Message`: ID, conversation ID, role/source, conteúdo segmentado, timestamps, status.
- `MessagePart`: texto, referência de ferramenta, metadados ou anexo com tipo explícito.
- `ProviderProfile`: provider, endpoint aprovado, model, parâmetros e referência de secret (não o secret).
- `ToolDefinition`: ID/versão, schema, permission scope, risk class, timeout.
- `ToolInvocation`: correlation ID, tool ID, input sanitizado, approval state, execution state e output sanitizado.
- `SkillDescriptor`: ID, versão, origem, hash, descrição, capabilities e approval state.
- `AgentRun`: ID, objetivo, parent ID, budget, capabilities, status e resultado.
- `Task`: ID, dependências, estado, cancelamento e resultado.
- `ApprovalRecord`: actor, ação específica, alvo, resumo, prazo e decisão.
- `AuditEvent`: evento, correlation ID, origem, timestamp, policy result e payload sanitizado.
- `Attachment`: referência, hash, mime, tamanho, origem e política de retenção.

## Regras de integridade

- IDs estáveis e relações explícitas.
- Mensagem em estado partial/streaming deve distinguir conteúdo confirmado de conteúdo incompleto.
- Tool invocation precisa referenciar uma definição/versionamento que foi validado.
- Approval deve estar vinculada à operação exata, não a texto genérico.
- Exclusão de conversa deve considerar attachments, índices, caches e cópias derivadas conforme política.
- Dados serializados precisam de versionamento e migração testada.
- Segredos não fazem parte de entidades exportáveis comuns.

## Perguntas para ADR

Formato de banco local, criptografia, concorrência, backup, WAL/locking, migração, política de exportação, retenção e compatibilidade com Windows. Não escolher antes da análise de M0003.
