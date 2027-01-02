# M0013 — descarte de strings dos snapshots de observação (2027-01-02)

## Relação com a implementação integrada

- Implementação base: PR #42, branch `mission/M0013-uia-read-only-inspection`, HEAD `9846554e643945c2d8ae6787c4048920c69c5ad7`.
- PR complementar: #43, branch `mission/M0013-local-observer-gpui`.
- A implementação GPUI/runtime/worker está na PR #42. Esta PR não duplica a tela nem a composição.

## Alteração nesta PR complementar

- `WindowSnapshot::drop` aplica `zeroize` a `application_label` e `title`.
- `AutomationElementSnapshot::drop` aplica `zeroize` a `control_type`, `automation_id` e `accessible_name`.
- O ciclo de vida da UI e do worker continua sendo o da PR #42: observação local, ação explícita, cancelamento/limpeza ao sair da rota e rejeição de respostas assíncronas antigas.

## Limites

- A alteração não prova apagamento forense de cópias temporárias em GPUI, alocações internas de Windows/UIA, memória do driver, dumps ou clones retidos por chamadores.
- Não muda o contrato OBSERVE, não adiciona APIs de input e não conecta snapshots a provider/modelo.
- WGC e OCR continuam fora desta UI; R11 permanece aberto enquanto a CR-0001 não for aprovada e validada.
- AC-M0013-04 permanece `NOT_VERIFIED` até testes end-to-end de ciclo de vida, ausência de logging/persistência/egress e revisão da composição completa.
- AC-M0013-01 permanece `NOT_VERIFIED` até fixture com fingerprint independente before/after e contador/event log de input/mutação.
- R5/R7/R9/R11 continuam abertos.

## Validação

- Esta alteração exige CI Windows x64 e Windows 11/GPUI no HEAD da PR #43.
- Testes Cargo locais não foram executados neste ambiente.
