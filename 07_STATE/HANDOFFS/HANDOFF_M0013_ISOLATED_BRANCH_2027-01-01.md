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


## Atualização do gate — CI #1958 final e CI #1960 isolada (2027-01-01)

- CI #1958 terminou **SUCCESS** no Windows x64 no código `b6ef5c0fac175338e9929bf4e6441afaa3875714`. Logs finais confirmam Rustfmt, Clippy `-D warnings`, testes do workspace, Release build, Ollama real e janela nativa encerrada corretamente. A etapa Windows 11 GUI foi `skipped` por evento push.
- Os nove blobs dos arquivos de código/manifests/lockfile na branch isolada têm SHA idêntico aos do snapshot #1958. Portanto o conteúdo de código é idêntico; ainda assim, a branch isolada deve concluir sua própria CI.
- CI #1960 / run `53211896579`, SHA `2ece88ac7ec54c95d3eee70e135ed1bc03bdfe09`: `in_progress` na última consulta. Job x64 `164782436345` está no step de validação; job GUI `164782437965` foi `skipped` por evento push. Log enquanto ativo respondeu `BlobNotFound`.
- PR #37 é da branch antiga `mission/M0013-computer-use-read-only-independent-base`, HEAD `afbfb8e7a642e868e3baf6583fe7a563fa04a9e2`, 39 arquivos/110 commits sobre a base. Não é a PR de integração limpa; permanecer Draft e não mesclar.
- Branch de integração limpa: `mission/M0013-computer-use-read-only-isolated`, HEAD `2ece88ac7ec54c95d3eee70e135ed1bc03bdfe09`, 1 commit à frente, 0 atrás, 22 arquivos específicos de M0013.
- Próximo gate: esperar resultado final do Windows x64 de #1960. Se SUCCESS, conferir se existe PR da branch isolada; se não houver, abrir Draft PR para `mission/M0009-controlled-tool-execution` para disparar a job Windows 11 GUI. Não mesclar.
- M0013 permanece 0/6 AC PASS e 6/6 NOT_VERIFIED; Inspect/Capture continuam Unsupported.
