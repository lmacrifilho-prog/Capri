# HANDOFF — M0013 em execução / primeiro incremento — 2026-12-30

**Tipo:** MISSION_INCOMPLETE  
**Repo:** https://github.com/lmacrifilho-prog/Capri  
**Branch:** `mission/M0013-computer-use-read-only-independent-base`  
**Base:** `mission/M0009-controlled-tool-execution`  
**HEAD de código observado:** `8f5db55c2cf1e84f8f8855e7c6f01d1d70887343`  
**Main:** `4940282a88f95b113654cf379df26d96cdd484f2` (inalterada)

## Governança recuperada

- DEC-022/CR-0001 aprovada: M0012 é DONE apenas para MCP (7/7 PASS) e nunca será reaberta.
- FR-014-BROWSER permanece Must e vai para M0017A, mantendo Browser bloqueado/fail-closed até evidência própria.
- R5/licenças internas e R2/R8/DNS pertencem à auditoria M0017; não foram aceitos.
- M0013 depende somente de M0003, M0004 e M0009, concluídas por evidência.
- PR #32 e PR #34 não foram mescladas nem alteradas por este handoff. Main não foi alterada.

## Trabalho realizado

- Criada branch independente para M0013 a partir de M0009 (`5284c50a5e525fe2db7d963769384f17390ed964`), sem herdar a linha de pesquisa M0012.
- Sincronizados documentos de governança e rastreabilidade aprovados por DEC-022.
- Criado o domínio puro `crates/capri-domain/src/computer_use.rs`.
- Criado `crates/capri-application/src/computer_use.rs` com port estritamente observacional e testes com fakes.
- Expostos módulos nos dois `lib.rs`.
- M0013 está IN_PROGRESS. Todos os seis ACs continuam NOT_VERIFIED.

## CI

Run [#52886522157](https://github.com/lmacrifilho-prog/Capri/actions/runs/52886522157), workflow run number 1797. No último estado visto, Windows x64 estava em execução; o job Windows 11 foi ignorado por tratar-se de evento push. Consultar resultado e logs antes de continuar.

## Limite importante

Este incremento são apenas contratos e validações de Application/Domain. Ainda não existe adapter Windows real, UIA worker COM MTA, captura Windows Graphics Capture ou integração GPUI. Não declarar Computer Use funcional e não promover AC.

## Primeiro passo no próximo chat

1. Ler `AGENTS.md`, `AI_RULES.md`, `QUICK_REFERENCE.md`, `07_STATE/CURRENT_CONTEXT.md`, `PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md`, `BACKLOG.md`, `DECISION_REGISTER.md`, `DECISION_LOG.md`, a missão M0013 e a arquitetura Computer Use.
2. Confirmar HEAD, estado da branch, PRs e run #52886522157.
3. Corrigir falhas de CI, se houver; com x64 verde, abrir PR Draft para M0009 e validar Windows 11 GUI.
4. Continuar exclusivamente M0013, implementando adapter de observação Windows em worker COM MTA sem APIs de input; testar e registrar evidência por AC.
5. Não reabrir M0012, não habilitar Browser, não conceder capacidades de mutação e não fazer merge/release.