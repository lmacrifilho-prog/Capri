# PROMPT DE CONTINUIDADE — CAPRI / M0013 COMPUTER USE READ-ONLY

Trabalhe exclusivamente no repositório oficial `https://github.com/lmacrifilho-prog/Capri`. Não use `macrifilho13-netizen/Capri`.

## Estado remoto verificado em 2027-01-01

- Branch de trabalho: `mission/M0013-computer-use-read-only-independent-base`.
- HEAD documental no momento da atualização: a confirmar via GitHub antes de editar (último commit conhecido: `effbe9093c63bda233ef0f772bf28b70c5329044`).
- HEAD de código submetido à CI: `33587d9be2e67738804149611760db48cbd183a3`.
- `main`: `4940282a88f95b113654cf379df26d96cdd484f2`, sem alterações.
- Missão ativa: M0013 — Computer Use — inspeção somente leitura; `IN_PROGRESS`, 0/6 AC PASS, 6/6 `NOT_VERIFIED`.
- M0003, M0004 e M0009 estão concluídas por evidência. M0012 não é dependência e não deve ser reaberta; DEC-022 mantém seu encerramento no slice MCP.

## CI e correção de código

- CI #1956 / run `53209345943`, HEAD `088af664af0162c779b98f5b041696924f798e24`: **FAILURE** no Clippy de workspace. Rustfmt passou. O smoke crate passou teste 1/1 e Release smoke. O Clippy identificou import `winsafe::prelude::*` não utilizado, `WindowRecord` derivando `Copy` com campo `HWND` que não implementa Copy e derive `Clone` inválido para HWND. Workspace tests/build não foram executados. Windows 11 GUI skipped no evento push.
- Commit corretivo `33587d9be2e67738804149611760db48cbd183a3`: remove `prelude::*` e remove `#[derive(Clone, Copy)]` de `WindowRecord`. O registro é movido para mapa privado do worker e consultado por referência. Não adicionar clonagem de HWND nem transferir handles para fora do worker.
- CI #1957 / run `53209743030`, HEAD `33587d9be2e67738804149611760db48cbd183a3`: na última consulta estava `in_progress` no job Windows x64; Windows 11 GUI `skipped` porque o evento foi push. Consultar o resultado e logs antes de editar ou declarar validação.
- Evidência da falha: `07_STATE/EVIDENCE/M0013/CI-RUN-1956-2027-01-01.md`.
- Não houve execução Cargo local nesta sessão.

## Implementação disponível

- Domain: IDs opacos, snapshots, bounds, limites rígidos, password field não expõe accessible name, frame BGRA limitado e zeroizado.
- Application: `ReadOnlyDesktopPort` oferece apenas `enumerate_windows`, `inspect_window` e `capture_window`, com validação e testes fakes.
- Infrastructure Windows: worker MTA, fila bounded, COM inicializado no worker, enumeração Win32 de janelas visíveis, HWND privado ao worker, revalidação PID/TID/process-start-time e falhas explícitas.
- `inspect_window` e `capture_window` ainda retornam `Unsupported`.
- Não existem ainda UIA real, Windows Graphics Capture, OCR local, integração visual GPUI ou prova de ausência de input/side effects.

## Próximas ações

1. Consultar o run #1957: status do workflow, jobs e logs Windows x64.
2. Se x64 passar integralmente (Rustfmt, Clippy, workspace tests, Release build e smoke nativo), abrir uma PR **Draft** contra `mission/M0009-controlled-tool-execution` para disparar o job Windows 11 GUI. Não mesclar.
3. Se x64 falhar, corrigir somente a causa concreta exibida nos logs. Não desabilitar lint, não relaxar `-D warnings`, não adicionar allow injustificado e não remover testes.
4. Após PR Draft, aguardar e inspecionar o job Windows 11 GUI e os artefatos; o job push não cobre desktop gráfico.
5. Implementar UIA read-only somente após os gates anteriores: COM MTA dedicado, sem objetos COM/HWND atravessando camadas, sem patterns de mutação, com IDs efêmeros e controle de limite/timeout.
6. Implementar captura limitada e transitória separadamente. Não persistir frames por padrão. OCR só pode ser local, restrito a janela/região explicitamente selecionada, sem egress, sem retenção e sem funcionar como autorização.
7. Criar testes reais Windows para stale target, denial, timeout, cancelamento, queue-full e ausência de input/side effects.
8. Só promover ACs a PASS com comandos, exit codes, logs e artefatos diretos. Se recurso estiver incompleto, manter NOT_VERIFIED.

## Governança e segurança não negociáveis

- Preservar Rust + GPUI e separação Domain / Application / Infrastructure / Desktop.
- Preservar `#![forbid(unsafe_code)]`, Policy Engine, deny-by-default e fail-closed.
- Não adicionar clique, teclado, Invoke, Select, SetValue, foco ou qualquer API de mutação ao modo OBSERVE.
- Não introduzir execução de scripts.
- Não adicionar dependências sem revisar API, manutenção, licença e feature graph.
- Não alterar `main`; não fazer merge, release ou publicação; não reabrir missões concluídas.
- Antes de qualquer escrita, confirmar branch HEAD e blob SHA atuais para não sobrescrever trabalho concorrente.

## Atualização vigente — CI #1957 e correção Clippy (2027-01-01)

- Repo oficial: `lmacrifilho-prog/Capri`; branch `mission/M0013-computer-use-read-only-independent-base`.
- HEAD de código corretivo: `b6ef5c0fac175338e9929bf4e6441afaa3875714`; commits posteriores nesta branch atualizam apenas documentação/evidência. `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`.
- CI #1957 / run `53209743030`, SHA `33587d9be2e67738804149611760db48cbd183a3`: FAILURE no Clippy workspace por `clippy::unnecessary_lazy_evaluations`. Rustfmt e smoke da toolchain passaram; testes/build do workspace não foram alcançados; GUI skipped por push.
- Correção em `b6ef5c0fac175338e9929bf4e6441afaa3875714`: ambas as expressões `and_then(|()| Err(DesktopAdapterFailure::Unsupported))` agora usam `.and(Err(DesktopAdapterFailure::Unsupported))`. Inspeção/captura permanecem `Unsupported`.
- CI #1958 / run `53210056603`, SHA corretivo, está em andamento: Windows x64 job `164776587889`; GUI skipped por push.
- Próxima ação: consultar status, steps e logs de #1958. Se x64 SUCCESS completo, revisar diff e criar Draft PR contra `mission/M0009-controlled-tool-execution` para disparar GUI; não mesclar. Se falhar, corrigir somente a causa concreta.
- M0013: IN_PROGRESS, 0/6 AC PASS, 6/6 NOT_VERIFIED. Sem UIA real, captura real, OCR ou prova end-to-end da ausência de input.
- Não alterar `main`, não reabrir M0012, não adicionar APIs mutáveis ao modo OBSERVE e manter `#![forbid(unsafe_code)]`.

## Handoff mais recente — CI #1958

Consulte `07_STATE/HANDOFFS/HANDOFF_M0013_CI1958_2027-01-01.md` e `07_STATE/EVIDENCE/M0013/CI-RUN-1958-STATUS-2027-01-01.md`. A CI #1958 está em execução no SHA de código `b6ef5c0fac175338e9929bf4e6441afaa3875714`; o resultado ainda não está disponível. Próximo passo: verificar o run #1958; só abrir Draft PR para `mission/M0009-controlled-tool-execution` depois de Windows x64 SUCCESS integral. `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`; missão M0013 segue 0/6 PASS e 6/6 NOT_VERIFIED.


## Continuidade atualizada — branch e CI #1958


## Atualização operacional — CI #1958 e revisão da branch (2027-01-01)

- HEAD documental da branch na abertura desta atualização: `52d39caed25a1901016f56ead01af709d02cbfc5`; commits documentais posteriores ao código incluem `a5656430005513c8ee0817a0ef98e83b7c06f005` (pesquisa de dependências) e `52d39caed25a1901016f56ead01af709d02cbfc5` (link da pesquisa no handoff).
- Snapshot de código em validação: `b6ef5c0fac175338e9929bf4e6441afaa3875714`. Os commits posteriores são Markdown; o workflow `.github/workflows/windows-ci.yml` exclui `**.md` dos gatilhos de push/PR, portanto não alteram o snapshot executável da CI #1958.
- CI #1958 / run `53210056603`: continua `in_progress`; job Windows x64 `164776587889` está em execução no step 4 ("Validate toolchain, smoke crate, workspace, and native window lifecycle"). Setup, checkout e instalação do toolchain concluíram com sucesso. O job Windows 11 GUI `164776589655` foi `skipped` por evento `push`. Não há conclusão x64 nem artefato GUI para declarar.
- Revisão estática atual: `windows_computer_use.rs` e `capri-application/src/computer_use.rs` preservam `#![forbid(unsafe_code)]`; a interface continua limitada à observação. Nenhuma chamada de input/padrão de ação foi identificada na inspeção; `inspect_window` e `capture_window` continuam `Unsupported`. Isto não é prova runtime nem PASS de AC.
- Pesquisa documental em `07_STATE/EVIDENCE/M0013/READ-ONLY-DEPENDENCY-RESEARCH-2027-01-01.md`: `uiautomation 0.26.0` e `wgc 3.1.0` são apenas candidatos, com riscos explícitos de superfície API/COM e operação bloqueante/thread affinity. `gdi-capture 0.1.0` foi descartado neste fluxo por API unsafe. Nenhuma dependência foi adicionada ou testada em runtime.
- Comparação da branch com `mission/M0009-controlled-tool-execution`: `104` commits à frente, `0` atrás e `39` arquivos alterados; há conteúdo acumulado de M0012, M0017A e documentos de produto/governança além do código M0013. Revisar o escopo integral antes de qualquer eventual PR. Nenhuma PR M0013 aberta nesta consulta.
- `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`; sem merge ou alteração. M0013 permanece `IN_PROGRESS`, `0/6 PASS`, `6/6 NOT_VERIFIED`.
- Próximo gate: consultar #1958 novamente. Só após SUCCESS integral do job x64, revisão do diff e confirmação da base, abrir Draft PR para disparar Windows 11 GUI. Não mesclar. Se x64 falhar, corrigir somente o diagnóstico concreto.

Ao retomar: não repetir a pesquisa de dependências já documentada; consultar #1958 e validar o escopo dos 39 arquivos antes de criar a Draft PR. Revalidar o HEAD da branch, `main`, jobs e PRs antes de qualquer escrita.

## Atualização prioritária — CI #1958 e Draft PR #37 (2027-01-01)

- CI #1958 / run `53210056603` concluiu `SUCCESS` no Windows Server 2022 x64, código `b6ef5c0fac175338e9929bf4e6441afaa3875714`. O log comprova Rustfmt/Clippy, toolchain smoke, build Release, seis blocos de testes totalizando 305 pass / 0 fail, execução direcionada do teste real Ollama (1 passed, 91 filtered), verificações arquiteturais e smoke de janela nativa (HWND visível, fechamento e exit code 0).
- Draft PR #37: https://github.com/lmacrifilho-prog/Capri/pull/37; base `mission/M0009-controlled-tool-execution`; evento PR em head `afbfb8e7a642e868e3baf6583fe7a563fa04a9e2`. Permanece aberta em Draft; não fazer merge nem promover para Ready.
- CI da PR #53211738482: última consulta `in_progress`. Job Windows x64 e job Windows 11 ARM64 GUI em execução. Na GUI, checkout, Rust e linker x64 concluídos; build/test pendente de conclusão, captura de tela e upload ainda não executados. Última consulta de artifacts: vazia; logs ativos ainda indisponíveis.
- A PR contém 110 commits, 39 arquivos (+4.376/-122), incluindo documentos de governança/produto e missões relacionadas além de M0013. Fazer revisão de escopo completa antes de qualquer promoção/merge.
- Branch de trabalho continua `mission/M0013-computer-use-read-only-independent-base`; o HEAD documental deve ser consultado novamente antes da próxima escrita. `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`.
- M0013 permanece `IN_PROGRESS`, 0/6 AC PASS, 6/6 NOT_VERIFIED. UIA e captura reais continuam `Unsupported`; não converter sucesso do CI de compilação/lifecycle em PASS de Computer Use.
- Próxima ação: consultar novamente run #53211738482 e PR #37; quando concluírem, inspecionar os dois jobs, os logs e o artefato Windows 11. Se falharem, corrigir apenas o diagnóstico concreto. Preservar `#![forbid(unsafe_code)]`, Rust + GPUI, deny-by-default/fail-closed e OBSERVE sem input ou execução de scripts.
