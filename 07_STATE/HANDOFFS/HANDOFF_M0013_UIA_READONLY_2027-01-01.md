# HANDOFF — Capri M0013 UIA read-only

Data: 2027-01-01 (America/Sao_Paulo)
Repositório oficial: https://github.com/lmacrifilho-prog/Capri
Branch funcional: mission/M0013-uia-read-only-inspection
PR #42: aberta/Draft, HEAD 3f3d6afc08e7f9c319bdf33f757e0942983a2cb3.

## Resultado live UIA

- CI #2023 / run 53224479587 / SHA f389f06: ambos os runners falharam no smoke live UIA. A janela Capri foi localizada pelo PID/HWND; enumerate_windows passou, inspect_window retornou Unavailable.
- Os gates anteriores passaram: rustfmt, Clippy, guard arquitetural, 311 testes workspace, Release build e Ollama real 1/1 no x64.
- Commit a686f1c adicionou diagnóstico de teste: etapa estática e HRESULT numérico; sem texto de provider, títulos, AutomationId/name ou conteúdo da janela.
- CI #2026/#2027 no SHA 11eff47 parou antes da fixture porque rustfmt rejeitou dois hunks no helper e no TreeWalker.
- Commit 3f3d6af aplicou o formato exato indicado pelo rustfmt. CI #2028 push (53226306262) e #2029 pull_request (53226311785) estão ativos nesse HEAD. Última consulta: x64 em validação integrada nos dois eventos e Windows 11 em build/test; diagnóstico ainda não observado.

## Implementação atual

- COM MTA worker capri-observe-mta mantém objetos UIA no worker.
- Enumeração usa IDs opacos, snapshots limitados, revalidação de HWND/PID/TID/process start.
- Inspeção usa control-view TreeWalker com limites de profundidade/elementos, is_password antes de AutomationId/Name, supressão de ambos em password, sanitização e bounds.
- Guard verifica 32 métodos de input/foco/pattern/event/mutação compilados fora e ausência de módulos/feature input.
- Vendor é cópia Apache-2.0 de uiautomation-rs v0.25.2, upstream commit 3571405ae996a2bfc3ec1d0b9ca4cb6a9a8c9ffd. Contém unsafe COM interno; os crates first-party permanecem forbid unsafe. Revisar esse boundary explicitamente.
- capture_window segue Unsupported; OCR não iniciado.

## Próximas tarefas

1. Obter logs da fixture de #2028/#2029. Procurar a linha Capri UIA diagnostic: stage=..., code=0x... e corrigir somente a chamada observada.
2. Corrigir max_windows: se existir uma janela adicional depois do limite, retornar LimitExceeded em vez de lista parcial sem indicação.
3. Criar fixture password positiva ou manter redaction NOT_VERIFIED.
4. Depois que CI terminar, versionar o Cargo.lock exato do runner e remover bootstrap e coleta diagnóstica antiga do workflow.
5. Manter PR Draft; nenhuma alteração em main ou merge.

M0013: IN_PROGRESS, 0/6 AC PASS, 6/6 NOT_VERIFIED. Cargo local tests NÃO EXECUTADOS. M0003/M0004/M0009 DONE; M0012 não é dependência.
