# Implementação incremental — Provider Gateway

**Missão:** M0007 — Configuração e ciclo de vida dos provedores.  
**Estado:** arquitetura inicial implementada parcialmente; não representa aprovação de provider/model nem conclusão de M0007.

## Fluxo atual

1. O domínio representa ProviderId, ModelId, ProfileId, ProviderModelKey, ProviderModelDescriptor e ProviderProfile.
2. SupportedModelCatalog começa vazio. Não há provider/model implicitamente confiável.
3. CapabilityStatus começa em Unknown para streaming, tool calling, structured output, multimodal input/output e cancellation.
4. ProviderEndpoint aplica validação local: URL HTTPS para hosts remotos; HTTP apenas para localhost, 127.0.0.1 e ::1; rejeita userinfo, query, fragment, portas inválidas, caminhos dot e formatos não permitidos.
5. ProviderSetupService exige que o par conste do catálogo, que o adaptador corresponda ao provider, que a referência de segredo exista no SecretStore e que API revision/capabilities coincidam com o descriptor.
6. O perfil só é salvo pelo contrato ProviderProfileRepository::save_awaiting_connection_test e permanece AwaitingConnectionTest. A configuração local não equivale a conectividade nem a prontidão operacional.

## Segurança de credenciais

- SecretReference é referência opaca; seu Debug redige o conteúdo.
- A porta ProviderSecretStore oferece contains/store/with_secret/delete.
- O adaptador inicial Windows usa windows-native-keyring-store/keyring-core, depende de escopo CredentialPersistence explícito e não possui Default.
- O adaptador mapeia Session, LocalMachine e Enterprise para as opções do backend; nenhuma persistência deve ser escolhida implicitamente pela composição.
- Buffers temporários retornados pelo cofre são encapsulados em Zeroizing.
- O acesso do processo ao backend é serializado com Mutex porque o backend documenta cautela para acessos concorrentes à mesma entrada.
- O limite de segredo definido pelo Windows Credential Manager é 2.560 bytes; o adapter rejeita vazio e acima do limite.
- Não há fallback plaintext. Nenhum segredo real pode entrar em teste, log, export ou código-fonte.

## Erros e ciclo de vida

ProviderFailureKind classifica Authentication, Authorization, RateLimit, Network, Timeout, Provider, Validation, Cancelled, CapabilityUnavailable e Internal. As mensagens públicas são literais e não incorporam corpo, headers, tokens ou endpoints sensíveis. ProviderOperationStatus distingue NotRequested, Requested, Confirmed e OutcomeUnknown para não declarar cancelamento antes de confirmação.

## Limites da implementação atual

- Sem provider/model nominal aprovado (PD-M0002-01 permanece OPEN).
- Sem catálogo populado a partir de documentação oficial versionada.
- Sem adaptadores HTTP reais, discovery API ou teste de conectividade.
- Sem timeout/cancelamento de transporte ou streaming real.
- Sem repositório durável de perfis.
- Sem UI de criação, teste, ativação, desativação e remoção.
- Sem composição do CredentialManager em runtime; Persist ainda depende de decisão do produto.
- A CI Windows #115 executou com sucesso um round-trip efêmero no Windows Credential Manager com segredo sintético e escopo explícito Session. Isso não valida LocalMachine/Enterprise nem substitui a auditoria ponta a ponta de logs, export e configuração; a decisão de Persist segue OPEN.
- O serviço de configuração e testes são síncronos; I/O de provider não deve ser executado na thread de renderização GPUI. Runtime/concorrência permanece sujeito a decisão arquitetural.

## Decisões abertas

- PD-M0002-01: provider/model, endpoint/API, custo, privacidade, autenticação e capabilities da versão 1.0.
- ADR-CAPRI-013: direção de usar Windows Credential Manager aprovada; escopo Session/Local/Enterprise ainda não decidido.
- Políticas de persistência dos perfis devem respeitar as decisões da missão de storage e não podem ser improvisadas nesta camada.
