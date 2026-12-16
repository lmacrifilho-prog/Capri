# Integração Windows — arquitetura M0003

## Fronteira

GPUI fornece shell e rendering. APIs nativas Windows permanecem em adapters de capri-infrastructure. Domain/Application não dependem de Win32, COM, registry, Credential Manager, UI Automation ou handles nativos.

## APIs e privilégios

- Usar APIs oficiais documentadas e tratar HRESULT/Win32 error sem reduzir falha a sucesso.
- Resolver Known Folders do usuário por API oficial; ACL restrita ao usuário para dados locais.
- Credential Manager para secrets de provider, com referência opaca no app.
- UI Automation via cliente COM em thread worker MTA dedicado, separado da UI GPUI.
- Window enumeration/process metadata por adapter; validar PID, janela, session e alvo no instante da ação.
- Não elevar privilégios por padrão, automatizar UAC, injetar input em secure desktop ou contornar proteção do app alvo.
- Nenhum serviço Windows ou helper elevado na baseline.

## UI Automation threading

Microsoft documenta que chamadas UI Automation feitas no UI thread podem causar lentidão ou travar a aplicação. Para interagir com toda a desktop, incluindo a própria UI, chamadas devem ocorrer em thread separado MTA sem possuir janelas. Event handlers também usam MTA. Objetos COM têm afinidade de apartment e devem permanecer sob owner definido.

Consequência arquitetural:
- um worker UIA supervisionado, com lifetime próprio, CoInitializeEx(COINIT_MULTITHREADED) e shutdown limpo;
- chamadas UIA, Add/Remove event handlers e uso de elementos permanecem nesse worker;
- não passar COM interface pointers crus à GPUI/Application; publicar snapshots serializados e opaque locator IDs;
- revalidar locator/target imediatamente antes de executar;
- falha/stale COM object resulta UNKNOWN/NOT_VERIFIED e interrupção, nunca retry cego.

## Alvos e compatibility probes

Em runtime, capability probe deve expor recurso disponível/indisponível e motivo. Registrar Windows edition/build/architecture, token integrity/session, process bitness e status da API. Não afirmar suporte de UI Automation para um control sem verificar provider patterns do alvo.

## Matriz

- Windows 10 22H2 x64: alvo-base aprovado, mas lifecycle do fornecedor deve ser comunicado.
- Windows 11 x64: alvo secundário.
- ARM64 e LTSC: fora da matriz automática; só entram via CR e testes.
- M0004 fixa Rust MSVC, linker, Visual Studio Build Tools, Windows SDK, GPUI e SQLite.
- M0013/M0014 fazem os testes reais da API e do Computer Use.

## Fontes oficiais

- https://learn.microsoft.com/en-us/windows/win32/winauto/uiauto-uiautomationoverview
- https://learn.microsoft.com/en-us/windows/win32/winauto/uiauto-threading
- https://learn.microsoft.com/en-us/windows/win32/api/wincred/nf-wincred-credwritew
- https://learn.microsoft.com/en-us/windows/win32/api/wincred/ns-wincred-credentialw
