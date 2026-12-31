# PROMPT DE CONTINUIDADE — CAPRI / M0013 COMPUTER USE READ-ONLY

Retome exclusivamente M0013. Antes de editar, verifique branch, HEAD, status de CI e integridade de cada alteração. Preserve trabalho existente.

## Estado atual verificado em 2026-12-30 (BRT)

- Repo: https://github.com/lmacrifilho-prog/Capri
- Branch: `mission/M0013-computer-use-read-only-independent-base`.
- Head documental registrado: `c571c2f18faad9293d47b4a02edd0235c27c7066`.
- Último commit de código enviado ao CI: `f91727b715da24c3bfc7dcb7df19c906e95e621e`.
- Base: `mission/M0009-controlled-tool-execution`, commit `5284c50a5e525fe2db7d963769384f17390ed964`.
- Run #1809 / `52887567191` estava `in_progress` no último check; consultar jobs/logs. O job Windows 11 GUI foi ignorado por ser push.
- Runs #1797, #1804 e #1808 falharam exclusivamente em formatação rustfmt dos módulos novos; todas as diferenças observadas foram corrigidas no HEAD de código f917. Não assumir aprovação sem checar #1809.
- Main permanece `4940282a88f95b113654cf379df26d96cdd484f2`; não fazer merge ou release.
- M0013 `IN_PROGRESS`, 0/6 AC PASS, 6/6 NOT_VERIFIED. M0003/M0004/M0009 DONE por evidência; M0012 não é dependência.

## Código já presente

- `crates/capri-domain/src/computer_use.rs`: tipos read-only, IDs opacos, snapshots, validação de árvore, password redaction, frame BGRA limitado e testes.
- `crates/capri-application/src/computer_use.rs`: port com apenas enumerate/inspect/capture, validação e fake adapter tests.
- Os dois `lib.rs` expõem os módulos.
- Nenhuma dependência nova; `Cargo.lock` inalterado.
- Não há adapter Windows real, worker COM MTA, UIA real, Windows Graphics Capture, OCR ou integração GPUI. Não afirmar funcionalidade.

## Revisão de dependências

- Ler `07_STATE/EVIDENCE/M0013/ADAPTER-DEPENDENCY-REVIEW-2026-12-30.md`.
- `uiautomation` não foi adicionada: default features incluem input/control e API core contém `set_focus`; só considerar após auditoria e encapsulamento explícito.
- `wgc 3.1.0` é candidato para captura, ainda sem implementação/prova. Não instalar sem avaliar licenças, feature graph, Cargo.lock e testes Windows.
- UIA deve rodar em thread longa MTA sem janelas, e todos objetos COM precisam permanecer no worker. GPUI recebe snapshots serializados apenas. Ver `03_ARCHITECTURE/COMPUTER_USE_ARCHITECTURE.md`, `CONCURRENCY_AND_ASYNC.md` e `WINDOWS_INTEGRATION.md`.

## Próximas ações

1. Resolver e registrar o resultado de CI #1809. Não inventar resultado.
2. Com Windows x64 SUCCESS, abrir uma Draft PR para base `mission/M0009-controlled-tool-execution` a fim de disparar Windows 11 GUI; não mesclar.
3. Revisar o diff completo e implementar adapter Windows em `capri-infrastructure`: worker COM MTA serializado, queue bounded, estado timeout/unknown fail-closed, IDs efêmeros, revalidação PID/start-time/HWND e snapshots sem handles/COM objects.
4. Implementar captura de janela bounded e transitória; nunca reter frames/screenshots por padrão.
5. Implementar fallback OCR local só quando UIA estiver ausente/incompleta e a solicitação delimitar janela/região; sem egress, sem retenção e nunca como autorização.
6. Criar testes Windows reais que provem que OBSERVE não injeta input nem altera estado externo. Preservar falhas como unavailable/denied/timed-out/stale/unknown.
7. Só marcar AC PASS com evidência direta, comandos, exit codes e artefatos identificados.
8. Atualizar CURRENT_CONTEXT, PROJECT_STATE, MISSION_BOARD, evidência, handoff e este prompt.

## Governança não negociável

- DEC-022/CR-0001: M0012 DONE apenas para MCP (7/7 PASS); nunca reabrir.
- FR-014-BROWSER segue Must em M0017A e fail-closed até prova própria.
- R5/R2/R8 estão em M0017 sem aceite.
- Não adicionar APIs de clique/tecla/Invoke/Select/SetValue ao modo OBSERVE.
- Não mergear, publicar, liberar, alterar main ou conceder capacidade mutável sem autorização explícita.