# M0013 — teste GPUI complementar de cancelamento de observação (2027-01-02)

## Estado da pilha

- Repositório: `lmacrifilho-prog/Capri`.
- Base sincronizada: PR #42, branch `mission/M0013-uia-read-only-inspection`, HEAD `5c94b6de0fc92e2238c76265e0d66328f423039e`.
- PR complementar: #43, branch `mission/M0013-local-observer-gpui`, mantida em Draft.
- O HEAD anterior de #43 era `5d24e7176fac868339b6bd011e2aee4fc30c7279`; o run de PR `53319562254` validou esse HEAD antes da sincronização (Windows x64 e Windows 11, ambos SUCCESS). O novo commit de sincronização precisa de sua própria CI.

## Teste complementar

`leaving_computer_use_route_cancels_pending_observation_and_invalidates_result`:

- cria uma view GPUI e um `ObservationContext` pendente;
- define a rota ativa como Computer Use e o `request_id` como 11;
- sai da rota para Overview;
- verifica que o contexto foi cancelado, que o `request_id` passou a 12 e que Overview ficou ativa.

O teste não envia input ao desktop e não depende de UIA/Win32 real. Ele comprova o cancelamento e a atualização do token de requisição na saída da rota.

**Limite da evidência:** apesar do nome do teste, ele não agenda uma operação assíncrona e não injeta uma resposta tardia. Portanto, não prova diretamente que o callback de conclusão rejeita uma resposta obsoleta; essa garantia permanece apoiada pela condição de `request_id`/rota no código, mas não por este teste isoladamente.

## Cobertura já existente na base #42

A base sincronizada contém testes GPUI separados para:
- limpeza explícita da observação e cancelamento do contexto;
- saída da rota Computer Use e cancelamento do contexto;
- destruição da raiz GPUI e cancelamento no `Drop`.

A base também contém a zeroização dos buffers String próprios de `WindowSnapshot` e `AutomationElementSnapshot`. Isso não cobre cópias internas GPUI/OS, clones externos ou alocações do provider nativo.

## Limites e status

- AC-M0013-04 continua `NOT_VERIFIED`: ainda faltam evidências instrumentadas de ausência de cópias em logs/stores, persistência e egress para provider, além da revisão das cópias transitórias do framework.
- O cancelamento é cooperativo; não interrompe forçosamente uma chamada COM/UIA bloqueada.
- WGC e OCR continuam fora da view. A tela não chama `capture_window`, não apresenta preview de pixels e não faz handoff de observações ao modelo/provider.
- AC-M0013-01 também permanece `NOT_VERIFIED`; os testes de lifecycle não substituem fingerprint independente antes/depois nem contador externo de efeitos colaterais.

## Validação

- CI pré-sincronização do HEAD `5d24e7176fac868339b6bd011e2aee4fc30c7279`: run `53319562254`, SUCCESS em Windows x64 e Windows 11.
- CI da base #42 no HEAD `5c94b6de0fc92e2238c76265e0d66328f423039e`: run `53325803962`, SUCCESS em Windows x64 e Windows 11.
- A nova revisão sincronizada exige CI própria. Testes Cargo locais não foram executados neste ambiente.
