# AC-M0013-05 — Superfície read-only sem APIs de mutação

**Estado:** NOT_VERIFIED  
**Repositório:** lmacrifilho-prog/Capri  
**Branch funcional inspecionada:** mission/M0013-uia-read-only-inspection  
**HEAD inspecionado:** ddb662536b3545d95dd822c38e2e81f503481b24

## Critério

A capability Computer Use em modo read-only não contém APIs de mutação.

## Evidências estáticas

1. Em `crates/capri-application/src/computer_use.rs`, a trait `ReadOnlyDesktopPort` expõe somente três operações:
   - `enumerate_windows`
   - `inspect_window`
   - `capture_window`

   Não existem métodos de click, type, keypress, focus, invoke, select, drag, set-value ou outras mutações nessa porta.

2. `crates/capri-infrastructure/Cargo.toml` declara `unsafe_code = "forbid"`; as raízes dos crates também são verificadas pelo script de arquitetura.

3. `scripts/dev/test-architecture-boundaries.ps1` verifica que o vendor UIA:
   - não reexporta módulos mutáveis/externos como inputs, patterns, events, clipboards, screenshots, controls, actions, processes ou dialogs;
   - não habilita a feature `input`;
   - mantém a lista explícita de 32 métodos de foco, teclado, mouse, eventos e alteração de árvore sob `#[cfg(any())]`.

4. O adapter Windows implementa a porta estritamente observacional. Uma busca estática no arquivo `crates/capri-infrastructure/src/windows_computer_use.rs` não encontrou chamadas aos nomes conhecidos de input/mutação de Win32/UIA, como `SendInput`, `mouse_event`, `keybd_event`, `PostMessage`, `SendMessage`, `SetFocus`, `Invoke`, `Select` ou `SetValue`.

## Execução

`scripts/dev/validate-windows.ps1` invoca `test-architecture-boundaries.ps1` antes de Clippy e dos testes do workspace. Os runs #2059 e #2060 chegaram ao step de lifecycle depois das verificações anteriores, indicando que as fronteiras passaram nesses SHAs. O run #2063, sobre o HEAD atual, ainda estava IN_PROGRESS na última consulta.

## Limitações / pendências

- Esta revisão cobre a porta Application, o adapter Windows e o subset UIA vendorizado; não é uma prova formal de que nenhum módulo futuro possa adicionar input fora desses pontos.
- O run #2063 precisa concluir com sucesso no HEAD exato.
- Recomenda-se adicionar teste negativo dedicado que falhe quando a lista de métodos proibidos ou módulos reexportados for ampliada/alterada sem revisão.

**Conclusão:** há evidência estática forte de uma superfície read-only, mas o critério permanece **NOT_VERIFIED** até o CI do HEAD atual e a revisão negativa dedicada serem concluídos.
