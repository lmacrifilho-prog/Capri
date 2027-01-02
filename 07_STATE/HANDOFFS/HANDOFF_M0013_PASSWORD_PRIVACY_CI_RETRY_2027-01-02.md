# Handoff M0013 — validação interrompida e correção password — 2027-01-02

## Identidade confirmada

- Repositório exclusivo: https://github.com/lmacrifilho-prog/Capri
- Branch de trabalho: `mission/M0013-uia-read-only-inspection`
- Código HEAD: `937aa427aaa58be6f7bf734490a22241911d36e8`
- `main`: `4940282a88f95b113654cf379df26d96cdd484f2` (inalterada)
- PR #42: aberta/Draft, não mesclada; base `mission/M0013-computer-use-read-only-isolated` no SHA `246057218530243df0738c1962e5cb8cd51e60cf`.
- Dependências M0003, M0004 e M0009 permanecem concluídas. M0012 não é dependência e não deve ser reaberta.

## Trabalho entregue neste ciclo

- Commit `5be095cfa928b995addd6b5b73d406d3b30cddd2`: o domínio rejeita snapshot password que exponha AutomationId ou Name; testes cobrem ambos.
- Commit `937aa427aaa58be6f7bf734490a22241911d36e8`: a consulta de labels está encapsulada em closure; teste usa contador para comprovar que getters de AutomationId/Name não são chamados em elemento password e que elemento comum os consulta.
- Não foram adicionados métodos de input/foco/mutação, dependências, execução de scripts ou unsafe first-party.
- A correção de queue contention da PR #39 já está incluída na linha #42; não reaplicar.

## Estado CI por HEAD

- #2033 / run `53227960587`: 2/2 SUCCESS em HEAD anterior `bda2a7f9cf29c9c26f67a8eb5aee690b00308aca`. Incluiu Windows x64 e Windows 11 GUI com UIA read-only smoke e upload da captura. Artefatos: GUI `18437233616`; Cargo.lock gerado `18436068472`.
- #2036 / run `53299144778`, evento push, HEAD `937aa42`: última consulta mostrou job x64 ainda `in_progress` na validação workspace/toolchain; job GUI skipped por evento push.
- #2037 / run `53299149519`, evento PR, HEAD `937aa42`: tentativa 1 foi `cancelled` durante compilação de dependências/workspace. Logs mostram `The operation was canceled`, sem erro de compilador identificado. Job GUI não chegou à captura; upload sem arquivos é consequência do cancelamento.
- Tentativa 2 de #2037: job GUI ID `165062815702` foi reiniciado e estava `in_progress`; job x64 ID `165062817358` permaneceu `cancelled` após a tentativa de reexecução ter sido recusada porque o run já estava em andamento.
- Não marcar o novo HEAD como validado até concluir a job GUI da tentativa 2 e obter uma validação x64 completa no mesmo SHA (via #2036, rerun, ou nova execução PR).

## Cargo.lock — risco concreto

- `Cargo.lock` versionado (blob `83832c1fe15e560e3afb21d27687bde8863abc75`, 163682 bytes) não inclui `uiautomation`.
- Artefato #2033: 165098 bytes, SHA-256 `2b0239f188a874ef5b76ddadf89bb19255db42bc3a2a9e3569ed8089213a8c35`.
- Artefato #2037 attempt 1 (ID `18466751159`): 165098 bytes, inclui `uiautomation 0.25.2`, SHA-256 `1f8c8e44353e06ecd2c41a4c108aa96f520930acd9a82804be7a69e786635b6c`.
- Os dois arquivos gerados por `cargo generate-lockfile` têm o mesmo tamanho, mas hashes diferentes; resoluções transitivas variaram entre execuções. Não incorporar nenhum artefato sem revisão/decisão da resolução correta. O workflow atualmente regenera o lock temporariamente, antes de usar `--locked`. Remover esse bootstrap apenas após versionar/validar lockfile estável.
- Nenhuma edição de `Cargo.lock` feita neste ciclo.

## Estado funcional e critérios

- M0013 permanece `IN_PROGRESS`, 0/6 AC PASS, 6/6 NOT_VERIFIED; não reclassificar por mera conclusão parcial de CI.
- UIA read-only está no worker COM MTA e smoke ao vivo estava incluído em #2033; #2037 precisa validar o HEAD atual.
- `capture_window` continua `Unsupported`. OCR e composição GPUI do observer estão pendentes.
- Vendor `uiautomation 0.25.2` contém internals unsafe COM herdados e permanece isolado. Crates Capri first-party mantêm `forbid(unsafe_code)`.
- Testes Cargo locais não executados; workspace não montado/Cargo não instalado neste ambiente.

## Próximas ações obrigatórias

1. Reconsultar #2036 e #2037 attempt 2 no HEAD `937aa42`; coletar status dos jobs, logs e artefatos.
2. Se #2037 attempt 2 concluir apenas GUI, obter uma validação x64 completa do mesmo HEAD: aguardar #2036 ou reexecutar o job x64 cancelado quando permitido.
3. Revisar o lockfile gerado no run atual; como os hashes diferem entre execuções, explicar/controlar a resolução de dependências e versionar somente após validação.
4. Implementar captura read-only com limites e cancelamento em worker isolado, sem bloquear o worker COM MTA. Não introduzir unsafe; inspecionar documentação/API e dependências antes.
5. Criar evidência individual AC-M0013-01..06 e revisar cada critério com prova direta. Manter critérios NOT_VERIFIED até então.

## Limites de governança

Não alterar `main`; não mesclar; não publicar release; não alterar acesso/branch protection; não mover PR #42 de Draft para Ready; não reabrir missões concluídas; não habilitar execução arbitrária de scripts; não adicionar foco, clique, teclado, mouse, Invoke, Select ou SetValue ao modo read-only; não enfraquecer Policy Engine, deny-by-default ou fail-closed.



## Errata — causa dos cancelamentos CI e correção do filtro (2027-01-02)

- A sequência de runs #2038–#2045 foi disparada pelos commits Markdown de continuidade desta sessão. O filtro antigo !**.md não excluía todos os caminhos Markdown aninhados em 07_STATE/, 05_MISSIONS/ e 09_PROMPTS/.
- O workflow usa concurrency.cancel-in-progress: true; cada evento pull_request na PR #42 substituiu/cancelou a execução anterior. Isso explica os cancelamentos de #2037 attempt 1/2 e dos runs #2038–#2045. Não foi demonstrada falha de compilador ou de teste nesses cancelamentos.
- Os commits documentais também substituíram o push #2036. O cancelamento foi consequência da sequência de atualizações da branch, não uma falha do código Capri.
- Correção em .github/workflows/windows-ci.yml, commit 353e4023b90e91f51be19c323484f67b7740d89a: acrescentados !*.md e !**/*.md nos filtros paths de push e pull_request, preservando docs/UI_DESIGN_SYSTEM.md. Nenhuma etapa/validação foi removida.
- Runs #2046 (push) e #2047 (PR) foram iniciados no HEAD 353e402. Na consulta mais recente, ambos estavam in_progress; #2046 tinha somente x64 e #2047 tinha x64 + Windows 11 GUI.
- Este ajuste documental é planejado como Markdown-only; confirmar que o filtro corrigido não inicia nova execução.

## Snapshot final para a retomada

- Branch HEAD: 353e4023b90e91f51be19c323484f67b7740d89a; código Capri: 937aa427aaa58be6f7bf734490a22241911d36e8.
- Main: 4940282a88f95b113654cf379df26d96cdd484f2, inalterada.
- PR #42 permanece aberta/Draft e não mesclada.
- CI #2046 push e #2047 PR estavam in_progress na última consulta; #2047 é o único dos dois que inclui job Windows 11 GUI.
- Cancelamentos anteriores decorreram de commits Markdown que acionaram novas execuções PR e cancel-in-progress. Corrigido no workflow em 353e402.


## Fechamento de CI desta sessão — atualização final 2027-01-02

- Branch HEAD documental: 5769bdccd2c4f79b1e9b98c1c9aa5ab277cfc896. O código Capri continua em 937aa427aaa58be6f7bf734490a22241911d36e8; workflow atualizado em 353e4023b90e91f51be19c323484f67b7740d89a.
- CI #2047 / run 53300039468, PR event, HEAD 353e402: terminou cancelled em ambos os jobs. A compilação/teste foi cancelada antes da validação do workspace; captura ficou skipped; upload reportou ausência do artefato como consequência. Nenhum erro de compilador/teste foi observado antes da interrupção.
- CI #2046 / run 53300033045, push event, HEAD 353e402: continuava in_progress no job Windows x64, na etapa “Validate toolchain, smoke crate, workspace, and native window lifecycle”; job GUI skipped pelo evento push. Não há resultado final para registrar.
- Commit documental 5769bdc, feito após a correção dos paths, não gerou novo workflow. Isso confirma que as exclusões !*.md e !**/*.md corrigiram os disparos por Markdown aninhado.
- Resultado global: a CI do código 937aa42 permanece NOT_VERIFIED neste ciclo; #2033 anterior (bda2a7f) passou 2/2, mas não cobre os dois commits de privacidade. Não classificar os runs cancelados como falha do código nem como sucesso.
