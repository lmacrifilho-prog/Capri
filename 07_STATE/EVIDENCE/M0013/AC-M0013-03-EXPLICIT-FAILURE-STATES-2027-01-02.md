# AC-M0013-03 — Falhas de UIA/captura produzem estado explícito

**Estado:** NOT_VERIFIED  
**HEAD funcional inspecionado:** d447cdb3913dedd0d87ebe8a7ccb718f1add24d0

## Evidências

- `DesktopAdapterFailure` expõe estados separados para indisponibilidade, acesso negado, API não suportada, opção obrigatória de captura não suportada, timeout, cancelamento, worker indisponível, sobrecarga, limites, pedido inválido, alvo alterado e falha interna.
- O mapeamento de erros UIA distingue timeout, elemento/alvo indisponível e acesso negado, com fallback explícito para indisponibilidade.
- O mapeamento WGC do commit d447cdb diferencia `Error::Unsupported` (API indisponível) das variantes `CursorConfigUnsupported`, `BorderConfigUnsupported`, `SecondaryWindowsUnsupported`, `MinimumUpdateIntervalUnsupported` e `DirtyRegionUnsupported` (opção requerida não suportada).
- Há testes unitários para mapeamento UIA e para as cinco opções WGC. O teste live de WGC também falha explicitamente quando a captura não pode retornar o frame, exceto pela condição de capability do Server 2022 delimitada pelo harness.
- A callback WGC reporta `TargetChanged` se o provider fecha antes de enviar um frame; falha de buffer é mapeada a `Unavailable`; o contexto diferencia `Cancelled` e `TimedOut`.

## Lacunas conhecidas

- `copy_bgra_frame` ainda retorna `DesktopAdapterFailure::Unsupported` para formato de frame diferente de BGRA8. O gate do Server 2022 também aceita esse mesmo valor; separar o caso em `FrameFormatUnsupported` antes de considerar o gate exato.
- As esperas no worker COM/UIA e no receiver do frame ainda não fazem polling cooperativo do contexto; portanto a resposta de cancelamento não garante interrupção imediata de todo trabalho interno.
- O run #2065, no HEAD d447cdb, ainda estava em execução na última consulta.

**Conclusão:** os estados de falha são em grande parte explícitos, mas a colisão de erro de formato e os gaps de cancelamento impedem PASS; AC-M0013-03 permanece NOT_VERIFIED.
