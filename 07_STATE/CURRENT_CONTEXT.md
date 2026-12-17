# Contexto atual da Capri — M0007

**Atualizado:** 2026-12-17 (America/Sao_Paulo)  
**Repo:** https://github.com/lmacrifilho-prog/Capri  
**Main:** 215d5e761eddf0e38ccab12f35755905bec025b1  
**Branch ativa:** mission/M0007-provider-configuration-lifecycle  
**PR:** #5 Draft — https://github.com/lmacrifilho-prog/Capri/pull/5  
**M0006:** DONE, PR #1 merged.  
**M0007:** IN_PROGRESS; 0/6 AC PASS. PR #5 permanece Draft.

## Última validação de CI — 2026-12-17
- HEAD de código `9589b52d1710e6d34e2721f3a0d44236bcecbce2`; PR run [#166](https://github.com/lmacrifilho-prog/Capri/actions/runs/50114046209) SUCCESS nos jobs Windows x64 e Windows 11 GUI smoke.
- Rustfmt, Clippy, release build e 64 testes workspace passaram: Application 28, Desktop/GPUI 15, Domain 12, Infrastructure 9.
- Redaction no Debug de ProviderEndpoint/Profile passou em dois testes.
- Artifact ID `17146375275`, digest `3e7682f0567475c9971da870512e753001c36e40f78d114aacfad8eb17e0a2df`; seis PNGs e métricas inspecionados. Ver `07_STATE/EVIDENCE/M0007/CI-RUN-166-2026-12-17.md`.

## Implementado parcialmente — atualização 2026-12-17
- Tipos de domínio para provider/model/profile/endpoint; catálogo suportado começa vazio e capabilities começam em Unknown.
- SQLite de perfis está composto no entry point Windows via windows_provider_profile_storage::open_default_repository(); o adapter resolve LocalAppData, valida diretório/ACL e abre o repositório fail-closed.
- SqliteProviderProfileRepository implementa salvar, listar, localizar, desativar e remover metadados; testes cobrem arquivo/reabertura, duplicidade e estados inválidos.
- ProviderSetupService valida catálogo, adapter, segredo, timeout, revisão e capabilities antes de salvar; todo perfil novo começa AwaitingConnectionTest e não há transição pública automática para Ready.
- A tela GPUI lista perfis, oferece criação a partir de candidatos locais, teste de conexão, desativação e remoção apenas de metadados; operações de disco/rede são despachadas no background executor. Edição de perfil e persistência de evidência ainda não foram implementadas.
- Novo contrato ProviderModelDiscoveryAdapter e ProviderGatewayRuntime conectam descoberta, validação local e teste de conexão no runtime.
- Novo OllamaLocalProviderAdapter consulta apenas HTTP loopback (127.0.0.1:11434) após ação explícita: /api/version, /api/tags e /api/show. Não aceita credenciais, não envia mensagens e não fixa nenhum modelo nominal. A lista descoberta é de candidatos locais, não aprovação para Capri 1.0.
- Capabilities são derivadas apenas dos valores declarados pelo /api/show; dados ausentes permanecem Unknown. Ferramentas e visão são as únicas capabilities atualmente mapeadas pelo adaptador.
- O teste local consulta versão e identidade do modelo sem conteúdo de conversa. A evidência é transitória, não persistida, e não ativa o perfil.
- Windows Credential Manager existe como adapter, com buffers Zeroizing e sem fallback plaintext. O caminho local Ollama não usa credenciais. Persist (Session/LocalMachine/Enterprise) permanece OPEN para providers autenticados.

## CI e evidências
- Runs #114/#115: SUCCESS no HEAD `94380c6036ec4d80fcdfc4f563446f0b9598b04e`; #115 validou Windows x64 e GUI smoke Windows 11. Artefato ID `17052542527`, SHA-256 `46ae683e99581a72b60d5dcbe5242a1fd39c693db2df4ea665df691bae742e5d`.
- Run #152: SUCCESS no HEAD de código `11c6dfbe09d3c597a7c601243914a9dbad2a32cf`, evento pull_request, ambos os jobs SUCCESS. Artefato ID `17054624766`, SHA-256 `a5d989770ae99f1597c3891ec978bca90ae5e4be719c226abaf235bfb2be4cb5`; seis PNGs e arquivo de métricas inspecionados individualmente.
- Os registros de CI e a ficha AC-02 foram atualizados na branch. A run #155 associada ao commit intermédio `3fb190c...` foi cancelada pelo `cancel-in-progress` quando houve novo push. O HEAD da PR mudou depois para `de19532...`; é necessário aguardar/confirmar uma CI executada nesse SHA, não reutilizar o resultado do commit anterior.
- Limitações gráficas: Windows 11 Enterprise ARM64 com aplicação x64 emulada; não comprova Win10 22H2 nem Windows x64 nativo. DPI 96; `ForegroundActivationGranted=False`, sem provar teclado físico nem leitor de tela completo.

## Última CI para o código atual
- HEAD de código em validação: 4e7d58a15a202439a5d0c414d29becb189879fdc.
- Run #308 (pull_request): https://github.com/lmacrifilho-prog/Capri/actions/runs/50155058224; os jobs Windows x64 e Windows 11 Enterprise GUI smoke estão em execução no mesmo HEAD.
- Run #306 (pull_request) falhou no HEAD bdbe6f52ac030e5886cfb3ff09879b48f6f2a077 durante compilação dos testes do adaptador; o erro era uso de getters em AdapterValidation, corrigido no commit 4e7d58a1.
- A execução #308 ainda precisa terminar Clippy/testes/build e, no job GUI, capturar a janela e carregar o artefato; nenhum resultado PASS ou captura foi presumido.
- O run #303 falhou anteriormente por três diffs de rustfmt; o HEAD atual inclui as correções desses pontos.
- Limitações gráficas herdadas: Windows 11 Enterprise ARM64 com app x64 emulada; não comprova Windows 10 22H2 nem Windows x64 nativo.

## Bloqueios
1. PD-M0002-01: provider/model nominal 1.0 e capabilities ainda dependem de decisão explícita. Ollama local é descoberto sob demanda, mas não foi designado como provider oficial da 1.0.
2. ADR-CAPRI-013: Persist (Session/LocalMachine/Enterprise) permanece OPEN para providers com credenciais.
3. Completar CRUD (edição), política/persistência da evidência de conexão e lifecycle Ready; hoje criação/listagem/teste/desativação/remoção de metadados estão implementados, mas o teste não ativa o perfil.
4. Ampliar contract tests de transporte: timeout durante connect/write, cancelamento durante I/O, respostas parciais/chunked/JSON inválido, limites e sanitização.
5. Auditar logs/config/export/backup/crash dumps e integrar Credential Manager apenas após Persist aprovado.
6. Validar o novo HEAD com CI x64 + smoke Windows 11, inspecionar artefato/capturas e atualizar cada AC individualmente sem promoção automática.

## Limitações de M0006
A validação gráfica usou Windows 11 Enterprise ARM64 e aplicação x64 emulada. Não comprova Windows x64 nativo nem Windows 10 22H2. DPI físico 96; escala 1,5× simulada. Smoke Win32 não comprova teclado físico ou auditoria completa de leitor de tela.

## Implementação mais recente — identidade imutável de modelo

- DEC-013 aprova Ollama local como provider inicial; catálogo de modelos continua dinâmico e sem modelo global fixo.
- O digest raw de `/api/tags` (64 hex) é normalizado e ligado ao descriptor, ao perfil e à evidência de teste. Descoberta e teste de conexão verificam que não houve troca da tag durante a leitura de metadados.
- SQLite schema 2 acrescenta model_digest com migração validada v1→v2. Registros legados preservam NULL e falham fechados no gate de identidade.
- Foram adicionados testes para digest ausente, digest que muda durante descoberta, divergência no teste de conexão e migração de perfil v1.
- A edição de perfil, persistência da evidência de conexão e transição para Ready ainda não estão implementadas; AC-02 segue NOT_VERIFIED. A auditoria end-to-end das superfícies de segredo também mantém AC-03 NOT_VERIFIED.
- HEAD do código aguardando nova CI após os commits desta atualização. Não reutilizar runs de HEADs anteriores.
