# Prompt de continuidade — M0013

Trabalhe exclusivamente em https://github.com/lmacrifilho-prog/Capri, branch mission/M0013-computer-use-read-only-isolated, base mission/M0009-controlled-tool-execution (5284c50a5e525fe2db7d963769384f17390ed964). Não use a branch antiga mission/M0013-computer-use-read-only-independent-base como origem de PR: ela contém 110 commits e alterações de outras missões.

Missão: M0013 — Computer Use — inspeção somente leitura.
Estado: IN_PROGRESS, 0/6 AC PASS, 6/6 NOT_VERIFIED.

Antes de escrever:
1. Confirme HEAD da branch, base M0009, main e PRs.
2. Consulte a CI desta branch e os logs finais.
3. Não use CI #1958 (run 53210056603) da branch antiga como evidência da branch isolada.
4. Preserve o estado de todas as missões concluídas; não reabra M0012.
5. Só abra Draft PR para M0009 depois de SUCCESS integral no Windows x64 e revisão do diff.

Código já presente:
- Domain: contratos, snapshots, IDs opacos, hard limits, password redaction, frame BGRA com zeroização.
- Application: ReadOnlyDesktopPort, validação, deadlines/cancelamento e testes fake.
- Infrastructure: worker COM MTA e enumeração/revalidação de janelas.
- inspect_window e capture_window seguem explicitamente Unsupported.

Pendências reais:
- UIA read-only no worker sem expor COM/UIElement/HWND à Application.
- Captura transitória BGRA com buffer/tempo limitados e descarte/zeroização.
- Stale target, provider failure, timeout, cancelamento, queue-full e teste Windows de ausência de input/side effects.
- Integração de composition root GPUI, se aplicável ao escopo aprovado.

Não adicionar dependências sem revisão de API/features/licença/manutenção e teste. Preservar Rust + GPUI, forbid(unsafe_code), deny-by-default, fail-closed e sem execução de scripts. Não adicionar foco, click, teclado, Invoke, Select ou SetValue ao modo OBSERVE. Não promover AC por documentação, mocks ou build isolado.

Ao final: atualizar evidências M0013 por AC, board, project state, risk register e este prompt. Não alterar main nem fazer merge.


## Atualização de continuidade — 2027-01-01

- CI #1958 / run 53210056603 concluiu SUCCESS no Windows x64 para o snapshot b6ef5c0. Os nove blobs de código/manifests/lockfile na branch isolada têm SHA idêntico. #1958 é evidência adicional do mesmo conteúdo, mas não substitui a CI #1960 da branch isolada.
- CI #1960 / run 53211896579, commit 2ece88ac7ec54c95d3eee70e135ed1bc03bdfe09, continua in_progress; job x64 164782436345 em validação, GUI 164782437965 skipped por push.
- PR #37 está na branch antiga contaminada; não usar essa PR como integração limpa. Não abrir PR da branch isolada antes do x64 SUCCESS de #1960.
- M0013 continua 0/6 AC PASS e 6/6 NOT_VERIFIED; Inspect/Capture continuam Unsupported.
