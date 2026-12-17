# Implementação incremental — Provider Gateway

**Missão:** M0007 — Configuração e ciclo de vida dos provedores.  
**Estado:** fundação de domínio/aplicação e adapters SQLite/Windows implementados parcialmente; ainda não é funcionalidade integrada nem aprovação de provider/model.

## Fluxo e contratos atuais
1. O domínio representa ProviderId, ModelId, ProfileId, ProviderModelKey, ProviderModelDescriptor e ProviderProfile.
2. SupportedModelCatalog começa vazio; capabilities começam Unknown. Nenhum provider/model é implicitamente confiável.
3. ProviderEndpoint valida HTTPS remoto, HTTP apenas loopback explícito, e rejeita userinfo/query/fragment/portas inválidas.
4. ProviderSetupService exige par presente no catálogo, adapter correspondente, referência de segredo acessível e revisão de API/capabilities consistentes; perfil persistido começa AwaitingConnectionTest.
5. ProviderConnectionTestService verifica o catálogo, resolve segredo pelo callback SecretStore, impõe deadline, consulta cancellation cooperativa e retorna evidência sem ativar o perfil.

## Adapters concretos existentes
- `SqliteProviderProfileRepository`: adapter rusqlite 0.44.0 bundled, schema com versão/checksum, create/list/find/disable/delete e testes de round-trip de arquivo/reabertura, conflito/duplicidade e dados inválidos.
- Limite SQLite: `open(path)` recebe caminho do chamador; a composição deve resolver LocalAppData privado, ACLs, política de backup e writer lógico serializado. Não está conectado ao ApplicationRuntime.
- `WindowsSecretStore`: Windows Credential Manager via keyring; escopo CredentialPersistence precisa ser fornecido explicitamente; buffers lidos são Zeroizing; máximo 2560 bytes; sem fallback plaintext.
- `CredentialPersistence::Session` foi exercitado com segredo sintético efêmero no runner Windows. Persist de produção continua OPEN em ADR-CAPRI-013; LocalMachine/Enterprise e disponibilidade após logoff/login não estão demonstrados.

## Erros e segurança
- ProviderFailureKind classifica Authentication, Authorization, RateLimit, Network, Timeout, Provider, Validation, Cancelled, CapabilityUnavailable e Internal.
- Mensagens públicas são estáticas e não incorporam corpo, headers, tokens ou endpoint sensível.
- SecretReference é opaca e Debug redigido; ProviderEndpoint tem Debug manual `ProviderEndpoint([redacted])`, ocultando host/caminho; testes verificam também o Debug do ProviderProfile. SQLite guarda somente referência, nunca bytes do segredo.
- O teste de conectividade não envia conteúdo de conversa e não muda estado Ready.

## Lacunas de integração
- Nenhum provider/model nominal aprovado; PD-M0002-01 permanece OPEN e o catálogo fica vazio por segurança.
- Não há ProviderConnectionAdapter HTTP concreto; implementações encontradas são fakes nos módulos de teste.
- Sem transporte com DNS/TLS/HTTP status/schema real, timeout de I/O e cancelamento efetivo do request.
- Sem worker/runtime para garantir operações de rede fora da thread de renderização GPUI.
- SQLite e WindowsSecretStore não são compostos no ApplicationRuntime; o desktop não injeta os serviços.
- Tela Provedores é estado vazio informativo; não oferece CRUD, teste, conexão, desativação ou remoção integrada.
- Contract tests contra servidor simulado e integração opt-in real ainda não existem.
- Redaction ponta a ponta de logs/config/export ainda não foi demonstrada.

## Evidências CI
- Runs #114/#115 passaram no HEAD `94380c6036ec4d80fcdfc4f563446f0b9598b04e`; no #115 passaram testes de aplicação/domínio/infraestrutura/GPUI e round-trip Session sintético.
- Run #152 passou em `11c6dfbe09d3c597a7c601243914a9dbad2a32cf`, evento pull_request, incluindo Windows x64 e smoke gráfico Windows 11; artefato ID `17054624766`, SHA-256 `a5d989770ae99f1597c3891ec978bca90ae5e4be719c226abaf235bfb2be4cb5`.
- Os resultados CI validam somente os SHAs e ambientes explicitados; não promovem AC sem gates próprios.

## Decisões abertas
- PD-M0002-01: provider/model, endpoint/API, custo, privacidade, autenticação e capabilities da 1.0.
- ADR-CAPRI-013: o uso do Windows Credential Manager está aprovado; CREDENTIALW.Persist/escopo Session/LocalMachine/Enterprise continua OPEN.
- Runtime/worker para operações externas deve respeitar ADRs e ser testado antes de integrar na UI.

## Nota de integração — revisão 2026-12-17

O adapter `SqliteProviderProfileRepository` foi adicionado após a versão inicial deste documento. Ele implementa persistência local e tem testes de round-trip de arquivo/reabertura, conflito de ID, desativação/exclusão e dados corrompidos. Portanto, não é correto afirmar que o repositório durável inexiste. O que falta é sua composição no `ApplicationRuntime`, seleção/validação do path privado sob LocalAppData e demonstração de ACLs; a tela Provedores ainda não consome o adapter nem disponibiliza CRUD.

A CI #152 passou no HEAD `11c6dfbe09d3c597a7c601243914a9dbad2a32cf`, com smoke gráfico Windows 11 e artefato de seis capturas mais métricas inspecionados. Os registros documentais posteriores a esse run requerem uma CI no HEAD documental final. ACs continuam `NOT_VERIFIED`.


## Evidência de redaction no run #166

A implementação de Debug redigido de `ProviderEndpoint` e os testes `provider_endpoint_debug_redacts_host_and_path` e `provider_profile_debug_redacts_secret_reference` passaram no run [#166](https://github.com/lmacrifilho-prog/Capri/actions/runs/50114046209), HEAD `9589b52d1710e6d34e2721f3a0d44236bcecbce2`. A CI totalizou 64 testes de workspace sem falhas, além do smoke de toolchain; Rustfmt, Clippy e release builds passaram. Isto cobre Debug, não substitui auditoria de logs de runtime, config serializada, export, backup ou crash dumps.
