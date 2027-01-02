# Próxima sessão — Capri M0013 UIA read-only

Repo exclusivo: https://github.com/lmacrifilho-prog/Capri
Branch: mission/M0013-uia-read-only-inspection
PR #42: aberta/Draft, HEAD observado 3f3d6afc08e7f9c319bdf33f757e0942983a2cb3.

## Estado e último resultado

- CI #2023 / run 53224479587 em SHA f389f06: build, fmt, Clippy, guard e 311 testes passaram, mas live UIA smoke falhou nos dois runners. A janela Capri foi localizada pelo PID/HWND, enumerate_windows passou e inspect_window retornou Unavailable.
- Diagnóstico adicionado por a686f1c: map_uia_error_at imprime somente etapa constante e HRESULT numérico, apenas em cfg(test). Não registra provider text, títulos, AutomationId, nomes ou conteúdo.
- CI #2026/#2027 em SHA 11eff47 não alcançou a fixture por falha do rustfmt nos hunks de map_uia_error_at e get_control_view_walker. Corrigido com o commit 3f3d6af.
- CI #2028 (push, 53226306262) e #2029 (pull_request, 53226311785) estão em execução em 3f3d6af. Última fotografia: x64 nos dois eventos em validação integrada; Windows 11 ARM64 em build/test. Sem HRESULT ainda.
- O live test deve emitir: Capri UIA diagnostic: stage=..., code=0x...; usar esse par para corrigir somente a chamada observada.

## Próximos passos

1. Consultar conclusão/logs de #2028/#2029 e extrair o diagnóstico do live smoke; não inferir PASS se a fixture não rodou.
2. Corrigir apenas a fase e o HRESULT identificados, preservando fail-closed, password-first, limites e read-only.
3. Corrigir enumeração que detecta uma janela extra além de max_windows mas retorna os primeiros N sem marcar truncamento; retornar LimitExceeded e adicionar teste.
4. Adicionar fixture password positiva ou manter o critério de redaction NOT_VERIFIED.
5. Depois que CI terminar, versionar Cargo.lock exato do artefato runner e remover bootstrap/artefatos diagnósticos antigos do workflow.
6. Revisar unsafe interno do vendor COM como dependência Apache-2.0 separada; first-party crates permanecem forbid unsafe.
7. Atualizar estado/risco/evidências somente por resultados observados.

## Governança

M0013: IN_PROGRESS, 0/6 AC PASS, 6/6 NOT_VERIFIED. capture_window Unsupported; OCR não iniciado. Cargo local NÃO EXECUTADO. Não alterar main, não mesclar, não mover PR Draft para Ready e não reabrir missões concluídas. M0003/M0004/M0009 DONE; M0012 não é dependência. Sem mouse/teclado/foco/click/Invoke/Select/SetValue/patterns mutáveis no modo OBSERVE.
