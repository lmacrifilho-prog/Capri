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

## Estado atual — reconciliado em 2027-01-02

Trabalhe apenas em `lmacrifilho-prog/Capri`. Main `4940282a88f95b113654cf379df26d96cdd484f2` inalterada. Branch funcional M0013 HEAD `7cd1782e22dd5d16f2b76fd8c8da742aeeed693f`; PR #42 aberta/Draft, não mesclada. M0013 permanece IN_PROGRESS, 0/6 AC PASS, 6/6 NOT_VERIFIED.

- #2033 2/2 SUCCESS somente em `bda2a7f`; #2036 push no SHA `937aa42` pendente, #2037 cancelada, #2038/#2039 canceladas, #2040 cancelada antes do workspace. Não importar resultados entre SHAs.
- `5be095c` recusa snapshots password com AutomationId/Name; `937aa42` prova por teste que getters não são chamados em password. Ainda falta fixture UIA real com controle password.
- Cargo.lock versionado desatualizado; artefato #2036 Cargo.lock 165098 bytes, SHA-256 `1f8c8e44353e06ecd2c41a4c108aa96f520930acd9a82804be7a69e786635b6c`. Não editar manualmente.
- Worker COM MTA e vendor UIA read-only ficam isolados em Infrastructure. First-party `forbid(unsafe_code)`; vendor contém unsafe COM upstream privado. Não acrescentar input, foco, clique, teclado, patterns mutáveis ou execução arbitrária.
- `capture_window` segue Unsupported; OCR/GPUI pendentes. Não promover ACs. M0003/M0004/M0009 DONE; M0012 não é dependência; não iniciar M0014.
- Próximos gates: CI PR 2/2 no HEAD estabilizado; versionar lock autêntico e executar locked; limpar bootstrap/steps registry 0.25.1 depois; implementar captura bounded/cancelável sem bloquear MTA; revisar AC individualmente.

## Atualização adicional — HEAD 353e4023 e CI #2046/#2047 — 2027-01-02

- A branch funcional avançou de `7cd1782e` para `353e4023b90e91f51be19c323484f67b7740d89a`.
- O commit `353e4023` altera somente `.github/workflows/windows-ci.yml`: adiciona exclusões explícitas para arquivos Markdown na raiz e em subdiretórios nos filtros `push` e `pull_request`. Não muda código do runtime, dependências ou segurança.
- O código da observação/password permanece no snapshot `937aa427`: commits `5be095c` e `937aa42` são as alterações funcionais mais recentes verificadas.
- Run #2045 (PR no SHA `a045e1d5`) foi cancelado quando a branch avançou.
- Run #2046 / `53300033045`, push, HEAD `353e4023`: `in_progress` na última consulta, job Windows x64. Push não tem job GUI.
- Run #2047 / `53300039468`, pull_request, mesmo HEAD: `queued` na última consulta; ainda sem conclusão de jobs.
- Portanto, a validação PR 2/2 do HEAD atual continua pendente. Não reutilizar #2033 ou qualquer run cancelado como PASS do HEAD atual.
- `Cargo.lock` no branch funcional permanece no blob `83832c1` e não contém UIA. O artifact #2036 continua sendo a saída autêntica identificada (165098 bytes; SHA-256 `1f8c8e44353e06ecd2c41a4c108aa96f520930acd9a82804be7a69e786635b6c`); não foi incorporado ao branch.
- M0013 continua `IN_PROGRESS`, 0/6 AC PASS e 6/6 NOT_VERIFIED; `capture_window` segue Unsupported. Nenhuma missão concluída foi reaberta.
