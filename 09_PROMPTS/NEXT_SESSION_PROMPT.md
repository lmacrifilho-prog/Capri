# PROMPT DE CONTINUIDADE — CAPRI / M0013 COMPUTER USE READ-ONLY

Retome exclusivamente a missão M0013. Reconcilie o estado real do GitHub antes de editar; preserve alterações concorrentes. Não reabra M0012.

## Estado validado em 2026-12-30 (America/Sao_Paulo)

- Repo: https://github.com/lmacrifilho-prog/Capri
- Branch ativa: `mission/M0013-computer-use-read-only-independent-base`.
- Base: `mission/M0009-controlled-tool-execution` em `5284c50a5e525fe2db7d963769384f17390ed964`.
- Último commit de código com formatação ajustada: `b494dfed9728b08386ef7d6dfe098daa7e249239`.
- CI #1804 / run `52887096765` foi disparada nesse commit; consultar estado, jobs e logs antes de continuar. CI anterior #1797 / run `52886522157` falhou somente em `cargo fmt --all -- --check` nos arquivos novos; o smoke crate passou.
- Main: `4940282a88f95b113654cf379df26d96cdd484f2` (inalterada). Não fazer merge ou release.
- M0013: IN_PROGRESS, 0/6 AC PASS, seis NOT_VERIFIED. Dependências M0003/M0004/M0009 estão DONE por evidência; não depende de M0012.

## Implementação já presente

- `crates/capri-domain/src/computer_use.rs`: tipos read-only, ids opacos, snapshots de janela e UIA, validação de árvore, proteção de password, limite de captura BGRA e hard caps; testes unitários.
- `crates/capri-application/src/computer_use.rs`: `ReadOnlyDesktopPort` com apenas enumerar, inspecionar e capturar; serviço que valida identity/limits/tree/frame; testes com fake adapter.
- Ambos os `lib.rs` expõem o módulo.
- Nenhuma dependência nova; `Cargo.lock` não alterado.
- Ainda não existe adapter Windows real, worker COM MTA, implementação UI Automation, Windows Graphics Capture ou integração GPUI. Não alegar funcionalidade nem promover AC.

## Governança obrigatória

- DEC-022 / CR-0001 aprovada: M0012 DONE apenas para MCP (7/7 PASS), jamais reabrir.
- Browser permanece Must em FR-014-BROWSER e pertence à M0017A; manter bloqueado/fail-closed.
- R5/licenças internas e R2/R8/DNS transferidos à M0017, sem aceite.
- PR #32 continua Draft/open/não mesclada; PR #34 é independente.
- Não adicionar APIs de clique/tecla/Invoke/Select/SetValue no modo OBSERVE; não enfraquecer gates.

## Próximos passos

1. Inspecionar CI #1804 / run 52887096765 e corrigir formatação, Clippy, compilação ou testes; atualizar evidência com SHA e logs. Não assumir que a formatação corrigida implica CI verde.
2. Se Windows x64 passar, abrir uma PR Draft para base `mission/M0009-controlled-tool-execution` e branch atual para disparar o job Windows 11 GUI. Não mesclar.
3. Revisar integralmente o diff contra a base; depois implementar o adapter Windows em `capri-infrastructure`. UI Automation deve rodar em thread MTA dedicada, sem objetos COM/handles crus atravessando fronteiras; revalidar HWND/PID/start-time em cada ação de observação.
4. Captura precisa ser transitória, limitada e não persistida por padrão; preservar falhas explícitas e estados UNKNOWN em alvos stale/ambíguos.
5. Completar testes de integração Windows que provem que OBSERVE não injeta input e não altera estado externo.
6. Atualizar cada AC somente quando houver evidência direta; manter todos NOT_VERIFIED enquanto adapter real e testes faltarem.
7. Atualizar `07_STATE/CURRENT_CONTEXT.md`, `MISSION_BOARD.md`, `PROJECT_STATE.md`, evidências e este prompt no final de cada ciclo.

Não faça merge, não publique, não altere main, não conceda capacidade de mutação e não reabra M0012. Pare no limite seguro caso uma implementação exija weakening de segurança ou permissão não aprovada.