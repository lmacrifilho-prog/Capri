# Contexto atual da Capri — M0007

**Atualizado:** 2026-12-18 (America/Sao_Paulo)  
**Repo:** https://github.com/lmacrifilho-prog/Capri  
**Main:** `215d5e761eddf0e38ccab12f35755905bec025b1` (inalterada)  
**Branch:** `fix/M0007-connect-error-and-profile-lifecycle`  
**HEAD funcional validado pela CI #423:** `c7e78a2e576440c482e3ecfebc5071e87b670ff5`  
**PR:** [#6 Draft, aberta e sem merge](https://github.com/lmacrifilho-prog/Capri/pull/6)  
**M0007:** IN_PROGRESS; 6/6 PASS; AC-02 e AC-03 concluídas na CI #423.

## Última CI — run #423

- [GitHub Actions #423](https://github.com/lmacrifilho-prog/Capri/actions/runs/50291432430): SUCCESS em Windows x64 MSVC e Windows 11 Enterprise ARM64 (aplicação x64).
- Rustfmt, Clippy `-D warnings`, build release e 102 testes passaram por ambiente: 33 Application, 18 Desktop/GPUI, 2 Desktop startup, 15 Domain e 34 Infrastructure.
- Os testes `invalid_configuration_does_not_overwrite_profile_after_reopen`, `provider_profile_lifecycle_runs_through_gpui_view_and_persistent_runtime`, `approved_provider_credential_factory_uses_local_machine_persistence` e `credential_material_is_used_from_the_vault_but_never_persisted_or_debugged` passaram nos dois runners.
- Artefato GUI ID `17223799813`, seis capturas; janela e processo fecharam com ExitCode 0.
- Limites: aplicação x64 emulada em Windows 11 ARM64, DPI 96 e `ForegroundActivationGranted=False`; não comprova Windows 10 22H2, Windows x64 gráfico nativo ou teclado físico.
- AC-02 e AC-03 foram verificadas individualmente e promovidas para PASS.

## Implementação atual

- DEC-013 aprova Ollama local como provider inicial, com descoberta dinâmica e seleção explícita por perfil; nenhum modelo global fixo.
- Descoberta consulta `/api/version`, `/api/tags` e `/api/show` somente em loopback, por ação explícita. Digest SHA-256 é ligado a descriptor/perfil/evidência e revalidado.
- Capabilities iniciam Unknown; apenas declarações reconhecidas são mapeadas.
- ProviderSetupService valida antes de gravar; edição preserva ID, incrementa revisão e volta para AwaitingConnectionTest.
- SQLite schema v4 guarda revisão e evidência; somente atestado atual produzido pelo serviço permite transição Ready. Evidência antiga é rejeitada.
- Adapter HTTP loopback classifica erros e implementa deadline/timeout e cancelamento cooperativo durante leitura.
- UI Provedores apresenta discovery, inventário e ações de perfil; runtime e storage Windows são fail-closed.

## Critérios

- AC-01 PASS — descoberta dinâmica versionada por API/model/digest; não declara suporte universal.
- AC-02 PASS — rollback de configuração inválida após reabertura SQLite e lifecycle GPUI/runtime de criar/testar/editar/retestar/desativar/remover passaram nos dois runners.
- AC-03 PASS — auditoria de 13 arquivos, não exposição em SQLite/Debug/DTO, round-trip Windows Credential Manager LocalMachine e controles de endpoint passaram nos dois runners.
- AC-04 PASS — classificação HTTP/network/timeout, retryability e mensagens sanitizadas.
- AC-05 PASS — capabilities não presumidas; mapeamento explícito e round-trip dos seis estados.
- AC-06 PASS — contract tests de sucesso/erro/timeout/cancelamento read; connect/write seguem deadline-bound.

## Próximas ações

1. Tratar/obter aceitação explícita da limitação M0007-R5: connect/write síncronos não são canceláveis no meio, embora sejam limitados por deadline.
2. Preservar os limites de plataforma e não presumir validação Windows 10 22H2, Windows x64 gráfico nativo ou logoff/login físico.
3. Manter providers autenticados desabilitados até integração específica. M0007 permanece IN_PROGRESS apesar de 6/6 AC PASS enquanto o Definition of Done e riscos residuais não forem concluídos/aceitos; PR #6 sem merge.
