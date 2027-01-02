# M0013 — zeroização de strings dos snapshots de observação (2027-01-02)

## Relação com a implementação integrada

- Base da implementação de Computer Use/GPUI: PR #42, branch `mission/M0013-uia-read-only-inspection`, commit-base `f47114c95a7ec8fc9cf05d3ffe07ced639375e26`.
- PR complementar: #43, branch `mission/M0013-local-observer-gpui`.
- Esta PR acrescenta zeroização explícita aos snapshots do Domain; a rota GPUI, composição do runtime, worker, cancelamento e apresentação permanecem na PR #42.

## Alteração nesta PR complementar

- `WindowSnapshot::drop` chama `zeroize` em `application_label` e `title`.
- `AutomationElementSnapshot::drop` chama `zeroize` em `control_type`, `automation_id` e `accessible_name`.
- Os campos são limpos quando cada instância desses snapshots é descartada. Clones são instâncias independentes e só são limpos quando o próprio clone é descartado.

## Comportamento do consumidor GPUI na base #42

- Enumeração e inspeção UIA só começam por ação explícita.
- As operações executam no BackgroundExecutor com ObservationContext de 10 segundos; uma nova solicitação cancela o contexto anterior e usa request ID/rota para descartar respostas obsoletas.
- A ação Limpar e a saída da rota cancelam o contexto e removem inventário/inspeção da view.
- A tela declara que os dados não são anexados a conversas, não entram no histórico e não são enviados ao provider.
- A view exibe `accessible_name` ou, na ausência dele, `automation_id` para elementos não password. Para elementos password, substitui os dois por um rótulo fixo de supressão. Ao renderizar, o texto não password é copiado para o elemento GPUI.
- Não há um `Drop` explícito em `CapriRootView` para cancelar o contexto caso a view seja destruída inesperadamente; o timeout de 10 segundos permanece como limite adicional.
- Não há testes GPUI dedicados para clear, navegação, resposta obsoleta, destruição da view ou instrumentação de logs/stores/provider.

## Limites da zeroização

- O `Drop` limpa os campos string dentro de cada snapshot Domain, mas não prova apagamento forense de cópias já produzidas em GPUI, alocações internas de Windows/UIA, memória de driver, dumps ou clones ainda vivos.
- O texto visível renderizado pela GPUI é uma cópia distinta; o `Drop` dos snapshots Domain não demonstra que essa cópia foi zerada.
- A alteração não cria handoff para o modelo, não adiciona persistência nem egress e não adiciona APIs mutáveis.
- WGC/OCR continuam fora da tela GPUI; R11 permanece OPEN enquanto a CR-0001 não for aprovada e validada.

## Estado dos critérios

- AC-M0013-04 permanece **NOT_VERIFIED** até testes end-to-end de ciclo de vida, ausência de logging/persistência/egress e revisão das cópias no consumidor GPUI.
- AC-M0013-01 permanece **NOT_VERIFIED** até fixture com fingerprint independente before/after e contador/event log de input/mutação.
- R5/R7/R9/R11 continuam abertos.

## Validação desta PR

- Exige CI Windows x64 e Windows 11/GPUI no HEAD da PR #43 após sincronização com a base atual.
- Testes Cargo locais não foram executados neste ambiente.
- A inspeção do código confirma somente as chamadas `zeroize` acima; não é uma prova de eliminação global de memória.
