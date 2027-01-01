# M0013 — implementação inicial de UI Automation read-only

**Data:** 2027-01-01 (America/Sao_Paulo)  
**Branch:** `feature/M0013-uia-read-only-worker`  
**Commit de código:** `a5fd977d19cd1a329ed1203ee4f6ccfb92a95515`  
**PR:** #41 (Draft), base `mission/M0013-uia-validation-base`.

## Escopo implementado

- O adapter Windows mantém UIAutomation, UIElement e UITreeWalker privados dentro do worker COM MTA existente.
- A instância usa `UIAutomation::new_direct()` para reutilizar o apartment já inicializado.
- O alvo HWND é resolvido para elemento UIA após validação do identificador de janela.
- A Control View é percorrida por chamadas individuais de primeiro filho/próximo irmão; a alocação é bounded durante o percurso por `max_elements` e `max_depth`.
- `IsPassword` é lido antes das demais propriedades; esta primeira fatia não solicita Name, AutomationId nem texto de conteúdo.
- O snapshot limita-se a ID opaco de elemento, pai/profundidade, tipo, bounds, password e offscreen.
- Erros de elemento stale, timeout, unsupported e acesso negado permanecem distintos; excesso de limite descarta o snapshot parcial.
- Revalidação do HWND/PID/TID/tempo de criação ocorre antes e depois da inspeção.

## Dependência e lockfile

- `uiautomation = 0.25.3`, Apache-2.0, `default-features = false`.
- Binding direto `windows = 0.62.2`, restrito às interfaces de HWND e UI Automation usadas pelo wrapper.
- `uiautomation_derive = 0.7.11`, dependência não opcional do wrapper; usa `syn 3.0.10`, já presente no lockfile.
- O lockfile foi atualizado com os registros de checksum publicados para permitir verificação com Cargo no CI. Não foi gerado localmente por Cargo nesta sessão; a validação `--locked` do workflow é gate obrigatório.

## Verificações estáticas adicionadas

- O módulo contém `#![forbid(unsafe_code)]`.
- Teste estático impede invocações de APIs de clique, teclado, foco, Invoke, Select, SetValue e padrões de mutação a partir do adapter privado.
- Testes unitários verificam o mapeamento de HRESULTs e a geração de IDs opacos.

## Não implementado nesta fatia

- Captura de tela real: `capture_window` continua `Unsupported`.
- Nome de janela/controle, AutomationId, OCR, persistência de snapshots e integração GPUI.
- Prova end-to-end em uma janela real de que o modo OBSERVE não produz input/side effects.

## Estado e validação

- Nenhum comando Cargo foi executado localmente nesta sessão; o workspace local permanece `NOT_VERIFIED`.
- CI da PR #41 ainda não foi observada; validar Rustfmt, Clippy, testes workspace, build Release, target x64 em Windows x64 e Windows 11 ARM64, além do screenshot de GUI.
- M0013 permanece `IN_PROGRESS`, 0/6 AC PASS e 6/6 NOT_VERIFIED. O código e estes testes não são prova suficiente para promover qualquer AC.
- Não alterar `main`, não mesclar e manter PR #41 em Draft.
