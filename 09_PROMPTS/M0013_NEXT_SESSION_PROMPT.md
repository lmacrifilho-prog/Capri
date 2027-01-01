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


## Continuidade — PR #38/#39 (2027-01-01)

- Estado permanece `IN_PROGRESS`; 0/6 AC PASS, 6/6 `NOT_VERIFIED`.
- PR #38: `mission/M0013-computer-use-read-only-isolated`, head de código `246057218530243df0738c1962e5cb8cd51e60cf`, base M0009; CI #1964 / run `53212481787` ainda `in_progress` na última consulta (x64 e Windows 11 GUI).
- PR #39: `fix/M0013-worker-queue-contention`, head de código `09925182d8a9c901e5a7d517618c2f7bbfbbeba3`, empilhada sobre #38; CI #1965 / run `53213119464` ainda `in_progress` (x64 e Windows 11 GUI).
- Correção #39: `Full` → `Busy` sem inutilizar worker; `Disconnected` → `WorkerUnavailable` e indisponibilidade; dois testes unitários. Validar logs finais antes de aceitar.
- Nenhum teste Cargo local foi executado neste ciclo; workspace não montado. Nenhum AC foi promovido.
- Próximo passo: atualizar o estado real dos runs; inspecionar jobs/logs/artefatos; revisar diffs; continuar a mesma M0013. Não reabrir M0012, não usar PR #37 como origem limpa, não mesclar nem tocar em `main`.


## Última fotografia de CI — 2027-01-01

- PR #38 / #1964: job Windows 11 GUI SUCCESS, incluindo captura e upload; job Windows x64 ainda in_progress.
- PR #39 / #1967: ambos os jobs Windows x64 e Windows 11 ainda in_progress; #1965 e #1966 canceladas.
- Não houve teste Cargo local nesta sessão. M0013 permanece 0/6 AC PASS e 6/6 NOT_VERIFIED.
- Próximo passo: atualizar os resultados finais das duas CI e inspecionar artefatos/logs antes de promover qualquer AC.

## Última fotografia — CI #1960/#1964 (2027-01-01)

- PR #38 / run #1964: 2/2 SUCCESS, Windows x64 e Windows 11 GUI. 305 testes workspace, Clippy, Rustfmt, Release build, Ollama real e captura da janela.
- Run #1960 também SUCCESS x64. Compare com #1964 tem somente oito arquivos Markdown; o snapshot de código é idêntico.
- PR #39 / run #1967 permanece em execução no x64; GUI cancelado nesta tentativa. A correção da fila ainda não tem validação própria completa.
- M0013 continua IN_PROGRESS, 0/6 AC PASS, 6/6 NOT_VERIFIED.
- Ver evidência CI-RUN-1960-1964-SUCCESS-2027-01-01.md.



## Próxima fatia técnica — UI Automation read-only (proposta, 2027-01-01)

Antes de implementar, ler 07_STATE/EVIDENCE/M0013/UIA-READONLY-IMPLEMENTATION-PLAN-2027-01-01.md. Não adicionar dependência nem alterar Cargo.lock antes da validação própria da correção PR #39/CI #1968.

Pesquisa verificada: chamadas UIA do binding windows 0.62.2 são unsafe e não devem ser usadas diretamente sob forbid(unsafe_code). A candidata de wrapper é uiautomation 0.25.1 com default-features=false, mas os tipos UIAutomation/UIElement/UITreeWalker são !Send/!Sync e a API base ainda expõe click, send_keys, set_focus e try_focus. A crate deve ficar estritamente privada no worker MTA de Infrastructure; nunca exportar tipos UIA e nunca chamar métodos mutáveis. Usar new_direct dentro do COM guard existente e percorrer com TreeWalker de forma limitada, não materializar Vec de todos os filhos. Consultar o plano para requisitos de password redaction, revalidação, lockfile e testes Windows.

## Última fotografia de CI — #1965 tentativa 3 (2027-01-01)

- PR #39 / run 53213119464 / tentativa 3 / SHA de código 09925182d8a9c901e5a7d517618c2f7bbfbbeba3: os jobs Windows x64 e Windows 11 estão IN_PROGRESS na última consulta.
- X64 job 164791500836: setup/checkout/toolchain SUCCESS; workspace validation em execução.
- GUI job 164791500395: setup/checkout/toolchain/linker SUCCESS; build/test em execução; captura ainda pendente.
- SHA do código comparado ao head documental atual 858113c5adae7a53dbfdca0fe46e4270b92bd8e8: 16 commits documentais/9 arquivos Markdown somente; nenhum código alterado.
- #1967 tentativa 2 e #1968 tentativa 2 canceladas. Não declarar PASS.
- #1964 PR #38 está 2/2 SUCCESS. M0013 continua 0/6 AC PASS e 6/6 NOT_VERIFIED.


## Estado vigente de continuidade — 2027-01-01

- Missão que deve continuar: M0013 (0/6 PASS, 6/6 NOT_VERIFIED), não iniciar missão nova.
- Repo oficial lmacrifilho-prog/Capri; main 4940282a88f95b113654cf379df26d96cdd484f2, não tocar.
- CI #1965/PR #39 terminou 2/2 SUCCESS. Corrigiu Busy/WorkerUnavailable.
- Branch atual de implementação: mission/M0013-uia-read-only-inspection; ver CURRENT_CONTEXT e HANDOFF_M0013_UIA_READONLY_2027-01-01.md.
- UIA 0.25.1 pinada com defaults desligados; código inicial em Infrastructure/worker MTA para inspeção read-only; sem captura nem OCR.
- Cargo.lock ainda pré-dependência. CI push #1984 run 53217528273 está pending sem jobs. Primeiro obter Cargo.lock gerado pelo runner a partir do bloco base64 dos logs e commitar o texto exato; então remover bootstrap temporário e passar CI padrão x64 + Windows 11.
- Testes Cargo locais não executados. Não promover AC; não mergear PR ou tocar em main.