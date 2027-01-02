# Prompt de continuidade — Capri — M0013 — 2027-01-02

Use exclusivamente https://github.com/lmacrifilho-prog/Capri. Não use nem consulte macrifilho13-netizen/Capri.

## Estado remoto

- Main: 4940282a88f95b113654cf379df26d96cdd484f2, inalterada.
- Branch ativa: mission/M0013-uia-read-only-inspection.
- HEAD da branch: 353e4023b90e91f51be19c323484f67b7740d89a (correção do filtro de paths do workflow).
- HEAD de código Capri: 937aa427aaa58be6f7bf734490a22241911d36e8.
- PR #42 aberta/Draft, não mesclada; base mission/M0013-computer-use-read-only-isolated.
- Missão M0013 em IN_PROGRESS, 0/6 AC PASS e 6/6 NOT_VERIFIED.
- M0003, M0004 e M0009 concluídas; não reabrir missões concluídas.

## Código entregue

- 5be095cfa928b995addd6b5b73d406d3b30cddd2: domínio rejeita snapshots password com AutomationId ou Name.
- 937aa427aaa58be6f7bf734490a22241911d36e8: getters AutomationId/Name não são invocados quando is_password=true; testes de contador cobrem password e elemento comum.
- A correção bounded queue/Busy da PR #39 já está incorporada na linha da PR #42; não repetir.
- 353e4023b90e91f51be19c323484f67b7740d89a: filtros Markdown do workflow corrigidos; nenhuma etapa de CI foi removida.

## CI

- #2033 / run 53227960587: 2/2 SUCCESS no HEAD anterior bda2a7f; Windows x64 e Windows 11 GUI com UIA smoke. Não cobre commits posteriores.
- #2036 push e #2037 PR no HEAD 937aa42 foram cancelados após commits Markdown sucessivos. Os eventos #2038–#2045 foram disparados por cada atualização documental; concurrency.cancel-in-progress substituiu execuções anteriores. Não foi observado erro de compilador nesses cancelamentos.
- O filtro !**.md anterior não excluía Markdown aninhado. Corrigido em 353e402 com !*.md e !**/*.md em push e pull_request, mantendo docs/UI_DESIGN_SYSTEM.md.
- #2046 push e #2047 PR no HEAD 353e402 estavam in_progress na última consulta. #2046 só tem x64; #2047 tem x64 e Windows 11 GUI. Reconsultar resultados e logs antes de qualquer declaração de sucesso.
- Confirmar que commits Markdown posteriores não disparam novos workflows após a correção do filtro.

## Cargo.lock

- Cargo.lock versionado não contém uiautomation 0.25.2.
- Artefato #2033: SHA-256 2b0239f188a874ef5b76ddadf89bb19255db42bc3a2a9e3569ed8089213a8c35.
- Artefato #2037 attempt 1 (ID 18466751159): SHA-256 1f8c8e44353e06ecd2c41a4c108aa96f520930acd9a82804be7a69e786635b6c.
- Ambos têm 165098 bytes e incluem UIA 0.25.2, mas diferem. O workflow regenera lock temporariamente antes de --locked; investigar a deriva transitiva e estabilizar resolução antes de versionar lock definitivo. Não editar versões/checksums manualmente.

## Pendências

- capture_window continua Unsupported; OCR e integração GPUI do observer não estão entregues.
- Planejar captura nativa read-only em worker isolado, com limites e timeout/cancelamento; não bloquear worker COM MTA.
- Criar evidência individual AC-M0013-01..06 e manter NOT_VERIFIED até prova direta.
- Vendor UIA 0.25.2 contém unsafe COM upstream confinado; crates first-party Capri preservam forbid(unsafe_code).

## Próximos passos

1. Reconsultar branch, PR #42, main e runs #2046/#2047; obter jobs/logs/artefatos.
2. Completar validação x64 e Windows 11 GUI no código 937aa42 (ou HEAD posterior que o contenha). Push sem GUI não equivale a 2/2.
3. Resolver deriva do lockfile e versionar a saída autêntica do Cargo; remover bootstrap temporário só após validar --locked.
4. Implementar captura read-only com isolamento, limites e cancelamento, sem unsafe nem APIs de input.
5. Completar evidências por AC; não encerrar M0013 prematuramente.

## Restrições

Preservar Rust + GPUI, fronteiras Domain/Application/Infrastructure/Desktop, Policy Engine, deny-by-default e fail-closed. Não habilitar scripts arbitrários. Não adicionar foco, clique, teclado, mouse, Invoke, Select, SetValue ou mutações ao modo OBSERVE. Não enfraquecer guardas, CI ou testes. Não usar unsafe first-party. Não alterar main, mesclar, publicar releases, alterar acesso/branch protection ou mover PR #42 de Draft para Ready sem autorização explícita. Não reabrir missões concluídas.

Use documentos atuais e evidências remotas; não repetir trabalho entregue.
