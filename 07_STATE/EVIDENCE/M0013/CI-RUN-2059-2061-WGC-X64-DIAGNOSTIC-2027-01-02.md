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
