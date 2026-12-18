# Contexto atual da Capri — M0007

**Atualizado:** 2026-12-17 (America/Sao_Paulo)  
**Repo:** https://github.com/lmacrifilho-prog/Capri  
**Main:** `215d5e761eddf0e38ccab12f35755905bec025b1` (inalterada)  
**Branch:** `fix/M0007-connect-error-and-profile-lifecycle`  
**HEAD de código validado:** `75ee6a50c77060a35b724365d58a777d7e99cfb8`  
**PR:** [#6 Draft, aberta e sem merge](https://github.com/lmacrifilho-prog/Capri/pull/6)  
**M0007:** IN_PROGRESS; 4/6 PASS; AC-02 e AC-03 NOT_VERIFIED.

## Última CI — run #50186653669

- [GitHub Actions #50186653669](https://github.com/lmacrifilho-prog/Capri/actions/runs/50186653669): SUCCESS em Windows x64 MSVC e Windows 11 Enterprise desktop (aplicação x64 em host ARM64).
- Rustfmt, Clippy `-D warnings`, build release e 98 testes passaram em cada ambiente: 33 Application, 17 Desktop/GPUI, 2 Desktop startup, 15 Domain e 31 Infrastructure.
- Novos testes: mapeamento explícito de capabilities e round-trip SQLite dos seis estados mistos Supported/Unsupported/Unknown.
- Artefato GUI ID `17178640636`, SHA-256 `4fd63f6f5625427abf09ec99ae01242ee14ca6c2352fa771f0a593d9bc7ccb8a`; seis PNGs e métricas inspecionados individualmente.
- Limites: DPI 96; `ForegroundActivationGranted=False`; aplicação x64 emulada em Windows 11 ARM64. Não comprova Windows x64 gráfico nativo, Windows 10 22H2 ou leitor de tela integral.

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
- AC-02 NOT_VERIFIED — falta teste integrado de UI para create/edit/test/list/disable/delete e rollback no runtime composto.
- AC-03 NOT_VERIFIED — auditoria estática concluída; LocalMachine aprovado pela DEC-014; teste de segunda instância do cofre e CI pendentes.
- AC-04 PASS — classificação HTTP/network/timeout, retryability e mensagens sanitizadas.
- AC-05 PASS — capabilities não presumidas; mapeamento explícito e round-trip dos seis estados.
- AC-06 PASS — contract tests de sucesso/erro/timeout/cancelamento read; connect/write seguem deadline-bound.

## Próximas ações

1. Automatizar ciclo completo de perfis por interação real da UI para fechar AC-02.
2. Concluir CI do teste LocalMachine e manter providers autenticados bloqueados até integração e validação específicas.
3. Manter M0007 IN_PROGRESS até os critérios restantes estarem concluídos; não fazer merge da PR #6 sem autorização específica.
