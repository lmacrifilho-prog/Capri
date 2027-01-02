# AC-M0013-01 — Modo read-only não envia input nem altera estado externo

**Estado:** NOT_VERIFIED  
**HEAD funcional inspecionado:** d447cdb3913dedd0d87ebe8a7ccb718f1add24d0

## Evidências

- A trait `ReadOnlyDesktopPort` fornece somente enumeração, inspeção e captura. Não possui métodos para teclado, mouse, foco, Invoke, Select ou SetValue.
- O adapter Windows usa UI Automation para enumerar e inspecionar, e Windows Graphics Capture para obter pixels; não foram encontradas chamadas a `SendInput`, `mouse_event`, `keybd_event`, `PostMessage`, `SendMessage`, `SetFocus`, `Invoke`, `Select` ou `SetValue` em `windows_computer_use.rs`.
- O subset UIA vendorizado mantém 32 métodos conhecidos de input/foco/eventos/mutação fora da compilação via `#[cfg(any())]`; o validador de arquitetura exige esse bloqueio e ausência de módulos mutáveis reexportados.
- `test-window-lifecycle.ps1 -UiaReadOnlySmoke` chama testes live específicos de UIA e WGC. O teste UIA afirma explicitamente que nenhuma API de input foi invocada; o teste WGC verifica captura sem input/mutação.
- Nos runs #2059 e #2060, ambos os runners x64 registraram sucesso do smoke UIA com 19 elementos antes da falha subsequente de WGC. O runner Windows 11 ARM64 do #2060 passou os testes UIA e WGC ao vivo.

## Delimitação de escopo

O script de lifecycle possui, em outra fase opcional de GUI screenshot, navegação nativa por Tab/Enter. Esse fluxo de smoke gráfico não é chamado por `validate-windows.ps1 -UiaReadOnlySmoke`, que passa somente `-UiaReadOnlySmoke` sem `ScreenshotPath`. Não misturar essa automação de UI com a implementação `ReadOnlyDesktopPort`.

## Pendências

- O run #2065, no HEAD d447cdb, ainda estava em execução na última consulta.
- Os testes live não instrumentam o sistema operacional inteiro; a ausência de input é reforçada por inspeção estática do adapter e pela fronteira UIA, mas ainda não há uma prova negativa abrangente contra qualquer API Win32 de mutação introduzida futuramente.
- Não existe artefato formal de auditoria que acompanhe chamadas Win32/COM por toda a execução do processo.

**Conclusão:** a implementação observacional é restrita e tem smoke live positivo, mas AC-M0013-01 permanece NOT_VERIFIED até CI final no HEAD atual e fortalecimento da prova negativa.
