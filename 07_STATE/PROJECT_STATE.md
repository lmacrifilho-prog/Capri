# Estado persistente do projeto Capri

**Atualizado:** 2026-12-17 (America/Sao_Paulo)  
**Repositório:** https://github.com/lmacrifilho-prog/Capri  
**Main integrada:** `215d5e761eddf0e38ccab12f35755905bec025b1` (inalterada)  
**Branch ativa:** `fix/M0007-connect-error-and-profile-lifecycle`  
**HEAD de código validado:** `75ee6a50c77060a35b724365d58a777d7e99cfb8`  
**HEAD documental/CI mais recente:** `cace08986da3bfc2fbf587206e5109c99766b4d7` — run #50189107851 SUCCESS (2/2 jobs).  
**PR:** [#6 Draft, aberta e sem merge](https://github.com/lmacrifilho-prog/Capri/pull/6)

## Estado das missões

- M0003: DONE.
- M0004: DONE.
- M0005: DONE, 6/6 PASS.
- M0006: DONE, 6/6 PASS; PR #1 integrada.
- **M0007: IN_PROGRESS, 4/6 AC PASS; AC-02 e AC-03 NOT_VERIFIED.**
- M0008 em diante: aguardam dependências e gates da DAG.

## Estado técnico de M0007

| Área | Estado atual |
|---|---|
| Provider/model 1.0 | DEC-013 aprova Ollama local; descoberta dinâmica por ação explícita, sem modelo global fixo |
| Identidade do modelo | SHA-256 de `/api/tags`, ligado a descriptor/perfil/evidência e revalidado |
| Capabilities | Seis campos; apenas declarações explícitas são mapeadas; ausência permanece Unknown |
| Configuração/edição | Validação fail-closed; edição preserva ID, avança revisão e exige novo teste |
| Evidência de conexão | Tipo verificado separado da projeção persistida; Ready transacional somente para evidência atual |
| SQLite | Schema v4, revisão monotônica de perfil/evidência, migração e reabertura cobertas |
| Runtime Windows | SQLite LocalAppData/ACL fail-closed + Ollama local composto no entry point |
| UI Provedores | Descoberta, inventário e ações de perfil implementados; fluxo UI completo integrado ainda não passou por automação ponta a ponta |
| Erros/contrato | Classes e mensagens acionáveis; HTTP loopback, timeout e cancelamento cooperativo durante leitura testados |
| Segredos | Debug/DTO redigidos; SQLite guarda referência opaca; auditoria de logs/export/config/backup/dumps pendente; Persist OPEN |

## Critérios de aceitação M0007

| Critério | Estado | Evidência |
|---|---|---|
| AC-01 Provider/model enumerado e versionado | **PASS** | DEC-013, descriptor dinâmico, digest, contract tests, CI #50186653669 |
| AC-02 Configuração inválida não é salva/ativada silenciosamente | **NOT_VERIFIED** | Serviços/SQLite implementados; falta fluxo integrado completo de UI |
| AC-03 Segredo ausente de logs/export/config plaintext | **NOT_VERIFIED** | Redaction Debug/DTO e Credential Manager cobertos; auditoria ponta a ponta falta |
| AC-04 Falhas classificadas com mensagem acionável | **PASS** | HTTP/network/timeout/retryability/sanitização, CI #50186653669 |
| AC-05 Capabilities não presumidas | **PASS** | Teste de mapeamento e round-trip dos seis estados, CI #50186653669 |
| AC-06 Contract tests de sucesso/erro/timeout/cancelamento | **PASS** | TCP loopback, timeout, cancelamento read, UI view-state, CI #50186653669 |

## Última validação de CI — 2026-12-17

Run [#50186653669](https://github.com/lmacrifilho-prog/Capri/actions/runs/50186653669) no HEAD `75ee6a50c77060a35b724365d58a777d7e99cfb8`: 2/2 jobs SUCCESS (Windows x64 MSVC e Windows 11 Enterprise desktop). Rustfmt, Clippy `-D warnings`, build release e 98 testes passaram: 33 Application, 17 Desktop/GPUI, 2 Desktop startup, 15 Domain e 31 Infrastructure. Ambos os smoke de janela encontraram HWND visível e encerraram o processo com ExitCode 0.

Artefato Windows 11 ID `17178640636`, SHA-256 `4fd63f6f5625427abf09ec99ae01242ee14ca6c2352fa771f0a593d9bc7ccb8a`; seis PNGs e métricas inspecionados. DPI 96; redimensionamentos 811×592 e 1019×744; `ForegroundActivationGranted=False`.

## Bloqueios restantes

1. **AC-02:** automatizar o fluxo integrado da UI no Windows (criar, editar, testar, listar, desativar e remover), com banco/ACL real e rollback de configuração inválida; o smoke atual não executa essas ações completas.
2. **AC-03:** auditar logs, configuração serializada, export/import, backups, diagnóstico e crash dumps. Decidir CREDENTIALW.Persist antes de usar credenciais em providers autenticados.
3. **Limites residuais:** cancelamento cooperativo ocorre antes de I/O e durante leitura; connect/write síncronos são deadline-bounded, não canceláveis no meio. Smoke gráfico em Windows 11 ARM64 com aplicação x64 emulada, DPI 96; não comprova Windows x64 nativo/Windows 10 22H2 ou leitor de tela integral.


## CI documental posterior — 2026-12-17

Run [#50189107851](https://github.com/lmacrifilho-prog/Capri/actions/runs/50189107851) terminou SUCCESS nos dois jobs Windows. Artefato GUI ID `17178876709`, digest `856aa72e018cce985eb2d9a21996c27e1bdbc54ea8a14d9d89be5e49f5a5a2cf`. A captura Provedores registra somente o estado vazio; AC-02 e AC-03 permanecem NOT_VERIFIED. Relatório: `07_STATE/EVIDENCE/M0007/CI-RUN-50189107851-2026-12-17.md`.
