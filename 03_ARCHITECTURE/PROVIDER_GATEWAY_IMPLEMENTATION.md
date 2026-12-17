# Provider Gateway — implementação e limites da M0007

**Atualizado:** 2026-12-17  
**Branch:** mission/M0007-provider-configuration-lifecycle  
**PR:** #5 — Draft; não integrada. **Decisão de produto:** DEC-013 aprova Ollama local com modelos dinâmicos, sem modelo global fixo.

## Arquitetura atual

A UI depende da camada Application. Os tipos de domínio ProviderEndpoint, ProviderProfile, ProviderModelDescriptor e ProfileId não são usados diretamente pela view GPUI. A Application expõe DTOs de apresentação (ProviderModelCandidate, ProviderCapabilityStatus, ProviderProfileSummary) e casos de uso para descoberta/configuração/teste.

A composição Windows é feita no entry point apps/capri-desktop/src/main.rs:
- abre SQLite pelo windows_provider_profile_storage::open_default_repository();
- valida diretório sob LocalAppData e ACLs;
- falha fechado quando o repositório não pode ser aberto;
- injeta OllamaLocalProviderAdapter nas portas de descoberta, validação e teste de conexão.

O runtime não faz chamadas de rede durante startup.

## Fluxo local Ollama

OllamaLocalProviderAdapter aceita apenas HTTP em loopback (127.0.0.1, ::1 ou localhost), porta padrão 11434 e path raiz. Não segue redirects, não aceita endpoints remotos/HTTPS, não envia Authorization/API key e não envia conteúdo de conversa.

A descoberta ocorre somente quando o usuário clica:
1. GET /api/version;
2. GET /api/tags;
3. POST /api/show por modelo listado.

A versão do servidor é vinculada à revisão ollama/{version}. Pela DEC-013, Ollama local é o provider inicial aprovado e os modelos instalados são candidatos dinâmicos, sem um modelo global fixo. A UI permite selecionar um candidato e alterar o modelo associado ao perfil. A descoberta contextual não certifica universalmente todos os modelos; identidade, revisão e compatibilidade são verificadas individualmente. A UI apresenta somente capabilities que o provider declara. Mapeamento atual: tools → tool calling e vision → multimodal input; outros recursos permanecem Unknown.

O contrato usa documentação oficial do Ollama:
- version: https://docs.ollama.com/api-reference/get-version.md
- tags: https://docs.ollama.com/api/tags.md
- show/capabilities: https://docs.ollama.com/api-reference/show-model-details.md
- tool calling: https://docs.ollama.com/capabilities/tool-calling.md
- vision: https://docs.ollama.com/capabilities/vision.md

## Configuração e lifecycle entregue

- ProviderSetupService valida catálogo, par provider/model, adapter, segredo, timeout, revisão e capabilities antes de persistir.
- Perfis criados começam AwaitingConnectionTest.
- SqliteProviderProfileRepository implementa insert/list/find/disable/delete, com migration versionada/checksum e testes de reabertura/duplicidade/estado inválido.
- A UI permite descobrir candidatos, criar perfil pendente, listar, testar conexão, desativar e remover somente os metadados.
- Operações de banco e rede são despachadas no background executor.
- O teste consulta a versão e identidade do modelo, sem enviar mensagens. Sucesso não ativa o perfil e a evidência ainda é transitória.

## Credenciais

SQLite guarda somente SecretReference opaca. O adapter Windows Credential Manager usa buffers Zeroizing, exige CredentialPersistence explícito e não possui fallback plaintext. A composição atual do caminho Ollama usa NoSecretStore, que recusa leitura/gravação de segredos.

A decisão CREDENTIALW.Persist (Session, LocalMachine ou Enterprise) continua OPEN em ADR-CAPRI-013 para providers autenticados. Não foi escolhido um default silencioso.

## Limitações que mantêm ACs NOT_VERIFIED

- AC-01: DEC-013 aprovou Ollama local e modelos dinâmicos; falta validar no HEAD final a identidade/versionamento de cada candidato e a seleção/troca explícita.
- AC-02: edição de perfil, persistência da evidência e transição segura para Ready ainda não foram implementadas; faltam testes ponta a ponta de composição/UI/rollback.
- AC-03: redaction de Debug, ausência de segredo em SQLite e SecretStore sem fallback estão cobertos parcialmente; faltam auditorias de logs, configuração serializada, export, backup e crash dumps. Persist continua OPEN para provedores autenticados.
- AC-04: contract tests agora exercitam status HTTP e sanitização pelo transporte TCP local, além de JSON/schema inválido, truncamento e timeout; faltam connect/write e redaction ponta a ponta.
- AC-05: somente as capabilities explicitamente fornecidas pelo Ollama são mapeadas; streaming, structured output, multimodal output e cancelamento permanecem Unknown. A aprovação do provider não aprova capabilities sem evidência.
- AC-06: fake server cobre discovery e check de identidade, status HTTP, schema inválido, truncamento, timeout e cancelamento durante leitura; a UI agora oferece Cancelar teste. Connect/write são limitados pelo deadline, sem interrupção cooperativa no meio.

## CI e evidência histórica

- Run #166 (HEAD 9589b52d1710e6d34e2721f3a0d44236bcecbce2) passou Windows x64 e Windows 11 GUI; é evidência histórica, não valida o código adicionado depois.
- Runs #276, #282, #292 e #303 falharam antes dos testes por diferenças de rustfmt ou compilação/arquitetura descritas no estado da PR.
- Run #306 (PR) no HEAD bdbe6f52ac030e5886cfb3ff09879b48f6f2a077 estava em execução na última atualização; requer ambos os jobs verdes e inspeção do artefato GUI.
- Todas as seis fichas AC permanecem NOT_VERIFIED.

### Modelo por digest imutável

A resposta de `GET /api/tags` fornece `digest` como 64 caracteres SHA-256 hexadecimais sem prefixo (contrato oficial: https://docs.ollama.com/api/tags.md). O adapter valida esse formato e normaliza para `sha256:<hex>`. Descoberta e teste de conexão releem /api/tags ao redor da inspeção /api/show para impedir snapshots mistos. A Application compara digest do descriptor, perfil e resposta atual; divergência resulta em `ModelDigestMismatch`.

O SQLite schema 2 armazena `model_digest`. Migração v1→v2 verifica os checksums, ocorre dentro da transação e preserva perfil v1 com digest NULL. Esses perfis não recebem uma identidade inventada nem passam pelo teste de conexão até serem substituídos por uma seleção explicitamente redescoberta.
