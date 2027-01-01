# ATUALIZAÇÃO PRIORITÁRIA — UIA UPSTREAM BLOQUEADA (2027-01-01)

Estado mais recente da branch `mission/M0013-computer-use-read-only-independent-base`:
- O incremento de integração `uiautomation 0.26.0` foi retirado após CI #1976 push e #1977 PR falharem no Clippy por E0432 em `uiautomation-0.26.0/src/core.rs:37`: import incondicional `crate::inputs::MouseButton` quando a feature `input` está desligada.
- Não ativar a feature `input` para contornar. Isso ampliaria a superfície para teclado/mouse proibida no modo OBSERVE. `UIElement` também expõe `set_focus()` e `show_context_menu()`, exigindo revisão adicional de qualquer wrapper.
- Cargo.lock foi aceito depois da correção TOML; Cargo dependency tree e checks arquiteturais passaram; Clippy falhou no crate upstream antes dos testes/build do workspace.
- `Cargo.lock`, `crates/capri-infrastructure/Cargo.toml` e `crates/capri-infrastructure/src/windows_computer_use.rs` voltaram ao snapshot funcional de CI #1963 `6475fe5021972446b05c72ed499b34151320e284`.
- Evidência completa: `07_STATE/EVIDENCE/M0013/UIA-UPSTREAM-COMPATIBILITY-BLOCKER-2027-01-01.md`.
- Handoff: `07_STATE/HANDOFFS/HANDOFF_M0013_UIA_BLOCKER_2027-01-01.md`.

Próxima etapa obrigatória: escolher outro wrapper UIA ou projeto local mínimo que compile com API exclusivamente de leitura, sem habilitar recursos input, sem expor foco/context menu/action patterns, com COM confinado ao worker MTA e limites antes da materialização dos elementos. Preservar `#![forbid(unsafe_code)]` nos crates Capri. A captura WGC permanece separada e não deve avançar até a UIA read-only ser compilável.

**Não alterar main; não mesclar nem converter PR #37 para Ready; manter M0013 IN_PROGRESS, 0/6 PASS, 6/6 NOT_VERIFIED.**

---

# PROMPT DE CONTINUIDADE — CAPRI / M0013 COMPUTER USE READ-ONLY

Trabalhe exclusivamente em `https://github.com/lmacrifilho-prog/Capri`. Não use `macrifilho13-netizen/Capri`.

## Snapshot remoto confirmado — 2027-01-01

- Branch de trabalho: `mission/M0013-computer-use-read-only-independent-base`.
- Snapshot de código validado: `7e34af00f2eb1a23b43ac8693b6d7c981d106ae6`.
- CI PR #37 / run `53212173715`: **completed / success**, 2/2 jobs; Windows x64 job `164783399092` SUCCESS e Windows 11 ARM64 GUI job `164783399302` SUCCESS.
- PR #37: aberta, Draft, não mesclada; base `mission/M0009-controlled-tool-execution`.
- `main`: `4940282a88f95b113654cf379df26d96cdd484f2`, inalterada.
- Antes de escrever, consulte HEAD atual da branch, `main`, PR #37, workflow runs, jobs, diff e blobs. A HEAD pode avançar por commits documentais.

## Evidência CI #1963

Leia `07_STATE/EVIDENCE/M0013/CI-RUN-1963-PR37-2027-01-01.md` e `07_STATE/HANDOFFS/HANDOFF_M0013_CI1963_2027-01-01.md`.

- Windows x64: Rustfmt, Clippy `-D warnings`, architecture boundaries, 305 workspace tests / 0 failures, real Ollama test adicional 1 passed / 91 filtered (modelo `qwen2.5:0.5b`), Release build e native window lifecycle com ExitCode 0.
- Windows 11 ARM64: fmt, Clippy, 305 workspace tests / 0 failures, Release build, GUI lifecycle/capture/resizing/DPI e artifact upload passaram.
- Artifact #18430589251 tem 21 arquivos (18 PNG + 3 métricas), SHA-256 `3fefb8825a181ec3dbf75e6cc7caccbd1fd247260bf598e56c7977d3a5ccb1c9`; as imagens principais foram inspecionadas.
- Atenção: `scripts/dev/test-window-lifecycle.ps1` é harness separado de GUI e usa Tab/Enter/foco/resize. Isso não é implementação Computer Use e não prova ausência de input no adapter OBSERVE.

## Estado real de M0013

- Missão permanece `IN_PROGRESS`.
- AC-M0013-01..06: todas `NOT_VERIFIED` (0/6 PASS).
- Domain/Application oferecem contratos bounded read-only e testes fake.
- Infrastructure Windows usa worker COM MTA, fila bounded, HWND privado, enumeração e revalidação HWND/PID/TID/process start.
- `inspect_window` e `capture_window` permanecem `Unsupported`.
- Não há UI Automation real, árvore real, Windows Graphics Capture, OCR, ou integração da observação à composition root GPUI.
- Nenhuma dependência UIA/WGC foi adicionada até o snapshot validado.

## Próxima etapa técnica autorizada

1. Auditar source/feature/API do candidato UIA e compatibilidade com Rust 1.100.1 antes de adicionar a dependência. Tipos UIA e COM devem permanecer privados ao worker MTA.
2. Prototipar enumeração read-only de árvore com walking explícito (primeiro filho/próximo irmão) para diferenciar fim normal, elemento stale, access denied e provider failure. Nunca retornar árvore parcial como sucesso.
3. Provar fronteira de API: somente `enumerate_windows`, `inspect_window`, `capture_window`; nenhum método mutável/foco/input/Invoke/Select/SetValue é exposto ou usado. Não exportar tipos UIA.
4. Implementar captura WGC em incremento separado, depois de provar thread affinity, stop/cancellation e ausência de bloqueio indefinido. Aplicar hard limit de frame/stride/byte-size, zeroização e retenção transitória.
5. Testes reais Windows para tree partial/stale, denial, timeout, cancel, fila cheia, zeroization, ausência de input e ausência de egress.
6. Atualizar evidências AC uma a uma. Não promover nenhum AC até satisfazer seu critério com evidência direta; build/CI geral não basta.
7. Executar CI PR x64 + Windows 11 no HEAD de código exato. Manter PR #37 Draft.

## Governança e segurança

- Preservar Rust + GPUI, camadas Domain/Application/Infrastructure/Desktop, `#![forbid(unsafe_code)]`, deny-by-default, fail-closed, Policy Engine e approvals humanos.
- Não adicionar mouse/teclado, clique, foco, SendInput/PostMessage de ação, Invoke, Select, SetValue ou execução arbitrária de scripts ao produto Computer Use.
- Não alterar `main`, não mesclar, não criar release/publicação, não converter PR #37 para Ready sem autorização expressa.
- Não reabrir M0012: DEC-022 continua aplicada. Browser permanece em M0017A/fail-closed.
- Se um gate falhar, corrigir apenas a causa observada; não relaxar lints, testes, limites ou segurança.

## Saída obrigatória em cada retomada

Registrar repo/branch/HEAD/base, status da CI e PR, arquivos alterados, comandos/logs/exit codes, testes, evidência por AC, riscos/bloqueios e próximo passo exato. Distinguir sempre evidência de Desktop/GUI da funcionalidade read-only do Computer Use.
