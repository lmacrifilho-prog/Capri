# Evidência de continuidade — M0013 — CI #2032–#2037 e privacidade password — 2027-01-02

## Identidade e fotografia remota

- Repositório verificado: `lmacrifilho-prog/Capri`.
- `main`: `4940282a88f95b113654cf379df26d96cdd484f2`; não foi alterada.
- Branch ativa: `mission/M0013-uia-read-only-inspection`.
- HEAD de código após as correções de privacidade: `937aa427aaa58be6f7bf734490a22241911d36e8`.
- PR #42: aberta, Draft, não mesclada; base `mission/M0013-computer-use-read-only-isolated` no SHA `246057218530243df0738c1962e5cb8cd51e60cf`.
- PR #42 continua `mergeable=true` / `mergeable_state=clean`, mas permanece Draft por decisão de governança. Nenhuma outra PR foi alterada.

## CI anterior completa

- PR CI #2033 / run `53227960587`, HEAD de código `bda2a7f9cf29c9c26f67a8eb5aee690b00308aca`: **2/2 SUCCESS**.
- Job Windows x64 MSVC / Rust 1.100.1: SUCCESS, incluindo bootstrap temporário do Cargo.lock, patch/read-only dependency checks e validação da toolchain/workspace/lifecycle.
- Job Windows 11 Enterprise desktop / native GUI smoke: SUCCESS, incluindo compilação/testes do target x64, `-UiaReadOnlySmoke`, ciclo de vida e upload da captura.
- Artefatos da execução #2033:
  - GUI: ID `18437233616`, `capri-windows11-desktop-53227960587`, 640226 bytes.
  - Cargo.lock gerado: ID `18436068472`, `capri-generated-cargo-lock-53227960587`.
- A #2033 valida o código até o HEAD `bda2a7f`, não os dois commits posteriores de privacidade.

## Correções desta sessão

1. Commit `5be095cfa928b995addd6b5b73d406d3b30cddd2` — `test(M0013): reject all labels on password elements`.
   - O domínio agora rejeita snapshot `is_password=true` com `AutomationId` OU nome acessível.
   - O teste cobre ambos os metadados separadamente.
2. Commit `937aa427aaa58be6f7bf734490a22241911d36e8` — `test(M0013): prove password labels are never queried`.
   - Extraída a decisão de leitura de labels para `read_element_labels`.
   - Quando `is_password=true`, a closure que consulta AutomationId/Name não é chamada.
   - Testes confirmam contador de chamadas igual a zero para password e uma chamada para elemento comum.
   - Nenhuma dependência nova, API de input, operação mutável ou `unsafe` first-party foi adicionada.

## Validação do HEAD atual

- Push CI #2036 / run `53299144778`, evento `push`, HEAD `937aa427aaa58be6f7bf734490a22241911d36e8`: continuava em andamento na última consulta; job x64 na validação completa, GUI skipped por evento push.
- PR CI #2037 / run `53299149519`, evento `pull_request`, mesmo HEAD: tentativa 1 terminou `cancelled`. Os dois jobs foram interrompidos enquanto compilavam dependências/workspace; os logs mostram `The operation was canceled`, sem erro de compilador identificado. O step de captura GUI foi skipped e o upload reportou ausência de arquivos como efeito secundário.
- A tentativa 2 foi iniciada por rerun do job GUI: novo job Windows 11 ID `165062815702` estava `in_progress`; o job x64 da tentativa 2 (`165062817358`) continuava `cancelled`, pois a reexecução desse job foi rejeitada enquanto o run já estava em andamento. Acompanhar o job GUI e depois reexecutar o x64 cancelado apenas se a execução push #2036 não concluir a validação equivalente.
- Nenhuma validação de workspace, teste novo ou smoke final do HEAD `937aa42` foi concluído até este registro. Não classificar #2037 attempt 1 como FAIL de código nem como PASS.
- Testes Cargo locais: NÃO EXECUTADOS; o workspace não foi montado neste ambiente e `cargo` não está instalado aqui. A validação relevante deve vir dos runs Windows no SHA exato.
- O live UIA smoke está incluído no job Windows 11 PR; o smoke completo de #2033 passou em HEAD anterior. Não confundir isso com comprovação de captura de tela pelo adapter.

## Divergência do Cargo.lock

- `Cargo.lock` versionado na branch: blob SHA `83832c1fe15e560e3afb21d27687bde8863abc75`, 163682 bytes. A leitura integral não encontrou pacote `uiautomation`.
- Artefato autêntico de CI #2033: 165098 bytes, contém `uiautomation 0.25.2`; SHA-256 `2b0239f188a874ef5b76ddadf89bb19255db42bc3a2a9e3569ed8089213a8c35`.
- Artefato gerado pelo Cargo na CI #2037 attempt 1 (ID `18466751159`): também 165098 bytes, contém `uiautomation 0.25.2`; SHA-256 `1f8c8e44353e06ecd2c41a4c108aa96f520930acd9a82804be7a69e786635b6c`.
- Os hashes diferentes mostram que `cargo generate-lockfile` resolveu versões transitivas diferentes entre execuções; o bootstrap temporário não constitui lock determinístico/versionado. Precisamos identificar a causa (índice atualizado, faixa de versão, Cargo/toolchain ou ausência de lock) e estabilizar a resolução antes de commitar um lock.
- O workflow regenera `Cargo.lock` antes dos comandos `--locked`, portanto jobs verdes ainda não provam que o lockfile versionado reproduz o grafo atual sem bootstrap.
- Não foi feita edição manual nem substituição do lock nesta sessão. Próximo passo: resolver e validar o lockfile autêntico com resolução estável, versioná-lo e só então remover bootstrap em alteração separada. Não ampliar faixas nem editar checksums manualmente.

## Estado dos critérios e limitações funcionais

- M0013 permanece `IN_PROGRESS`; **0/6 AC PASS, 6/6 NOT_VERIFIED** até revisão por critério e evidências individuais.
- Enumeração/revalidação de janelas e inspeção UIA estão no worker COM MTA; o contrato Application continua somente enumeração/inspeção/captura.
- `capture_window` ainda retorna `Unsupported`; captura nativa pelo adapter, OCR e integração visual específica do Computer Use na GPUI não estão entregues.
- Não existe evidência end-to-end suficiente para promover AC-M0013-01/02/03/04.
- A guarda arquitetural read-only e build/test completos passaram em #2033 no SHA anterior; revalidar no #2037. Não promover AC-05/06 automaticamente só pela CI ou pela inspeção estática.
- Vendor UIA 0.25.2 contém internals `unsafe` herdados para COM, confinados ao vendor/Infrastructure. Os crates Capri first-party mantêm `forbid(unsafe_code)`. Não afirmar que todo o repositório/dependências não contém unsafe.

## Próximo gate

1. Reconsultar #2036 e #2037 no SHA `937aa427...`; obter os dois jobs, logs e artefatos; separar push de PR.
2. Se #2037 passar 2/2, registrar que os novos testes password foram validados naquele HEAD.
3. Resolver o Cargo.lock versionado desatualizado com o lockfile gerado pelo Cargo, sem edição manual.
4. Desenvolver a capacidade de captura em fluxo isolado, bounded e cancelável; não bloquear o worker COM MTA com operação síncrona potencialmente longa.
5. Criar evidência individual AC-M0013-01..06; manter a missão aberta enquanto houver critério ou função obrigatória NOT_VERIFIED.

Nenhuma alteração de `main`, merge, publicação, mudança de acesso, promoção da PR Draft ou abertura de permissão foi realizada.



## Errata — causa dos cancelamentos CI e correção do filtro (2027-01-02)

- A sequência de runs #2038–#2045 foi disparada pelos commits Markdown de continuidade desta sessão. O filtro antigo !**.md não excluía todos os caminhos Markdown aninhados em 07_STATE/, 05_MISSIONS/ e 09_PROMPTS/.
- O workflow usa concurrency.cancel-in-progress: true; cada evento pull_request na PR #42 substituiu/cancelou a execução anterior. Isso explica os cancelamentos de #2037 attempt 1/2 e dos runs #2038–#2045. Não foi demonstrada falha de compilador ou de teste nesses cancelamentos.
- Os commits documentais também substituíram o push #2036. O cancelamento foi consequência da sequência de atualizações da branch, não uma falha do código Capri.
- Correção em .github/workflows/windows-ci.yml, commit 353e4023b90e91f51be19c323484f67b7740d89a: acrescentados !*.md e !**/*.md nos filtros paths de push e pull_request, preservando docs/UI_DESIGN_SYSTEM.md. Nenhuma etapa/validação foi removida.
- Runs #2046 (push) e #2047 (PR) foram iniciados no HEAD 353e402. Na consulta mais recente, ambos estavam in_progress; #2046 tinha somente x64 e #2047 tinha x64 + Windows 11 GUI.
- Este ajuste documental é planejado como Markdown-only; confirmar que o filtro corrigido não inicia nova execução.


## Fechamento de CI desta sessão — atualização final 2027-01-02

- Branch HEAD documental: 5769bdccd2c4f79b1e9b98c1c9aa5ab277cfc896. O código Capri continua em 937aa427aaa58be6f7bf734490a22241911d36e8; workflow atualizado em 353e4023b90e91f51be19c323484f67b7740d89a.
- CI #2047 / run 53300039468, PR event, HEAD 353e402: terminou cancelled em ambos os jobs. A compilação/teste foi cancelada antes da validação do workspace; captura ficou skipped; upload reportou ausência do artefato como consequência. Nenhum erro de compilador/teste foi observado antes da interrupção.
- CI #2046 / run 53300033045, push event, HEAD 353e402: continuava in_progress no job Windows x64, na etapa “Validate toolchain, smoke crate, workspace, and native window lifecycle”; job GUI skipped pelo evento push. Não há resultado final para registrar.
- Commit documental 5769bdc, feito após a correção dos paths, não gerou novo workflow. Isso confirma que as exclusões !*.md e !**/*.md corrigiram os disparos por Markdown aninhado.
- Resultado global: a CI do código 937aa42 permanece NOT_VERIFIED neste ciclo; #2033 anterior (bda2a7f) passou 2/2, mas não cobre os dois commits de privacidade. Não classificar os runs cancelados como falha do código nem como sucesso.
