# Revisão do commit d447cdb — distinção de erros WGC e gate Server 2022

**HEAD funcional:** d447cdb3913dedd0d87ebe8a7ccb718f1add24d0  
**CI:** #2065 / 53305735861, em execução na última observação.  
**PR #42:** aberta/Draft; **main:** 4940282a88f95b113654cf379df26d96cdd484f2, inalterada.

## Melhoria confirmada

O commit introduz `DesktopAdapterFailure::CaptureOptionUnsupported`. `map_wgc_start_error` passa a mapear a variante upstream `Error::Unsupported` para `DesktopAdapterFailure::Unsupported`, e as variantes `CursorConfigUnsupported`, `BorderConfigUnsupported`, `SecondaryWindowsUnsupported`, `MinimumUpdateIntervalUnsupported` e `DirtyRegionUnsupported` para `CaptureOptionUnsupported`.

Um teste novo percorre as cinco variantes de opções obrigatórias e comprova que todas falham fechadas com `CaptureOptionUnsupported`. O Display da camada Application dá mensagens explícitas para API indisponível e opção obrigatória não suportada.

## Lacuna remanescente

Em `copy_bgra_frame`, formato diferente de BGRA8 ainda retorna `DesktopAdapterFailure::Unsupported`. O teste live do Server 2022 aceita `Unsupported` quando `CAPRI_CI_EXPECT_WGC_UNSUPPORTED=1`. Portanto o gate não distingue a indisponibilidade da API no start de um frame entregue em formato inesperado.

**Correção exigida antes de aceitar a política:** criar variante distinta `FrameFormatUnsupported` (ou categoria equivalente), atualizar Display, e extrair um helper puro de política que aceite o bypass somente quando o erro for a indisponibilidade da API no start. Testar que:
- API `Error::Unsupported` no Server 2022 é aceita como capability unavailable;
- cada opção obrigatória não suportada é rejeitada;
- formato de frame não BGRA é rejeitado;
- qualquer outro erro continua falhando.

Não relaxar `UnsupportedOptionPolicy::Error`, nem permitir fallback que habilite cursor ou janelas secundárias.

## Estado de CI

- #2059 e #2060 x64 falharam originalmente com `Unsupported` indiferenciado no smoke WGC; UIA ao vivo passou em ambos.
- #2060 ARM64 passou UIA e frame real BGRA8.
- #2063 foi cancelada após d447cdb entrar na PR; os passos de validação foram cancelados e a falha de upload de screenshot resultou do passo de captura skipado.
- #2065 / 53305735861 estava `in_progress`, sem conclusão ou artifacts na última consulta.

## Outros bloqueios

1. Prevalidar checked `row_pitch * height` contra `depth_pitch` e staging cap antes de `as_raw_buffer()`.
2. Poll de cancelamento no worker COM/UIA, supervisor de captura, receiver de frame, callback e cópia por linha; zeroizar qualquer buffer parcial.
3. Manter `CaptureControl::stop/wait` apenas no supervisor WGC. Essa separação já existe; não mover join para o worker COM/UIA. Em timeout, adapter terminalmente indisponível; não criar substitutos.

**M0013:** IN_PROGRESS; 0/6 AC PASS; 6/6 NOT_VERIFIED.
