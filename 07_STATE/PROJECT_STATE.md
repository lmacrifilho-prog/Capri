# Estado persistente do projeto Capri

**Atualizado:** 2026-12-18 (America/Sao_Paulo)  
**Repositório:** https://github.com/lmacrifilho-prog/Capri  
**Main integrada:** `215d5e761eddf0e38ccab12f35755905bec025b1` (inalterada)  
**Branch ativa:** `fix/M0007-connect-error-and-profile-lifecycle`  
**HEAD funcional validado pela CI #423:** `c7e78a2e576440c482e3ecfebc5071e87b670ff5`  
**PR:** [#6 Draft, aberta e sem merge](https://github.com/lmacrifilho-prog/Capri/pull/6)

## Estado das missões

- M0003: DONE.
- M0004: DONE.
- M0005: DONE, 6/6 PASS.
- M0006: DONE, 6/6 PASS; PR #1 integrada.
- **M0007: IN_PROGRESS, 6/6 AC PASS; AC-02 e AC-03 concluídas na CI #423.**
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
| UI Provedores | Descoberta, inventário e ciclo GPUI/SQLite integrado (criar/testar/editar/retestar/desativar/remover) comprovado pela CI #423 |
| Erros/contrato | Classes e mensagens acionáveis; HTTP loopback, timeout e cancelamento cooperativo durante leitura testados |
| Segredos | Debug/DTO redigidos; SQLite guarda referência opaca; auditoria de logs/export/config concluída no escopo M0007; LocalMachine aprovado na DEC-014 e teste Windows passou na CI #423 |

## Critérios de aceitação M0007

| Critério | Estado | Evidência |
|---|---|---|
| AC-01 Provider/model enumerado e versionado | **PASS** | DEC-013, descriptor dinâmico, digest, contract tests, CI #50186653669 |
| AC-02 Configuração inválida não é salva/ativada silenciosamente | **PASS** | Teste de rollback após reabertura + ciclo GPUI/SQLite; CI #423 2/2 jobs SUCCESS |
| AC-03 Segredo ausente de logs/export/config plaintext | **PASS** | Auditoria 13 arquivos + Credential Manager LocalMachine/segunda instância + SQLite/Debug/DTO; CI #423 2/2 jobs SUCCESS |
| AC-04 Falhas classificadas com mensagem acionável | **PASS** | HTTP/network/timeout/retryability/sanitização, CI #50186653669 |
| AC-05 Capabilities não presumidas | **PASS** | Teste de mapeamento e round-trip dos seis estados, CI #50186653669 |
| AC-06 Contract tests de sucesso/erro/timeout/cancelamento | **PASS** | TCP loopback, timeout, cancelamento read, UI view-state, CI #50186653669 |

## Última validação de CI — 2026-12-18

Run [#423](https://github.com/lmacrifilho-prog/Capri/actions/runs/50291432430), HEAD funcional `c7e78a2e576440c482e3ecfebc5071e87b670ff5`: **2/2 jobs SUCCESS** — Windows x64 MSVC/Rust 1.100.1 e Windows 11 Enterprise ARM64 (aplicação x64). Rustfmt, Clippy `-D warnings`, testes workspace/all-targets e build release passaram nos dois ambientes.

Em cada runner passaram 102 testes: 33 Application, 18 Desktop/GPUI, 2 Desktop startup, 15 Domain e 34 Infrastructure. Os quatro testes diretamente ligados às AC-02/03 foram identificados nos logs como `ok` nos dois runners. Os testes de rollback SQLite, lifecycle GPUI/runtime e Credential Manager LocalMachine tiveram **0 falhas**.

Smoke nativo da janela passou nos dois runners e os processos encerraram com `ExitCode=0`. Artefato Windows 11 ID `17223799813`, nome `capri-windows11-desktop-50291432430`, com seis capturas (base, Providers, focus, selected e dois tamanhos redimensionados). O runner registrou `ForegroundActivationGranted=False` e usou PrintWindow no HWND validado; isso não equivale a teste de foco/teclado físico.

## Limitações e gates residuais

1. **M0007-R5:** connect/write síncronos são limitados por deadline, mas não canceláveis no meio da chamada. O cancelamento cooperativo é observado antes de I/O e durante leitura. Manter a limitação documentada e tratar conforme o DoD/planejamento antes de declarar a missão DONE.
2. A validação gráfica foi Windows 11 ARM64 com executável x64 emulado, DPI 96; não comprova Windows 10 22H2 nem Windows x64 gráfico nativo.
3. O teste LocalMachine cria uma segunda instância do cofre no mesmo contexto de usuário; não faz logoff/login físico ou reinício do Windows. Providers autenticados continuam desabilitados até integração própria.
4. AC-03 cobre o código do aplicativo, não logging interno de dependências, logs do sistema operacional, ferramentas externas de dump ou cópias de memória após falha. Não há export/import, backup de credenciais ou crash dump próprio implementado no runtime inspecionado.

M0007 está com **6/6 critérios PASS**, mas permanece `IN_PROGRESS` até tratamento/aceitação dos gates residuais e conclusão do Definition of Done. PR #6 continua Draft, aberta e sem merge; `main` permanece inalterada.
