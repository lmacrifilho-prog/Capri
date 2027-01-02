# M0013 — testes GPUI de cancelamento e teardown (2027-01-02)

## Base e alterações

- Base validada para esta proposta: `a71e068b80802ea0326116667e38485c53250977` na branch `mission/M0013-uia-read-only-inspection`.
- PR complementar: #43, branch `mission/M0013-local-observer-gpui`, mantida em Draft e empilhada sobre a PR #42.
- Esta alteração contém somente testes GPUI e a atualização da evidência de AC-M0013-04; não muda contratos Application/Domain/Infrastructure nem APIs de input.

## Testes

1. `leaving_computer_use_route_cancels_pending_observation_and_invalidates_result`
   - Anexa um `ObservationContext` pendente à view.
   - Sai da rota Computer Use por `select_route`.
   - Confirma cancelamento e incremento do request ID, que impede a resposta assíncrona antiga de atualizar a tela.

2. `closing_computer_use_window_cancels_pending_observation_context`
   - Anexa um contexto pendente à raiz GPUI.
   - Libera o handle da entidade, remove a janela por meio do harness GPUI e aguarda o ciclo de eventos.
   - Confirma que o `Drop for CapriRootView` cancela o contexto pendente.

Os testes não enviam input ao desktop e não dependem de UIA/Win32 real. O contexto cancelado é o mesmo objeto compartilhado com a tarefa de observação.

## Limites

- Os testes ainda exigem execução CI Windows x64 e Windows 11/GPUI no HEAD desta PR.
- AC-M0013-04 permanece `NOT_VERIFIED`: ainda faltam provas independentes de ausência de cópias em logs/stores/provider e revisão de retenção de cópias transitórias em GPUI/OS.
- Cancelamento é cooperativo e não interrompe forçosamente uma chamada COM/UIA já bloqueada.
- WGC e OCR continuam fora da tela GPUI até fechamento dos gates próprios, incluindo R11/CR-0001.
- Não houve alteração em `main`, política, permissões ou estado Draft de nenhuma PR.
