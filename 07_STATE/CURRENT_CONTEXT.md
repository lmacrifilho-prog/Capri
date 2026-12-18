# Contexto atual da Capri — M0007

**Atualizado:** 2026-12-18 (America/Sao_Paulo)  
**Repo:** https://github.com/lmacrifilho-prog/Capri  
**Main:** `215d5e761eddf0e38ccab12f35755905bec025b1` (inalterada)  
**Branch:** `fix/M0007-connect-error-and-profile-lifecycle`  
**HEAD final validado pela CI #425:** `3a7b05a647b5d0cec593c81d6a3a524e001f186d`  
**HEAD funcional de provider/lifecycle:** `c7e78a2e576440c482e3ecfebc5071e87b670ff5`  
**PR:** [#6 Draft, aberta e sem merge](https://github.com/lmacrifilho-prog/Capri/pull/6)  
**M0007:** IN_PROGRESS; 6/6 PASS; CI #423/#425 SUCCESS; decisão de encerramento pendente para R5.

## CI mais recente — #425

- GitHub Actions #425 (https://github.com/lmacrifilho-prog/Capri/actions/runs/50293771857), HEAD 3a7b05a647b5d0cec593c81d6a3a524e001f186d: 2/2 jobs SUCCESS — Windows x64 MSVC e Windows 11 Enterprise ARM64 (aplicação x64).
- Por ambiente: 102 testes (33 Application, 18 Desktop/GPUI, 2 Desktop startup, 15 Domain, 34 Infrastructure); Rustfmt, Clippy -D warnings, build release e smoke gráfico aprovados.
- A CI #423 já havia confirmado os quatro testes específicos das AC-02/03 nos dois runners. A #425 repetiu todo o workspace no HEAD final; entre os SHAs #423 e #425 não houve alteração de lógica funcional.
- Artefato Win11 #425 ID 17225577600; smoke encerrou processo com ExitCode 0 nos dois ambientes.
- Limites: Windows 11 ARM64 com aplicação x64, DPI 96; não comprova Windows 10 22H2, Windows x64 gráfico nativo, teclado físico, leitor de tela integral ou logoff/login físico de LocalMachine.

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

1. Decidir M0007-R5: a UI não bloqueia porque o teste usa background_executor, mas connect/write síncronos não são canceláveis no meio e permanecem deadline-bounded. Aceitar formalmente esse risco no escopo M0007/1.0 ou autorizar transporte não bloqueante/cancelável.
2. Preservar os limites de plataforma e não presumir validação Windows 10 22H2, Windows x64 gráfico nativo ou logoff/login físico.
3. Depois da decisão, fechar DoD e atualizar missão/estado; pedir autorização de merge separadamente. PR #6 permanece Draft e main sem alterações. Manter providers autenticados desabilitados até integração específica; Windows 10 22H2, Windows x64 gráfico e logoff/login LocalMachine não foram testados aqui.
