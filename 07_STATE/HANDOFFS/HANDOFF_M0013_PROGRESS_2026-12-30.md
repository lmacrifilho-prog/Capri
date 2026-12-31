# HANDOFF — M0013 em execução / primeiro incremento — 2026-12-30

**Tipo:** MISSION_INCOMPLETE  
**Repo:** https://github.com/lmacrifilho-prog/Capri  
**Branch:** `mission/M0013-computer-use-read-only-independent-base`  
**Head documental atual:** `c571c2f18faad9293d47b4a02edd0235c27c7066`  
**Último commit de código testado:** `f91727b715da24c3bfc7dcb7df19c906e95e621e`  
**Base:** `mission/M0009-controlled-tool-execution` (`5284c50a5e525fe2db7d963769384f17390ed964`)  
**Main:** `4940282a88f95b113654cf379df26d96cdd484f2` (inalterada)

## Governança

- DEC-022/CR-0001 aprovada: M0012 DONE apenas para MCP (7/7 PASS), jamais reabrir.
- FR-014-BROWSER permanece Must e vai para M0017A; manter fail-closed.
- R5/licenças internas e R2/R8/DNS pertencem à auditoria M0017, ainda sem aceite.
- M0013 depende apenas de M0003, M0004 e M0009, concluídas por evidência; M0012 não é dependência.
- PR #32 e PR #34 permanecem independentes e não mescladas. Main não foi alterada.

## Implementação

- Domain: `crates/capri-domain/src/computer_use.rs` — IDs opacos, snapshots, bounds, árvore UIA, password redaction, frame BGRA transitório e limites rígidos.
- Application: `crates/capri-application/src/computer_use.rs` — `ReadOnlyDesktopPort` com três operações (enumerate/inspect/capture), validação de limite/identidade/árvore/frame e testes com fake.
- Módulos expostos pelos `lib.rs`. Nenhuma dependência nova e Cargo.lock inalterado.
- Ainda não há adapter Windows real, worker COM MTA, UI Automation, captura Windows Graphics Capture, OCR local ou integração GPUI.

## CI e bloqueio

- #1797 / `52886522157`: FAIL por rustfmt nos dois módulos.
- #1804 / `52887096765`: FAIL por diferenças de formatação residual.
- #1808 / `52887305254`: FAIL por mais duas diferenças de formatação.
- #1809 / `52887567191`: no último check, Windows x64 `in_progress`, Windows 11 GUI `skipped` pelo evento push. O run valida commit de código `f91727b715da24c3bfc7dcb7df19c906e95e621e`; aguardar o resultado real e ler logs.
- Não abrir PR Draft até o Windows x64 ficar verde. Depois, abrir PR Draft para base `mission/M0009-controlled-tool-execution` para ativar o teste Windows 11 GUI; não mesclar.

## Próximos passos

1. Consultar run #1809 / `52887567191`; corrigir qualquer erro real sem reduzir gates.
2. Se x64 SUCCESS, abrir Draft PR contra M0009 para testar GUI Windows 11.
3. Revisar o diff integral e então implementar adapter Windows em `capri-infrastructure`; worker MTA dedicado, sem transferir COM objects e sem APIs de input.
4. Implementar captura transitória e bounded; manter OCR local estritamente condicionado à janela/região e sem egress.
5. Provar comportamento sem input/side effects em Windows e atualizar evidência por AC.
6. Manter 0/6 PASS enquanto não houver prova direta.

Não fazer merge, release, publicação, não alterar main, não conceder mutação e não reabrir M0012.