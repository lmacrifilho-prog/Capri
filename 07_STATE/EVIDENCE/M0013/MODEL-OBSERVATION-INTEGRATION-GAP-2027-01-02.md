# M0013 — lacuna de integração do serviço de observação ao aplicativo/modelo

**Data:** 2027-01-02  
**Branch de código inspecionada:** mission/M0013-uia-read-only-inspection  
**HEAD de código:** d447cdb3913dedd0d87ebe8a7ccb718f1add24d0  
**Estado:** OPEN — bloqueio de completude da missão; sem integração end-to-end demonstrada.

## Requisito documental

A tarefa 5 de M0013 exige “expor observações ao modelo como dados não confiáveis”. O resultado esperado também prevê adapters de captura/inspeção com relatório sanitizado.

## Evidência remota inspecionada

- `crates/capri-domain/src/computer_use.rs` define modelos de domínio para janelas, inspeção, elementos de automação e frames.
- `crates/capri-application/src/computer_use.rs` declara e implementa `ReadOnlyDesktopService`, com a porta `ReadOnlyDesktopPort` limitada a `enumerate_windows`, `inspect_window` e `capture_window`.
- `crates/capri-infrastructure/src/windows_computer_use.rs` implementa o adapter Windows para UIA e Windows Graphics Capture.
- `crates/capri-application/src/lib.rs` exporta `pub mod computer_use`; `crates/capri-infrastructure/src/lib.rs` exporta `pub mod windows_computer_use`.
- Inspecionados `apps/capri-desktop/src/lib.rs` e `apps/capri-desktop/src/main.rs` no mesmo HEAD; nenhuma referência a `computer_use`, `ReadOnlyDesktopService` ou `WindowsReadOnlyDesktopAdapter` foi encontrada. Não há composição do adapter com a aplicação desktop identificável nesses pontos de entrada.
- O smoke `-UiaReadOnlySmoke` instancia o adapter diretamente no teste de integração e comprova UIA/WGC, mas não comprova consumo por agente/modelo, passagem de contexto explicitamente não confiável, política de redaction na entrada do modelo ou qualquer fluxo GPUI utilizável pelo usuário.

## Conclusão e critérios para encerrar o risco

A capacidade técnica está em crates e tem testes live, mas a observação não está demonstrada como funcionalidade integrada do produto. Não afirmar que o modelo já recebe snapshots read-only.

Para fechar:
1. Adicionar composição explícita do adapter/service no ponto de entrada correto do desktop, sem bloquear thread GPUI.
2. Publicar observações por contrato de ferramenta/capability marcado como dado não confiável (sem instruções executáveis, sem elevar conteúdo do provider a instrução).
3. Aplicar minimização/redaction na fronteira de serialização; não transmitir conteúdo de password, segredos ou texto excessivo.
4. Provar que o fluxo de dados não grava snapshots/frames por padrão nem produz conteúdo em logs/telemetria.
5. Adicionar teste de integração que percorra adapter → service → envelope de observação não confiável destinado ao consumidor real, mantendo todas as APIs read-only.

**Impacto:** M0013 não deve ser considerada completa quando os ACs isolados da interface e do adapter passarem, se a tarefa 5 continuar sem implementação. M0014 não deve ser iniciada como substituto para esta integração read-only.
