# Continuidade Capri — M0013 Computer Use read-only

Use exclusivamente o repositório oficial `https://github.com/lmacrifilho-prog/Capri`. Não use `macrifilho13-netizen/Capri`.

## Estado remoto registrado em 2027-01-01

- `main`: `4940282a88f95b113654cf379df26d96cdd484f2` — não alterada.
- Branch de trabalho: `mission/M0013-computer-use-read-only-independent-base`.
- HEAD após correção Rustfmt: `088af664af0162c779b98f5b041696924f798e24`.
- Missão ativa: M0013, `IN_PROGRESS`, 0/6 AC PASS e 6/6 `NOT_VERIFIED`.
- Dependências M0003, M0004 e M0009 são DONE por evidências nesta linha. M0012 não é dependência.
- M0012 permanece encerrada somente para FR-014-MCP por DEC-022; não reabrir.
- PR #32 continua Draft/open/não mesclada; PR #34 e #35 continuam abertas para CRs. Não há PR de M0013 aberta.

## Última validação

- Run #1834 / `52892273707`, HEAD `75bd11f18ceae003224d15fb4c78e1ef645889c5`: Windows x64 falhou em `cargo fmt --all -- --check` no novo adapter Windows. O smoke crate passou 1/1; o workspace não concluiu a validação. Windows 11 GUI foi skipped no evento push.
- A formatação foi ajustada no commit `088af664af0162c779b98f5b041696924f798e24`.
- Run #1956 / `53209345943`, HEAD `088af664af0162c779b98f5b041696924f798e24`: `in_progress/sem conclusão` na última leitura.
- Evidência #1834: `07_STATE/EVIDENCE/M0013/CI-RUN-1834-2026-12-31.md`.
- Nenhum teste foi executado localmente neste ambiente.

## Implementação existente

- Domain: IDs opacos, snapshots, bounds, limites rígidos, proteção de password fields, frames BGRA limitados e zeroizados.
- Application: `ReadOnlyDesktopPort` com três operações observacionais e validação de limites/identidade/árvore.
- Infrastructure Windows: worker MTA e fila bounded; enumeração Win32 de janelas visíveis; HWND permanece dentro do worker; validação PID/thread/process-start-time; espera em polling e estado terminal unavailable depois de deadline.
- `inspect_window` e `capture_window` ainda retornam `Unsupported`.
- Não há implementação real UIA, Windows Graphics Capture, OCR, integração GPUI ou prova real de ausência de efeitos colaterais. Não afirmar que Computer Use está funcional/completo.

## Próxima ação

1. Consultar o estado e os jobs do CI #1956. Verificar logs do job Windows x64, não apenas o resumo.
2. Se Windows x64 passar integralmente (Rustfmt, Clippy, testes workspace, Release build e smoke nativo), abrir uma Draft PR desta branch contra `mission/M0009-controlled-tool-execution` para executar o job Windows 11 GUI. Não mesclar.
3. Se falhar, corrigir somente a causa comprovada, atualizar a evidência e repetir a validação.
4. Depois do gate de CI, revisar a fronteira de enumeração/identidade e implementar incrementalmente UIA somente leitura em worker COM MTA; não transportar HWND/objetos COM para GPUI/Application.
5. Captura de janela continua separada e deve ser bounded/transitória; nunca persistir frames/screenshots por padrão.
6. Sem APIs mutáveis no OBSERVE: não adicionar clique, teclado, Invoke, Select, SetValue, foco ou input. Não adicionar scripts de execução.
7. Testar explicitamente denial, stale target, timeout, cancelamento, fila cheia e ausência de side effects em Windows real.
8. Só promover AC a PASS com teste e evidência direta, comando, exit code e artifact identificados.

## Restrições permanentes

- Preservar Rust + GPUI e a separação Domain / Application / Infrastructure / Desktop.
- Preservar `#![forbid(unsafe_code)]`, Policy Engine e fail-closed.
- Não adicionar dependências sem revisão de API, licença, manutenção e feature graph.
- Não enfraquecer controles para fazer CI passar.
- Não alterar `main`, não mesclar PR, não publicar release e não reabrir missões concluídas sem aprovação humana explícita.


## Precisão de HEAD na última sincronização (2027-01-01)

- Branch HEAD documental: `4104516e99e71aa3c0d4b1efe09c63a6867c8499`.
- HEAD de código coberto pelo CI #1956 / run `53209345943`: `088af664af0162c779b98f5b041696924f798e24`.
- Os commits posteriores são apenas Markdown; não alegar que CI executou sobre o HEAD documental. Resultado de #1956 deve ser consultado no GitHub antes de qualquer decisão.
