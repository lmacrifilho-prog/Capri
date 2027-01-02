# Revisão do gate Server 2022 — WGC diagnostic policy e CI #2063

**Data:** 2027-01-02, aproximadamente 10:37 BRT  
**Repositório:** lmacrifilho-prog/Capri  
**HEAD funcional:** ddb662536b3545d95dd822c38e2e81f503481b24  
**PR #42:** aberta/Draft, sem merge.  
**Main:** 4940282a88f95b113654cf379df26d96cdd484f2, inalterada.

## Ambiente confirmado

O log Windows x64 do run #2059 expôs:
- OS: Windows Server 2022 Datacenter
- DisplayVersion: 21H2
- Build: 20348
- Edition: ServerDatacenter
- Process architecture: AMD64
- ImageOS: win22
- ImageVersion: 20261213.394.1

O job x64 de #2060 usa o label windows-2022. A nova detecção em validate-windows.ps1 verifica produto, build e ImageOS em conjunto.

## Revisão do commit ddb662

O commit altera somente:
1. Teste live WGC em windows_computer_use.rs: se CAPRI_CI_EXPECT_WGC_UNSUPPORTED=1 e capture_window retorna DesktopAdapterFailure::Unsupported, o smoke é encerrado como PASS condicionado.
2. validate-windows.ps1: define a variável somente no runner Server 2022 Datacenter build 20348 / ImageOS win22 e restaura o estado anterior em finally.

Não há mudança no caminho de captura em runtime. No job Windows 11 ARM64, a variável não é definida e um frame BGRA válido continua obrigatório.

## Limite da exceção

O adapter mapeia em um único DesktopAdapterFailure::Unsupported três erros upstream:
- Error::Unsupported — API WGC não disponível no OS/dispositivo;
- Error::CursorConfigUnsupported — propriedade de controle do cursor não disponível;
- Error::SecondaryWindowsUnsupported — propriedade de janelas secundárias não disponível.

Logo, a exceção no smoke é restrita ao host, mas não distingue qual condição tornou a captura indisponível. O teste unitário novo cobre apenas Error::Unsupported, não testa a separação das outras variantes.

Microsoft Learn descreve IsSupported() como retorno true quando a captura é suportada no dispositivo e lista o build 20348 entre os builds aplicáveis. Isso não garante que a VM/sessão gráfica hospedada forneça a capacidade, mas também não sustenta uma afirmação geral de que Server 2022 não oferece WGC:
- https://learn.microsoft.com/en-us/uwp/api/windows.graphics.capture.graphicscapturesession.issupported
- https://learn.microsoft.com/en-us/uwp/api/windows.graphics.capture.graphicscapturesession

A crate windows-capture 2.1.0 documenta as variantes e a resolução de propriedades WinRT separadamente:
- https://docs.rs/crate/windows-capture/2.1.0/source/src/graphics_capture_api.rs
- https://docs.rs/crate/windows-capture/2.1.0/source/src/settings.rs

## Parecer técnico

A condição de ambiente no harness é delimitada e não enfraquece o caminho runtime: a operação real continua falhando de modo explícito se o host não suporta a capacidade, e o Windows 11 continua exercitando o caminho completo. Portanto, a exceção pode ser mantida como política de CI do runner windows-2022.

A lacuna a resolver é a classificação do erro. Recomenda-se preservar categorias de erro distintas e aceitar como skip/pass condicionado apenas a indisponibilidade geral da API no host, não uma falha da configuração de privacidade. Não relaxar UnsupportedOptionPolicy::Error para Skip e não recorrer a defaults para cursor/janelas secundárias.

## CI

- #2059 push: FAILURE no WGC ao vivo no Windows Server 2022; UIA passou com 19 elementos.
- #2060 PR: FAILURE no WGC ao vivo no Windows Server 2022; UIA passou com 19 elementos.
- #2060 Windows 11 ARM64: SUCCESS; UIA + WGC ao vivo passaram, frame 1026 × 752 BGRA8 / 3.086.208 bytes.
- #2061 (run 53304520910), disparado por ddb662 subsequente: CANCELLED antes do passo integrado; nenhum resultado funcional.
- #2063 (run 53304799721), HEAD ddb662: IN_PROGRESS na última consulta; x64 no bootstrap temporário de lock, ARM64 na validação/build.

## Estado

M0013 IN_PROGRESS; 0/6 AC PASS; 6/6 NOT_VERIFIED. WGC no Windows 11 tem evidência positiva; no runner Windows Server 2022 a falha foi categorizada como Unsupported e agora é tratada como capacidade ausente apenas no smoke condicionado. Ainda são pendentes a classificação precisa, teste Windows 10 22H2 e os bloqueios de depth_pitch, cancelamento e teardown.


## Follow-up do commit d447cdb e CI #2065 — 2027-01-02

- A cabeça da PR #42 avançou para `d447cdb3913dedd0d87ebe8a7ccb718f1add24d0` (`fix(M0013): distinguish WGC option failures from API availability`). O diff é estrito a `crates/capri-application/src/computer_use.rs` e `crates/capri-infrastructure/src/windows_computer_use.rs`.
- O novo `DesktopAdapterFailure::CaptureOptionUnsupported` diferencia as cinco opções rejeitadas: cursor, borda, janelas secundárias, intervalo mínimo de atualização e regiões sujas. `map_wgc_start_error` agora deixa `DesktopAdapterFailure::Unsupported` reservado à variante upstream `Error::Unsupported` da inicialização WGC; teste unitário cobre as cinco variantes de opções. Isso mantém as opções obrigatórias fail-closed e evita que a exceção do Server 2022 aceite aquelas falhas.
- **Ainda existe uma colisão no gate:** `copy_bgra_frame` também retorna `DesktopAdapterFailure::Unsupported` quando `frame.color_format() != Bgra8`. Como o teste live aceita o mesmo `Unsupported` quando `CAPRI_CI_EXPECT_WGC_UNSUPPORTED=1`, um frame real em formato inesperado poderia ser confundido com indisponibilidade da API. Próxima correção recomendada: introduzir categoria própria `FrameFormatUnsupported` (ou equivalente) e teste puro para a política; somente `Error::Unsupported` de `map_wgc_start_error` poderá satisfazer o gate do host Server 2022.
- A tentativa #2063 / run `53304799721` foi cancelada devido ao commit d447cdb; os testes de validação foram cancelados antes de um resultado. A falha de upload de screenshot nesse run é secundária ao passo de captura ter sido skipped após cancelamento; não é evidência de falha de captura em execução normal.
- A nova CI #2065 / run `53305735861` começou em HEAD d447cdb. Na última consulta (2027-01-02, aproximadamente 10:49 BRT), x64 estava em Bootstrap generated Cargo.lock (temporary), e Windows 11 ARM64 em Install Rust 1.100.1 and x64 target. Não havia conclusão ou artifacts ainda.
- Cargo.lock do artifact #2063 (ID 18468970496) foi extraído e comparado byte a byte com #2059/#2060: idênticos, 169.346 bytes, SHA-256 `0a877e3117fa0c1281067745d756dd0fc3057b64feeb80ae45a033417829e267`. A versão continua ainda não commitada na branch funcional.
- `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`. PR #42 continua Draft; PR #40 continua Draft.
- Três correções funcionais ainda aguardam implementação após a CI ativa: (1) validar checked `row_pitch * height` contra `depth_pitch` e o limite de staging antes de `as_raw_buffer()`; (2) propagar cancelamento/polling no receiver do worker, receiver do frame, callback e cópia linha a linha; (3) classificar o formato de frame separadamente do erro de API para gate Server 2022. O join WGC já ocorre no supervisor separado do worker COM/UIA; manter assim, com adapter terminalmente indisponível se o supervisor não terminar.
- M0013 permanece `IN_PROGRESS`, 0/6 AC `PASS`, 6/6 `NOT_VERIFIED`.
