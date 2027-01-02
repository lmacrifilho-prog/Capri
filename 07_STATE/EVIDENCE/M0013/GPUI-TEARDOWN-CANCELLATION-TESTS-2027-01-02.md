# M0013 — teste GPUI complementar de cancelamento de observação (2027-01-02)

## Estado da pilha

- Repositório: lmacrifilho-prog/Capri.
- Base sincronizada: PR #42, branch mission/M0013-uia-read-only-inspection, HEAD 7d177db98c433bba51196bd919f0a644c259a81b.
- PR complementar: #43, branch mission/M0013-local-observer-gpui, mantida em Draft.
- O HEAD anterior de #43 era 37518802c560b861fd170606b363a80c8ca4ef17; push run #2135 validou esse código em Windows x64 (SUCCESS), e o job Windows 11 de PR run #2136 passou (SUCCESS). A revisão com esta nova base exige CI própria.

## Teste complementar

leaving_computer_use_route_cancels_pending_observation_and_invalidates_result:

- cria uma view GPUI e um ObservationContext pendente;
- define a rota ativa como Computer Use e o request_id como 11;
- sai da rota para Overview;
- verifica que o contexto foi cancelado, que o request_id passou a 12 e que Overview ficou ativa.

O teste não envia input ao desktop e não depende de UIA/Win32 real. Ele comprova o cancelamento e a atualização do token de requisição na saída da rota.

**Limite da evidência:** apesar do nome do teste, ele não agenda uma operação assíncrona e não injeta uma resposta tardia. Portanto, não prova diretamente que o callback de conclusão rejeita uma resposta obsoleta; essa garantia permanece apoiada pela condição de request_id/rota no código, mas não por este teste isoladamente.

## Cobertura já existente na base #42

A base sincronizada contém testes GPUI separados para:
- limpeza explícita da observação e cancelamento do contexto;
- saída da rota Computer Use e cancelamento do contexto;
- destruição da raiz GPUI e cancelamento no Drop.

A base também contém a zeroização dos buffers String próprios de WindowSnapshot e AutomationElementSnapshot. Isso não cobre cópias internas GPUI/OS, clones externos ou alocações do provider nativo.

## Limites e status

- AC-M0013-04 continua NOT_VERIFIED: ainda faltam evidências instrumentadas de ausência de cópias em logs/stores, persistência e egress para provider, além da revisão das cópias transitórias do framework.
- O cancelamento é cooperativo; não interrompe forçosamente uma chamada COM/UIA bloqueada.
- WGC e OCR continuam fora da view. A tela não chama capture_window, não apresenta preview de pixels e não faz handoff de observações ao modelo/provider.
- AC-M0013-01 também permanece NOT_VERIFIED; os testes de lifecycle não substituem fingerprint independente antes/depois nem contador externo de efeitos colaterais.

## Validação

- CI pré-sincronização do HEAD 37518802c560b861fd170606b363a80c8ca4ef17: run #2135 (push) passou Windows x64; run #2136 (pull_request) passou Windows 11. O job x64 do run #2136 continuava ativo na consulta e foi substituído pela sincronização.
- CI da base #42 no HEAD de código 895fc1a: run #2138 (push) passou Windows x64 e run #2139 passou Windows 11. O HEAD atual inclui atualização documental 7d177db, validada no novo run #2140.
- A nova revisão sincronizada exige CI própria. Testes Cargo locais não foram executados neste ambiente.
