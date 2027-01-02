# Separação do smoke read-only e do lifecycle gráfico do shell

**Data:** 2027-01-02  
**HEAD funcional:** d447cdb3913dedd0d87ebe8a7ccb718f1add24d0

## Fluxo do runner Windows x64

`validate-windows.ps1` invoca `test-window-lifecycle.ps1 -UiaReadOnlySmoke` sem argumento `ScreenshotPath`. O bloco read-only executa:
1. `live_uia_inspection_reads_target_pid_without_side_effects`;
2. `live_window_capture_returns_bounded_bgra_frame_without_input`.

Sem `ScreenshotPath`, o script não entra na captura gráfica posterior nem executa navegação Tab/Enter.

## Fluxo do runner Windows 11 ARM64

O step `Capture the Capri window on the Windows 11 desktop and close it` chama:

`test-window-lifecycle.ps1 -ScreenshotPath <path> -UiaReadOnlySmoke ...`

No script, o bloco `UiaReadOnlySmoke` é executado primeiro (linhas 269–292). Em seguida, o bloco `ScreenshotPath` ativa a janela (linha 296), captura, redimensiona, e faz navegação de shell com Tab/Enter (linhas 415–435). As invocações `-SkillReview` e `-AgentRecovery` também são fases distintas.

## Interpretação correta

- O teste live UIA/WGC avalia o adapter read-only e seu código não envia input.
- O workflow ARM64 inteiro não é uma execução sem input: depois dos testes do adapter, o harness modifica estado de janela e usa Tab/Enter para validar o shell.
- Isso não prova que o adapter read-only faz input, mas exige distinguir fases no log/evidência e, idealmente, mover o smoke read-only para um step independente sem `ScreenshotPath`.
- Não usar evidência do harness de navegação para certificar ausência global de input no processo; a prova do adapter deve vir da trait, do código, das guards de arquitetura e dos testes específicos.

**Estado AC-M0013-01:** NOT_VERIFIED; manter sem PASS até separar o job/step read-only e concluir o CI no HEAD atual.
