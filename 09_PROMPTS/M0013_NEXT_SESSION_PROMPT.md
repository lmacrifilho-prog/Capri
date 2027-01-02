# Prompt de continuidade — Capri — M0013 — 2027-01-02

Use exclusivamente https://github.com/lmacrifilho-prog/Capri. Não use nem consulte macrifilho13-netizen/Capri.

## Estado remoto

- Main: 4940282a88f95b113654cf379df26d96cdd484f2, inalterada.
- Branch ativa: mission/M0013-uia-read-only-inspection.
- HEAD documental: 5769bdccd2c4f79b1e9b98c1c9aa5ab277cfc896.
- HEAD de código Capri: 937aa427aaa58be6f7bf734490a22241911d36e8.
- Workflow atualizado em 353e4023b90e91f51be19c323484f67b7740d89a; filtros Markdown agora incluem !*.md e !**/*.md em push e PR.
- PR #42 aberta/Draft, não mesclada; base mission/M0013-computer-use-read-only-isolated.
- Missão ativa M0013 — Computer Use — inspeção somente leitura, IN_PROGRESS, 0/6 AC PASS, 6/6 NOT_VERIFIED.
- M0003, M0004 e M0009 são dependências concluídas; não reabrir missões concluídas.

## Trabalho no código

- 5be095cfa928b995addd6b5b73d406d3b30cddd2: domínio rejeita snapshots password que exponham AutomationId ou Name.
- 937aa427aaa58be6f7bf734490a22241911d36e8: getters AutomationId/Name não são chamados para password; testes por contador cobrem password e elemento comum.
- A correção bounded queue/Busy da PR #39 já está na linha da PR #42.
- Nenhuma API de input/mutação, dependência ou unsafe first-party foi adicionada.

## CI mais recente

- #2033 / run 53227960587: 2/2 SUCCESS em código antigo bda2a7f; Windows x64 e Windows 11 GUI/UIA smoke. Não cobre os commits de privacidade.
- #2047 / run 53300039468, PR event, HEAD 353e402: ambos os jobs terminaram cancelled durante compilação/validação de workspace; sem erro de compilador/teste observado antes da interrupção; captura skipped e upload sem arquivos foi consequência.
- #2046 / run 53300033045, push event, HEAD 353e402: job x64 continuava in_progress na validação do workspace; job GUI skipped por ser push.
- A série #2038–#2045 foi disparada pelos commits Markdown de continuidade, porque o filtro anterior !**.md não excluía Markdown aninhado; cancel-in-progress substituiu os runs anteriores. Corrigido em 353e402.
- O commit documental final 5769bdc não criou novo run; o filtro corrigido funciona para Markdown-only.
- A validação do código 937aa42 permanece NOT_VERIFIED. Não declarar sucesso nem falha do código com base em runs cancelados; reconsultar #2046 e, se ainda necessário, iniciar uma validação PR com GUI quando não houver run ativo.

## Cargo.lock

- Cargo.lock versionado não inclui uiautomation 0.25.2.
- Artefato #2033: SHA-256 2b0239f188a874ef5b76ddadf89bb19255db42bc3a2a9e3569ed8089213a8c35.
- Artefato #2037 attempt 1: SHA-256 1f8c8e44353e06ecd2c41a4c108aa96f520930acd9a82804be7a69e786635b6c.
- Ambos têm 165098 bytes e incluem UIA 0.25.2, mas diferem. O workflow regenera o lock temporariamente antes de --locked. Estabilizar a resolução transitiva e versionar o lock autêntico do Cargo; não editar versões/checksums manualmente.

## Pendências funcionais

- capture_window continua Unsupported; OCR e composição GPUI do observer não entregues.
- Criar captura nativa read-only com worker separado, limites de buffer, timeout/cancelamento e sem bloquear COM MTA.
- Criar evidências individuais AC-M0013-01..06; manter NOT_VERIFIED até prova direta.
- Vendor UIA contém unsafe COM upstream confinado; crates Capri first-party continuam forbid(unsafe_code).

## Próxima sequência

1. Reconsultar branch, PR #42, main e run #2046; obter estado/logs finais do job x64.
2. Quando não houver run ativo, validar o HEAD de código 937aa42 com Windows x64 e Windows 11 GUI; garantir que o PR check do HEAD atual tenha os dois jobs.
3. Estabilizar o Cargo.lock e retirar bootstrap temporário em alteração separada após validar --locked.
4. Projetar e implementar captura read-only em worker isolado, sem unsafe e sem APIs de input.
5. Fechar evidências por AC antes de considerar M0013 DONE.

## Restrições

Preservar Rust + GPUI, Policy Engine, deny-by-default, fail-closed e fronteiras arquiteturais. Não executar scripts arbitrários. Não adicionar foco, clique, teclado, mouse, Invoke, Select, SetValue ou operações mutáveis ao modo OBSERVE. Não enfraquecer guardas/testes/CI. Não alterar main, mesclar, publicar release, alterar acesso ou promover PR #42 de Draft sem autorização explícita. Não reabrir missões concluídas.

Use evidências remotas atuais; não repetir trabalho entregue.
