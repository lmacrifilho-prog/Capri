# M0013 — WGC live smoke diverge por ambiente — CI #2059/#2060

**Data:** 2027-01-02, aproximadamente 10:35 BRT  
**Repositório:** lmacrifilho-prog/Capri  
**Código Rust validado:** 74ff48830147f95ae035d8797f809e66c23f5b4a  
**PR head posterior (docs-only):** 9099b4010da6ccf51f92c0ca118a8240fde9f389  
**Main:** 4940282a88f95b113654cf379df26d96cdd484f2, inalterada.

## Resultados finais relevantes

| Run | Evento | Ambiente | Resultado |
|---|---|---|---|
| #2059 / 53302893166 | push | Windows x64 | FAILURE |
| #2059 | push | Windows 11 GUI | SKIPPED (push) |
| #2060 / 53302899102 | pull_request | Windows x64 | FAILURE |
| #2060 | pull_request | Windows 11 ARM64, target x64 | SUCCESS |
| #2061 / 53304520910 | pull_request | Windows x64 + Windows 11 ARM64 | IN_PROGRESS na última consulta |

## Windows x64 — causa imediata comprovada

Os dois runners x64 terminaram no step 8 “Validate toolchain, smoke crate, workspace, and native window lifecycle”.

Em ambos:
- Live UIA passou e inspecionou 19 elementos limitados na janela Capri, sem input APIs.
- Live WGC foi chamado pelo script -UiaReadOnlySmoke e falhou ao chamar capture_window, com mensagem “Windows Graphics Capture must return one bounded frame: Unsupported”.
- O teste WGC é a causa imediata do exit code 1 nos dois jobs x64.

Não é uma falha de compilação, Clippy ou suite unitária geral; esses gates passaram antes do lifecycle. Não confundir com o resultado do runner ARM64.

## Windows 11 ARM64 — resultado positivo limitado ao ambiente

O job Windows 11 ARM64 do run #2060 passou check, fmt, Clippy, workspace tests, build Release, live UIA e live WGC. O WGC retornou um frame BGRA8 de 1026 × 752 (3.086.208 bytes). O artifact do desktop é ID 18468416908. Esse resultado não invalida as duas falhas independentes x64.

## Por que ainda não há causa raiz exata

O helper Capri map_wgc_start_error agrupa três variantes upstream no mesmo erro Domain/adapter Unsupported:
- GraphicsCaptureApiError::Unsupported;
- GraphicsCaptureApiError::CursorConfigUnsupported;
- GraphicsCaptureApiError::SecondaryWindowsUnsupported.

O log atual não preserva a variante original. A referência upstream de windows-capture 2.1.0 declara que Unsupported significa API WGC não disponível no OS; as variantes de cursor e janelas secundárias significam que a propriedade de configuração não está disponível naquele build/plataforma. A resolução de opções verifica propriedades WinRT e retorna variantes específicas com UnsupportedOptionPolicy::Error.

Fontes:
- https://docs.rs/crate/windows-capture/2.1.0/source/src/graphics_capture_api.rs
- https://docs.rs/crate/windows-capture/2.1.0/source/src/settings.rs

A configuração Capri solicita WithoutCursor e SecondaryWindowSettings::Exclude, usando UnsupportedOptionPolicy::Error. Não relaxar para Skip: defaults podem alterar captura de cursor e janelas secundárias e quebrar o contrato de privacidade. Antes de mudar comportamento, instrumentar categoria estática do erro, confirmar o OS/build dos runners e validar o alvo Windows 10 22H2.

## Próximas ações — após CI #2061

1. Registrar a categoria exata da falha WGC sem logar conteúdo da janela, títulos ou mensagens do provider.
2. Distinguir ambiente hospedado sem suporte de incompatibilidade do código em Windows x64 suportado.
3. Validar propriedades de cursor/secondary windows no Windows 10 22H2 e Windows 11; manter fail-closed se qualquer requisito de privacidade não puder ser garantido.
4. Resolver os bloqueios independentes: checar row_pitch × height versus depth_pitch antes de as_raw_buffer(); propagar cancelamento ao worker, receiver, callback e cópia por linha; manter stop/join no supervisor de captura.
5. Aguardar #2061, depois versionar o Cargo.lock autêntico e validar --locked.

**Estado:** M0013 IN_PROGRESS, 0/6 AC PASS, 6/6 NOT_VERIFIED. A cópia de linhas sem padding continua corrigida, mas a funcionalidade de captura não pode ser aceita enquanto o smoke x64 estiver falhando.


## Revisão do gate Windows Server 2022 e execução #2063 — 2027-01-02

- O environment log do run #2059 confirma: Windows Server 2022 Datacenter, DisplayVersion 21H2, build 20348, Edition ServerDatacenter, arquitetura AMD64, ImageOS win22, ImageVersion 20261213.394.1. O job x64 de #2060 também usou o label windows-2022. Portanto a detecção introduzida em ddb662 corresponde ao runner observado, não a uma inferência genérica de sistema.
- Commit funcional ddb662536b3545d95dd822c38e2e81f503481b24 altera somente windows_computer_use.rs (teste) e scripts/dev/validate-windows.ps1 (harness): define CAPRI_CI_EXPECT_WGC_UNSUPPORTED=1 somente no Windows Server 2022 Datacenter / build 20348 / ImageOS win22; a variável é restaurada em finally. O comportamento/runtime de captura não mudou.
- O teste passa a aceitar DesktopAdapterFailure::Unsupported nesse ambiente específico. O job Windows 11 ARM64 não define a variável; lá a captura de um frame BGRA real continua obrigatória.
- Revisão crítica: a exceção é limitada ao runner correto e mantém o adapter fail-closed, mas o mapeamento Capri ainda reúne Error::Unsupported, CursorConfigUnsupported e SecondaryWindowsUnsupported em DesktopAdapterFailure::Unsupported. Logo, o gate ainda aceita qualquer uma das três condições e não prova que GraphicsCaptureSession.IsSupported() retornou false especificamente.
- Microsoft Learn lista GraphicsCaptureSession.IsSupported como o método que retorna true quando captura está disponível no dispositivo; build 20348 está na tabela de builds aplicáveis. Isso não prova que o dispositivo virtual/sessão do runner oferece captura, mas impede afirmar que “Windows Server 2022 não suporta WGC” como regra geral. Fontes: https://learn.microsoft.com/en-us/uwp/api/windows.graphics.capture.graphicscapturesession.issupported e https://learn.microsoft.com/en-us/uwp/api/windows.graphics.capture.graphicscapturesession.
- A referência windows-capture 2.1.0 separa API Unsupported de configurações cursor/secondary windows não suportadas; SessionOptions verifica as propriedades WinRT e UnsupportedOptionPolicy::Error propaga a variante específica. Sources: https://docs.rs/crate/windows-capture/2.1.0/source/src/graphics_capture_api.rs e https://docs.rs/crate/windows-capture/2.1.0/source/src/settings.rs.
- Parecer: manter a exceção apenas para o runner Server 2022 enquanto o job Windows 11 exige frame real é aceitável como política de CI específica de ambiente, sem alterar runtime. Para fechar a lacuna de evidência, adicionar classificação de erro sem dados sensíveis (ApiUnavailable, CursorConfigUnsupported, SecondaryWindowsUnsupported, etc.) e teste que prove que somente API-level Unsupported pode satisfazer essa condição de CI. Não usar UnsupportedOptionPolicy::Skip: isso pode desativar a garantia de cursor oculto e exclusão de janelas secundárias.
- CI #2061 / run 53304520910 foi cancelado antes da etapa de validação: os dois jobs começaram setup, mas o bootstrap foi cancelado no x64 e a validação/teste foi cancelada no ARM64; captura e upload ficaram skipped/failed secundariamente. O cancelamento ocorreu depois da chegada do commit ddb662.
- CI #2063 / run 53304799721 foi iniciada em HEAD ddb662536b3545d95dd822c38e2e81f503481b24. Na última consulta, os dois jobs estavam in_progress: x64 em Bootstrap generated Cargo.lock (temporary), ARM64 em Test and build Capri x64 on Windows 11 ARM64. Nenhum resultado do novo gate deve ser antecipado.
- M0013 continua IN_PROGRESS, 0/6 AC PASS e 6/6 NOT_VERIFIED. Não fechar WGC com base só no pass condicionado do Server 2022; o frame real do Windows 11 deve continuar obrigatório e os critérios devem ser avaliados individualmente.


## Reconsulta CI #2063, lockfile e refinamento da revisão técnica — 2027-01-02

- CI #2063 / run 53304799721, HEAD ddb662536b3545d95dd822c38e2e81f503481b24, continuava IN_PROGRESS na última consulta: Windows Server 2022 x64 no step integrado de validação; Windows 11 ARM64 no build/teste x64. APIs de logs retornavam BlobNotFound enquanto os jobs estavam ativos. Sem resultado final para declarar.
- Artifact de Cargo.lock #2063: ID 18468970496. Extraído para inspeção. SHA-256 `0a877e3117fa0c1281067745d756dd0fc3057b64feeb80ae45a033417829e267`, 169.346 bytes. Comparado byte a byte, idêntico aos arquivos #2059 e #2060 (e à série #2051/#2053). Cinco execuções independentes agora confirmam o mesmo conteúdo de lock gerado. Ainda não está versionado no branch funcional; isso não substitui `cargo --locked` contra o arquivo do repositório.
- Código de captura — `copy_bgra_frame` valida formato, dimensões e `row_pitch >= stride`, mas chama `buffer.as_raw_buffer()` antes de comparar o tamanho calculado com `depth_pitch`. `pack_bgra_rows` só verifica o comprimento depois de receber a slice; isso é tarde demais para proteger a construção da slice upstream. Correção: helper puro com checked_mul de `row_pitch * height`, comparação com `depth_pitch` e limite máximo de staging antes da chamada a `as_raw_buffer()`; testes para overflow, pitch insuficiente, depth insuficiente e staging acima do limite.
- Cancelamento — `submit()` já polla a resposta pública a cada 50 ms e cancela o contexto/fecha o adapter no timeout. Entretanto, o ramo `WorkerCommand::Capture` espera no `capture_result.recv_timeout(remaining)` uma vez, e `capture_one_frame` espera no `frame_receiver.recv_timeout(remaining)` uma vez. `CaptureFlags` não contém contexto cancelável e a cópia por linha não checa cancelamento. Propagar clone de `ObservationContext` para callback e cópia; pollar os dois receivers em intervalos limitados; checar contexto antes/depois de readback e em cada row; zeroizar saída parcial ao abortar.
- Shutdown — a implementação atual já coloca `CaptureControl::stop()`/`wait()` no thread supervisor `capri-window-capture-supervisor`, fora do worker COM/UIA. Corrigir a descrição anterior: não existe join WGC no worker COM; o risco remanescente é a chamada síncrona de join poder bloquear o supervisor. O caller e worker COM devem observar timeout/cancelamento, marcar adapter terminalmente indisponível e não iniciar novos supervisors. Um supervisor bloqueado pode sobreviver ao prazo; não há join cancelável seguro exposto pelo wrapper.
- WGC capability gate — o commit ddb662 limita o tratamento de `Unsupported` ao Windows Server 2022 build 20348/ImageOS win22. Porém o enum público do adapter ainda agrupa API Unsupported, CursorConfigUnsupported e SecondaryWindowsUnsupported. Melhor refinamento: manter categorias separadas no `DesktopAdapterFailure` (p.ex. API indisponível vs requisito de cursor/janelas secundárias não suportado); o sinal de CI para a API ausente deve aceitar exclusivamente a variante API-level. Configuração de cursor/janelas secundárias deve continuar fail-closed.
- Estado: #2059/#2060 x64 falharam em WGC live após UIA live passar; #2060 ARM64 passou UIA e frame real WGC; #2061 cancelado; #2063 em andamento. M0013 permanece IN_PROGRESS, 0/6 AC PASS, 6/6 NOT_VERIFIED.
