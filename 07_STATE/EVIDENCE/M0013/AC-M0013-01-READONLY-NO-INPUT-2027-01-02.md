# AC-M0013-01 — Modo read-only não envia input nem altera estado externo

**Estado:** NOT_VERIFIED  
**HEAD funcional inspecionado:** d447cdb3913dedd0d87ebe8a7ccb718f1add24d0

## Evidências da capability read-only

- A trait `ReadOnlyDesktopPort` fornece somente enumeração, inspeção e captura. Não possui métodos para teclado, mouse, foco, Invoke, Select ou SetValue.
- O adapter Windows usa UI Automation para enumerar/inspecionar e Windows Graphics Capture para obter pixels. A revisão estática de `windows_computer_use.rs` não encontrou chamadas a `SendInput`, `mouse_event`, `keybd_event`, `PostMessage`, `SendMessage`, `SetFocus`, `Invoke`, `Select` ou `SetValue`.
- O subset UIA vendorizado mantém 32 métodos conhecidos de input/foco/eventos/mutação fora da compilação via `#[cfg(any())]`; o validador de arquitetura exige esse bloqueio e ausência de módulos mutáveis reexportados.
- O trecho `-UiaReadOnlySmoke` executa primeiro os dois testes live: `live_uia_inspection_reads_target_pid_without_side_effects` e `live_window_capture_returns_bounded_bgra_frame_without_input`. Os testes afirmam ausência de chamadas de input/mutação pelo adapter.
- Nos runs #2059 e #2060, o smoke UIA passou com 19 elementos nos dois runners x64 antes da falha WGC. O runner Windows 11 ARM64 do #2060 passou os testes live UIA e WGC, retornando frame BGRA8 de 1026×752.

## Delimitação indispensável do harness CI

- O job Windows x64 chama `validate-windows.ps1`, que invoca `test-window-lifecycle.ps1 -UiaReadOnlySmoke` **sem** `-ScreenshotPath`. Nesse caminho, o script executa os dois testes live read-only e não entra na fase posterior de automação gráfica.
- O job Windows 11 ARM64, em contraste, invoca o mesmo script com `-ScreenshotPath` **e** `-UiaReadOnlySmoke`. O bloco UIA/WGC roda primeiro (linhas 269–292), mas depois a fase `ScreenshotPath` ativa a janela, redimensiona-a e executa navegação Tab/Enter (linhas 294 em diante, incluindo linhas 415–435). Isso é smoke de lifecycle/navegação do shell, não parte do adapter read-only. Logo, **não** é correto afirmar que o job Windows 11 inteiro não envia input.
- As invocações seguintes `-SkillReview` e `-AgentRecovery` são outras fases do harness e não devem ser atribuídas ao serviço Computer Use.

## Pendências para fechar

- Separar a execução read-only em um job/etapa que não combine `-ScreenshotPath` com UIA/WGC smoke, para que a evidência end-to-end não dependa de uma execução posterior com input no mesmo processo.
- Manter o teste de lifecycle do shell identificado como fase independente, com suas próprias permissões e finalidade.
- O run #2065, no HEAD d447cdb, continua em execução na última consulta; falta conclusão do CI no HEAD atual.
- Os testes live e revisão estática não são uma prova formal universal contra qualquer nova API Win32 de mutação adicionada no futuro.

**Conclusão:** a implementação do adapter tem superfície estritamente observacional e teste live específico sem input. Porém a execução Windows 11 combina esses testes com uma fase posterior de lifecycle que envia Tab/Enter; a evidência precisa manter as duas fases separadas. AC-M0013-01 permanece **NOT_VERIFIED**.
