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
