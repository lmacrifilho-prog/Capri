# M0009 — Pipeline de aplicação, auditoria e validação final

**Data:** 2026-12-22  
**Branch:** mission/M0009-controlled-tool-execution  
**Commit de código validado:** `3fb53d902140a59190c96f5c94623e25872fff2a`  
**PR:** #8 — Draft, empilhada sobre mission/M0008-conversation-context-history; não mesclada.  
**Estado:** **DONE — 7/7 AC PASS**.

## Implementação
- Domain contracts/manifests/schemas; Application registry, policy deny-by-default, approval service/ledger single-use, dispatcher com revalidação, timeout/cancelamento, byte limits e teto de quatro workers.
- ToolApprovalPort separado do principal Model; aprovação vinculada à invocação exata; ausência/negação de port fail-closed.
- Executor read-only text-metrics.
- Audit SQLite metadata-only, teste de persistência/reopen e composição no bootstrap Windows sob diretório protegido.
- Bootstrap não concede grants automaticamente; falhas de storage/factory mantêm dispatcher indisponível.

## CI final #567
- URL: https://github.com/lmacrifilho-prog/Capri/actions/runs/51148576612
- Resultado: 2/2 SUCCESS, HEAD validado `3fb53d902140a59190c96f5c94623e25872fff2a`.
- Windows x64 job 157962825309: Rustfmt, Clippy, 180 testes workspace, smoke real Ollama (1 teste adicional), build release, janela nativa e encerramento limpo.
- Windows 11 Enterprise GUI job 157962825929: 180 testes workspace, build release, janela nativa, resize/DPI, Tab/Enter, foco/seleção e encerramento limpo.
- Testes AC-01..07 passaram nos dois jobs.

## Captura GUI inspecionada
- Artefato #17586491309: https://github.com/lmacrifilho-prog/Capri/actions/runs/51148576612/artifacts/17586491309
- Sete itens: captura inicial, Provedores, foco, selecionado, resize small/large e métricas.
- As capturas principal, Provedores e foco foram abertas e revisadas.
- O runner negou foreground activation; a captura foi feita por PrintWindow no HWND Capri previamente validado. Navegação/resize/fechamento foram testados e aprovados. Não afirmar que foreground activation foi testada.

## Estado dos ACs
| AC | Estado |
|---|---|
| AC-M0009-01 | PASS |
| AC-M0009-02 | PASS |
| AC-M0009-03 | PASS — enforcement/approval backend; veja limitação |
| AC-M0009-04 | PASS |
| AC-M0009-05 | PASS |
| AC-M0009-06 | PASS |
| AC-M0009-07 | PASS |

PASS: 7/7; FAIL: 0; NOT_VERIFIED: 0.

## Limitações e gates residuais
- Broker/modal GPUI de aprovação humana ainda não está conectado. O port de aplicação e os testes backend estão aprovados; o bootstrap não concede grants e não ativa tools sensíveis.
- B-008/M0009-R6 é gate obrigatório antes de conceder qualquer grant ou expor a primeira tool Sensitive/Destructive: a UI deve mostrar ação, alvo, consequência e escopo e exigir decisão humana explícita.
- Teste concorrente cobre deterministicamente quatro slots e a rejeição da quinta chamada; não é stress prolongado.
- Runner não permitiu ativação de primeiro plano; captura por PrintWindow no HWND verificado.

PR #7 e #8 continuam Draft; main permanece `4940282a88f95b113654cf379df26d96cdd484f2`.
