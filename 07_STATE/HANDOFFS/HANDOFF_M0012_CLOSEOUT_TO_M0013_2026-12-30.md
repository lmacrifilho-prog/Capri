# Handoff — encerramento M0012 e transição para M0013

- **ID:** HANDOFF_M0012_CLOSEOUT_TO_M0013_2026-12-30
- **Data:** 2026-12-30 (America/Sao_Paulo)
- **Repositório:** `lmacrifilho-prog/Capri`
- **Branch de integração M0012:** `integration/M0012-browser-supply-chain`
- **PR #32:** Draft/open/não mesclada; base `mission/M0012-discovery-integration`.
- **Decisão vinculante:** CR-0001 aprovada por DEC-022.

## Encerramento de M0012

M0012 está **DONE exclusivamente para FR-014-MCP**, com AC-M0012-01..07 = 7/7 PASS. A missão não será reaberta. O trabalho Browser, revisão de licenças e riscos DNS não são critérios MCP e não justificam retorno à M0012.

FR-014 continua Must. FR-014-MCP pertence a M0012; FR-014-BROWSER pertence à missão autônoma M0017A. O requisito agregado permanece pendente até os dois slices estarem PASS.

## Última coleta Dev 161

Workflow [#52879891220](https://github.com/lmacrifilho-prog/Capri/actions/runs/52879891220) terminou SUCCESS em Windows 11 ARM64, com WebView2 Preview 161.0.4465.0 assinado pela Microsoft. Rustfmt, Clippy, testes, build Release, Browser smoke e upload de evidência passaram.

- O HTML input inicial gerou evento browser-process tipado (`type=openFile`, sem `backendNodeId`/ `requestId`).
- Os três FSA pickers rejeitaram com `AbortError`; porém seus eventos observados foram somente o formato renderer-legado (`frameId + mode=selectSingle`), sem `type`.
- O resultado não satisfaz AC-M0017A-03. A missão Browser mantém todos os seis ACs NOT_VERIFIED; navegação/Browser permanece fail-closed.
- Artifact #18295810527; SHA-256 `f9cdc16760f8d27ce1f62aeedac7092059323fc40f1cc118e6fc70fc80604cf2`.
- A coleta encerra a rodada experimental histórica; não abrir novos experimentos dentro de M0012.

## Transferência sem aceite

| Item | Destino | Estado |
|---|---|---|
| Browser / R6 / FR-014-BROWSER | M0017A | OPEN/BLOCKED; seis ACs NOT_VERIFIED |
| Licenças das quatro crates Capri / R5 / NFR-010 | M0017 | OPEN; decisão do titular ainda necessária |
| Resolver DNS não cancelável / R2 | M0017 | MITIGATED WITH RESIDUAL |
| Worker/gate DNS retido / R8 | M0017 | PARTIALLY MITIGATED — RESIDUAL |

Nenhuma transferência aceita risco, concede waiver ou reduz requisito Must. M0017 deve resolver ou obter aceite humano explícito para R2/R5/R8 antes de GO.

## Próxima missão: M0013

M0013 está READY; suas dependências são M0003, M0004 e M0009, todas DONE por evidência. Ela não depende de M0012, M0017A, Browser, licenças ou DNS. Escopo estrito: captura de tela, listagem de janelas e árvore UI Automation somente leitura; nenhuma ação de mouse/teclado, side effect externo ou persistência adicional fora da política.

## Estado de integração

PR #32 permanece Draft/open/não mesclada. `main` permanece inalterada em `4940282a88f95b113654cf379df26d96cdd484f2`. Este handoff não autoriza merge, release ou publicação.
