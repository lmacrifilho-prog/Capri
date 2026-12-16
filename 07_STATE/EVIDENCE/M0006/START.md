# M0006 — Registro de início

- Data: 2026-12-15 (America/Sao_Paulo).
- Repositório: https://github.com/macrifilho13-netizen/Capri
- Branch: `mission/M0006-shell-navigation-visual-shell`.
- Base: `8727a235b442af404482c375938dcc27c04ea7e0`, merge commit da PR #9 à `main`.
- Dependência: M0005 DONE, 6/6 PASS, PR #9 MERGED.
- CI da PR #9: https://github.com/macrifilho13-netizen/Capri/actions/runs/49612669197 — SUCCESS; Windows x64/MSVC e Windows 11 Enterprise desktop smoke.
- CI do push do merge à main: https://github.com/macrifilho13-netizen/Capri/actions/runs/49616334250 — SUCCESS no job Windows x64/MSVC; job desktop foi SKIPPED pelo evento push.
- Working tree local original: NOT_VERIFIED.
- Estado M0006: IN_PROGRESS.
- Critérios AC-M0006-01..06: NOT_VERIFIED no início; nenhum PASS atribuído.
- Escopo: shell, rotas de apresentação, estados visuais, navegação e design tokens; sem serviços ou integrações de missões futuras.

## Repositório e referências
- PR #9 integrada: https://github.com/macrifilho13-netizen/Capri/pull/9
- Merge commit: 8727a235b442af404482c375938dcc27c04ea7e0
- Run #58 da PR #9: 49612669197
- Run #59 push da main: 49616334250

## Primeira validação automatizada
- Run #60: https://github.com/macrifilho13-netizen/Capri/actions/runs/49620607100 — FAIL em `cargo fmt --all -- --check`.
- O toolchain smoke test passou; o workflow interrompeu antes de Clippy, testes e build do workspace.
- Diferenças de formatação observadas no runner foram aplicadas em `apps/capri-desktop/src/lib.rs`, commit `30eeae46853c269afb5fa69ca7091e5d2bd6bc65`.
- A próxima execução deve confirmar formatação e então avançar para os testes reais do workspace.


## Estado após implementação inicial

- HEAD atual: 12b1ade728233e3f9e43ad58cf896d47ef6d5f1f.
- Implementação: shell de oito rotas, navegação lateral agrupada, barra contextual, Overview e placeholders sem serviços fictícios.
- Navegação: FocusHandles, ordem de foco, Tab/Shift+Tab, Enter/Espaço, click e teste GPUI de navegação adicionados.
- Design: tokens centralizados; teste automatizado de dez pares WCAG AA >= 4,5:1 adicionado.
- Smoke nativo: DPI, resize 980×680, Tab/Enter no HWND verificado, PrintWindow e WM_CLOSE adicionados ao script; execução pendente.
- PR #10: OPEN/DRAFT, sem merge.

## Histórico adicional de validação

- Run 49622777088: Clippy identificou Loading/Error reservados sem instância; estados permaneceram sem simular serviço e foram documentados com permissão localizada.
- Run 49623778599: rustfmt apontou diferenças após extração de tokens; correção aplicada.
- Runs 49624108554 e 49624126178: Clippy apontou TEXT_SECONDARY sem uso e expectativa de lint inconsistente; corrigido no HEAD atual 12b1ade.
- Push run #74 (49625149127): IN_PROGRESS na última consulta, job Windows x64/MSVC na etapa agregada de validação.
- PR run #75 (49625164492): IN_PROGRESS na última consulta; jobs Windows x64/MSVC e Windows 11 Enterprise ARM64/x64 na etapa de validação.
- No job gráfico #75, checkout, Rust e cross-linker passaram; teste/build ainda ativo; captura e upload ainda pendentes.
- Logs dos jobs em execução não estavam disponíveis (BlobNotFound). Nenhuma screenshot foi capturada/inspecionada.
- AC-M0006-01..06 continuam NOT_VERIFIED.
