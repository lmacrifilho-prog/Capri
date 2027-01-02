# M0013 — testes GPUI de cancelamento e descarte (2027-01-02)

## Estado sincronizado

- Base da pilha: PR #42, branch `mission/M0013-uia-read-only-inspection`, HEAD `23eeb3d99b6cb2f47d4d1cb0bb0f19d53df6ede8`.
- PR complementar: #43, branch `mission/M0013-local-observer-gpui`, mantida em Draft.
- A base #42 contém os testes GPUI de cancelamento por limpeza explícita, abandono de rota e destruição da raiz.
- Esta PR acrescenta um caso específico de invalidação de respostas assíncronas antigas.

## Teste complementar da PR #43

`leaving_computer_use_route_cancels_pending_observation_and_invalidates_result`:
- associa um `ObservationContext` pendente à view;
- define uma requisição em curso com request ID 11;
- abandona Computer Use por `select_route`;
- verifica que o contexto foi cancelado, o request ID passou para 12 e a rota ativa retornou a Overview.

O teste não envia input ao desktop nem depende de UIA/Win32 real. Usa o mesmo contexto cooperativo partilhado com a tarefa de observação.

## Controles e limites

- A base #42 também testa clear/cancel e Drop da raiz GPUI; o caso de fechar janela foi removido desta PR para evitar duplicação.
- Os snapshots Domain são zeroizados em Drop na base #42, mas isso não é garantia forense contra cópias internas do GPUI/OS ou clones externos.
- AC-M0013-04 permanece `NOT_VERIFIED`: continuam pendentes os testes/instrumentação independentes de ausência de cópias em logs/stores/provider, retenção interna do framework e egress em todos os caminhos.
- O cancelamento é cooperativo e não interrompe forçosamente uma chamada COM/UIA já bloqueada.
- WGC e OCR continuam fora da view até os gates específicos, incluindo R11/CR-0001.

## Validação

Este HEAD precisa passar Rustfmt, Clippy, workspace tests e Windows 11/GPUI smoke. Testes Cargo locais não foram executados neste ambiente.
