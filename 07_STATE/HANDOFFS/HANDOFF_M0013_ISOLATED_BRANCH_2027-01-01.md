# Handoff M0013 — branch de integração isolada — 2027-01-01

## Identidade

- Repositório: https://github.com/lmacrifilho-prog/Capri
- Branch: mission/M0013-computer-use-read-only-isolated
- Base: mission/M0009-controlled-tool-execution
- SHA da base: 5284c50a5e525fe2db7d963769384f17390ed964
- Snapshot de código transplantado: b6ef5c0fac175338e9929bf4e6441afaa3875714
- main: 4940282a88f95b113654cf379df26d96cdd484f2, inalterada.

## Motivo do isolamento

A branch antiga mission/M0013-computer-use-read-only-independent-base foi comparada com M0009 e apresentou 110 commits à frente, 0 atrás e 39 arquivos alterados. O diff continha documentos e alterações de M0012/M0017A e outras frentes. Não abrir PR dessa branch para M0009.

O incremento M0013 foi reconstruído sobre o SHA exato da base em um único commit de árvore, preservando somente os nove arquivos de código/manifests/lockfile e documentos/evidências específicos da M0013. A intenção é evitar mistura de missões, não descartar nem reescrever a branch antiga.

## Conteúdo preservado

- Domain: contratos de observação, IDs opacos, limites, password redaction, frame BGRA e zeroização.
- Application: serviço/port somente read-only e testes com adapter fake.
- Infrastructure: worker COM MTA, enumeração e revalidação de janelas, HWND privado ao worker.
- Dependências diretas: zeroize para o domínio e winsafe 0.0.29 para o adapter Windows; lockfile correspondente.
- Documentação: ficha M0013, estado/board/risco específicos, evidências M0013 e pesquisa técnica.

## Limitações conhecidas

- inspect_window e capture_window continuam Unsupported.
- UIA real, Windows Graphics Capture, OCR e composição GPUI não implementados.
- Nenhum teste Cargo local foi executado nesta sessão.
- CI #1958 / run 53210056603 pertence à branch antiga e continua sem conclusão observável; não usar essa execução como evidência da nova branch.
- Todos os critérios permanecem 0/6 PASS, 6/6 NOT_VERIFIED.

## Próximas ações

1. Confirmar o HEAD da branch isolada e sua comparação com M0009.
2. Acompanhar a CI disparada para a branch isolada. Corrigir somente falhas concretas.
3. Após x64 SUCCESS, abrir Draft PR da branch isolada para M0009 para acionar Windows 11 GUI.
4. Não mesclar; revisar logs e artefatos GUI.
5. Implementar UIA read-only no worker apenas após gates, depois captura transitória; preservar forbid(unsafe_code), sem foco, click, teclado, Invoke, Select ou SetValue.

## Governança

- Não usar macrifilho13-netizen/Capri.
- Não usar a branch antiga como origem da PR.
- Não alterar main, não mesclar, não reabrir M0012.
