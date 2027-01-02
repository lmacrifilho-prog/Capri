# HANDOFF — Capri M0013 — UIA read-only com smoke ao vivo

Data: 2027-01-01 (America/Sao_Paulo)
Repositório único: https://github.com/lmacrifilho-prog/Capri
Branch funcional: mission/M0013-uia-read-only-inspection
PR: #42 — aberta/Draft; base mission/M0013-computer-use-read-only-isolated.
HEAD observado: f389f06245e6e48497d992d102fa7e9d051476d1.

## Estado da integração anterior

- PR #39 / CI #1965 continua validada no SHA anterior; não confundir com UIA.
- CI #2015 x64 SUCCESS e CI #2016 Windows 11 GUI SUCCESS validam snapshot anterior ao fixture UIA ao vivo. O x64 do run #2016 foi cancelado pela atualização da branch.
- main não foi alterada. PRs #38/#39/#40 e #42 permanecem Draft; nenhum merge executado.

## Implementação atual de M0013

- Adapter Windows executa em worker capri-observe-mta, inicializa COM MTA e mantém objetos UIA confinados ao worker.
- Enumeração de janelas valida HWND/PID/TID e process-start time; IDs são opacos/efêmeros; WindowSnapshot evita expor título e nomeia processo por PID.
- inspect_window usa UIAutomation control-view TreeWalker com profundidade/elementos limitados, revalida alvo antes/depois, lê control type, is_password, AutomationId/Name somente para elementos não-password, bounds e offscreen.
- Teste live ignorado por default é chamado pelo script CI com PID da janela Capri. Testa PID, árvore não vazia, raiz única e a invariável para password controls. O caso password positivo ainda pode não estar presente na janela de teste.
- Guard estático verifica 32 métodos de input/foco/patterns/eventos/mutação compilados fora, além de módulo/feature input proibidos.
- capture_window permanece Unsupported; OCR e composição GPUI não iniciados.

## Dependência e limite de unsafe

- vendor/uiautomation deriva de uiautomation-rs v0.25.2, commit 3571405ae996a2bfc3ec1d0b9ca4cb6a9a8c9ffd, Apache-2.0.
- O vendor não declara feature input e não exporta módulos de input/control/patterns/actions/events/clipboard/process/dialog/screenshot.
- O código upstream contém unsafe interno para COM. Os crates Capri first-party continuam com #![forbid(unsafe_code)]. Esta não é uma prova de ausência de unsafe em todo o repositório; manter o vendor isolado e exigir revisão explícita do boundary.

## CI atual — ainda sem conclusão

- #2022 push / run 53224471036, HEAD f389f06: Windows x64 permanece in_progress no validador completo; o job GUI é skipped por evento push.
- #2023 pull_request / run 53224479587, mesmo HEAD: Windows x64 permanece in_progress no validador completo e Windows 11 ARM64 está no build/test. Nenhum dos dois jobs tinha conclusão final na última consulta.
- A fixture live UIA é executada pelo validate-windows.ps1 no x64 e no script de lifecycle da GUI no Windows 11, antes das capturas/navegação de shell.
- O estado in_progress não é PASS. Esperar logs e resultados dos testes live antes de promover qualquer AC.

## Cargo.lock

- Artefato #2023 id 18435104005, Cargo.lock com 165.098 bytes.
- SHA-256 do arquivo extraído: 2b0239f188a874ef5b76ddadf89bb19255db42bc3a2a9e3569ed8089213a8c35.
- Inclui uiautomation 0.25.2 como path dependency local, uiautomation_derive 0.7.10 e windows/windows-core 0.62.2.
- Ainda não foi versionado; o branch usa lock antigo. Após encerrar #2022/#2023, comitar exatamente o arquivo gerado pelo Cargo e remover o bootstrap/upload de lock e coleta diagnóstica do antigo uiautomation 0.25.1 do workflow. Nunca editar Cargo.lock manualmente.

## Revisão estática pendente

1. enumerate_windows detecta uma janela adicional além de max_windows, interrompe, mas devolve os primeiros N sem indicar truncamento. Corrigir para LimitExceeded explícito e adicionar teste.
2. A fixture live não garante que a janela Capri contém password control; criar fixture positiva ou manter o AC de redaction NOT_VERIFIED.
3. Revisar explicitamente a política sobre unsafe interno da dependência vendorizada.

## Governança e estado da missão

- M0013: IN_PROGRESS, 0/6 AC PASS; 6/6 NOT_VERIFIED.
- Cargo local: NÃO EXECUTADO; workspace/toolchain não montado neste ambiente.
- Não alterar main, não mesclar, não promover PR Draft para Ready, não reabrir missões concluídas.
