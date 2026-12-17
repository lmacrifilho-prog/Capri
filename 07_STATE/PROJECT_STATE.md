# Estado persistente do projeto Capri

**Atualizado:** 2026-12-17 (America/Sao_Paulo)  
**Repositório:** https://github.com/lmacrifilho-prog/Capri  
**Main integrada:** 215d5e761eddf0e38ccab12f35755905bec025b1  
**Branch ativa:** mission/M0007-provider-configuration-lifecycle  
**HEAD de código validado anteriormente:** `9589b52d1710e6d34e2721f3a0d44236bcecbce2` (CI #166 SUCCESS); HEAD atual `25ce1bd4d2ef411bd051264f4155aa93a56294be` aguarda CI #282.  
**PR:** #5 Draft, sem merge — https://github.com/lmacrifilho-prog/Capri/pull/5

## Estado das missões

- M0003: DONE, arquitetura e ADRs.
- M0004: DONE, ambiente Windows reproduzível.
- M0005: DONE, fundação GPUI, 6/6 PASS.
- M0006: DONE, 6/6 AC PASS, PR #1 merged e CI pré/pós-merge concluídas.
- M0007: IN_PROGRESS, implementação parcial; 0/6 AC PASS até evidência integral.
- M0008 em diante: aguardam dependências e gates da DAG.

## Estado técnico de M0007

| Área | Estado atual |
|---|---|
| Tipos provider/model/profile/endpoint | Implementados no domínio |
| Endpoint | HTTPS remoto; HTTP somente loopback explícito |
| Catálogo suportado | Vazio por padrão; provider/model de produto ainda não aprovado |
| Capabilities | Unknown por padrão; não presumidas |
| Configuração | ProviderSetupService fail-closed; perfil criado como AwaitingConnectionTest |
| Repositório SQLite | Adapter concreto implementado; migrations versionadas/checksum, operações de salvar/listar/localizar/desativar/excluir e testes de arquivo/reabertura |
| Integração do SQLite no runtime | Composta no entry point Windows via LocalAppData/ACL auditados; falha fecha sem fallback |
| Cofre Windows | Adapter Credential Manager implementado, com buffers Zeroizing e sem fallback plaintext; o fluxo local Ollama não usa credenciais |
| Política de persistência de produção do cofre | OPEN em ADR-CAPRI-013 (Session/LocalMachine/Enterprise) para providers autenticados |
| UI de ciclo de vida | Descoberta sob demanda, candidatos, criação pendente, listagem, teste, desativação e remoção de metadados; edição, ativação e persistência de evidência pendentes |
| Serviço de teste de conexão | Composto no ProviderGatewayRuntime e despachado no background executor da UI; deadline/cancelamento cooperativo; adaptador local não envia conversas |
| Adapter de transporte real | Ollama local implementado para /api/version, /api/tags e /api/show em loopback; status HTTP classificados; sem TLS pois apenas localhost/HTTP é aceito |
| Contract tests de protocolo | Testes com servidor local simulado para discovery e identidade/conexão adicionados; cobertura de timeout/cancelamento I/O, respostas parciais e schema ainda pendente de CI |
| Logs/export/redaction ponta a ponta | Não concluídos; Debug de endpoint/perfil é redigido, mas runtime/export/backup/dumps ainda precisam auditoria |

## Atualização de validação — 2026-12-17

- Run [#166](https://github.com/lmacrifilho-prog/Capri/actions/runs/50114046209) (pull_request): SUCCESS nos jobs Windows x64 e Windows 11 GUI smoke. Run #165 (push) também SUCCESS no job x64; GUI skipped pela condição do workflow.
- Rustfmt, Clippy com `-D warnings`, 64 testes do workspace (28 Application, 15 Desktop/GPUI, 12 Domain, 9 Infrastructure), smoke de toolchain e builds release passaram.
- Redaction de Debug do ProviderEndpoint/Profile confirmado por dois testes dedicados.
- Artefato GUI ID `17146375275`, SHA-256 `3e7682f0567475c9971da870512e753001c36e40f78d114aacfad8eb17e0a2df`; seis PNGs e métricas inspecionados. Evidência: `07_STATE/EVIDENCE/M0007/CI-RUN-166-2026-12-17.md`.
- M0007 segue IN_PROGRESS, 0/6 AC PASS. AC-03 permanece NOT_VERIFIED: logs reais, configuração, export, backup e dumps ainda não foram auditados.

## Atualização de implementação — provider local e UI (2026-12-17)

- ProviderModelDiscoveryAdapter e ProviderGatewayRuntime conectam descoberta dinâmica, validação de configuração e teste de conexão.
- OllamaLocalProviderAdapter consulta somente loopback após ação do usuário. Descobre versão/modelos/capabilities explicitamente reportadas; não presume modelo oficial, não aceita API key, não envia conteúdo de conversa e não executa no startup.
- A UI apresenta candidatos e capabilities conhecidas, cria perfis AwaitingConnectionTest, permite teste, desativação e remoção de metadados. Teste bem-sucedido não ativa perfil e sua evidência ainda não é persistida.
- O teste HTTP usa servidor local simulado para sequência de discovery e check_connection. A CI #306 identificou erro nos testes do adapter: os campos de AdapterValidation foram acessados como getters; o código foi corrigido no commit 4e7d58a1. Run #308 (pull_request) está em execução no HEAD 4e7d58a15a202439a5d0c414d29becb189879fdc; ambos os jobs ainda precisam terminar.
- PD-M0002-01 e ADR-CAPRI-013 continuam OPEN. A descoberta de Ollama não equivale a aprovação de produto para 1.0.

## Segurança e decisões

- PD-M0002-01 permanece OPEN: provider/model nominal da versão 1.0, endpoint/API, custo/privacidade e capabilities.
- ADR-CAPRI-013: Credential Manager aprovado como direção de SecretStore; subdecisão CREDENTIALW.Persist permanece OPEN.
- Não inferir provider/model, capabilities ou persistência de produção.
- Não há fallback para credenciais plaintext; perfis persistem somente referência opaca.
- Adapter de segredo usa Zeroizing para buffers lidos e serializa acesso do processo.
- Não executar operações de rede na thread de renderização GPUI.

## Evidência CI

- Runs #114/#115 passaram no HEAD `94380c6036ec4d80fcdfc4f563446f0b9598b04e`; #115 executou ambos os jobs Windows x64 e Windows 11 GUI smoke. Artifact ID `17052542527`, digest `46ae683e99581a72b60d5dcbe5242a1fd39c693db2df4ea665df691bae742e5d`.
- Run #152 passou no HEAD de código `11c6dfbe09d3c597a7c601243914a9dbad2a32cf`, evento `pull_request`, ambos os jobs Windows x64 e Windows 11 GUI smoke SUCCESS. Artifact ID `17054624766`, digest `a5d989770ae99f1597c3891ec978bca90ae5e4be719c226abaf235bfb2be4cb5`; seis PNGs e métricas inspecionados.
- Depois do registro do artefato #152, a documentação da branch foi atualizada; o novo HEAD exige CI correspondente antes de ser considerado validado.
- Limites do smoke gráfico: Windows 11 Enterprise ARM64 com aplicação x64 emulada; não comprova Windows 10 22H2 nem Windows x64 nativo. DPI físico 96. ForegroundActivationGranted=False; não equivale a teclado físico ou auditoria integral por leitor de tela.
- A CI verde não promove AC automaticamente. M0007 permanece 0/6 PASS.

## Próximos bloqueios técnicos

1. Resolver PD-M0002-01: confirmar provider/model nominal de produto 1.0 e capabilities/fonte oficial; descoberta local não substitui aprovação.
2. Resolver Persist no ADR-CAPRI-013 antes de armazenar credenciais para providers autenticados.
3. Completar CRUD de perfis (edição), persistência da evidência de conexão e transição controlada para Ready após validação.
4. Completar contract tests de HTTP, timeout real durante conexão/escrita/leitura, cancelamento durante I/O e respostas parciais/chunked/JSON inválido.
5. Auditar logs, configuração, export, backup e crash dumps; integrar Credential Manager no gateway apenas após política aprovada.
6. Concluir CI #308 no HEAD atual, revisar artefato gráfico/capturas e atualizar cada AC individualmente com evidência vinculada.

## Limitações de M0006

A validação gráfica registrada usou runner Windows 11 Enterprise ARM64 e aplicação x64 emulada. Não comprova Windows x64 nativo nem Windows 10 22H2. DPI físico 96; escala 1,5× apenas simulada. Smoke Win32 não comprova teclado físico nem leitor de tela completo.

## Atualização de implementação — 2026-12-17

- DEC-013 aprova Ollama local para a Capri 1.0; modelos são descobertos dinamicamente e selecionados explicitamente por perfil.
- O SHA-256 de /api/tags (64 hex sem prefixo) é normalizado, armazenado no SQLite schema 2 e comparado no teste de conexão. Mudança do digest durante descoberta ou teste produz falha sem evidência.
- Migração SQLite v1→v2 e regressão de perfil legado foram acrescentadas.
- ACs M0007 continuam NOT_VERIFIED até CI e inspeção de artefatos no HEAD atual.
- Edição de perfil, persistência da evidência e lifecycle Ready permanecem pendentes; não declarar M0007 concluída ainda.
