# M0013 — primeiro incremento de contratos read-only

- Data: 2026-12-30 (America/Sao_Paulo).
- Repositório: `lmacrifilho-prog/Capri`.
- Branch: `mission/M0013-computer-use-read-only-independent-base`.
- HEAD no registro: `8f5db55c2cf1e84f8f8855e7c6f01d1d70887343`.
- CI vinculada: [run #52886522157](https://github.com/lmacrifilho-prog/Capri/actions/runs/52886522157), Windows toolchain and Capri workspace validation / run number 1797.
- Estado no momento do registro: job Windows x64 `in_progress`; job Windows 11 GUI `skipped` por ser evento push. Não há PASS declarado.

## Implementado

1. `crates/capri-domain/src/computer_use.rs`:
   - IDs opacos de janela/elemento, sem HWND/caminho/título no identificador.
   - Bounds e metadados validados.
   - Snapshots serializáveis de janela e elementos de acessibilidade, com hierarquia/identidade.
   - Rejeição de accessible name em elementos marcados como password.
   - Captura BGRA transitória, com validação de dimensões, stride e tamanho.
   - Limites máximos rígidos para janelas, elementos, profundidade e bytes.
   - Seis testes unitários para IDs, password fields, árvore, frame e limites.

2. `crates/capri-application/src/computer_use.rs`:
   - Trait `ReadOnlyDesktopPort` com apenas `enumerate_windows`, `inspect_window` e `capture_window`.
   - Serviço que valida limites, duplicidade, identidade do alvo, árvore de elementos e tamanho da captura.
   - Falhas preservadas explicitamente (unavailable, access denied, unsupported, timeout, target changed, internal).
   - Seis testes de serviço/adapters fakes para sucesso, target mismatch, duplicidade, limite de árvore, limite de frame e falha de acesso.
   - Nenhuma operação de teclado, mouse, Invoke, Select, SetValue ou mutação foi adicionada a essa interface.

3. `crates/capri-domain/src/lib.rs` e `crates/capri-application/src/lib.rs`: módulos expostos.

## Não implementado / não executado

- Adapter Windows real, worker COM MTA, enumeração Win32/HWND, UI Automation, captura Windows Graphics Capture e integração GPUI ainda não foram implementados.
- Nenhum teste local foi executado neste ambiente.
- Não foi observada compilação, Clippy ou execução de testes no Windows; CI estava em andamento.
- Não houve teste real do desktop demonstrando ausência de input ou side effects.
- Nenhum AC M0013 foi promovido a PASS: **0/6 PASS; 6/6 NOT_VERIFIED**.

## Riscos e limitações

- O contrato reduz a superfície de API, mas não prova que uma implementação futura do adapter seja read-only.
- Os objetos UIA e COM devem permanecer em worker MTA dedicado; o adapter deve revalidar HWND/PID/start time e target antes de cada observação.
- Buffers de captura são efêmeros e limitados no contrato; ciclo de vida e retenção ainda precisam de teste real.
- Nenhuma dependência nova foi adicionada; `Cargo.lock` não foi alterado neste incremento.

## Validação

Aguarda conclusão do run #52886522157. Corrigir qualquer falha antes de abrir PR Draft para acionar o job Windows 11 GUI.