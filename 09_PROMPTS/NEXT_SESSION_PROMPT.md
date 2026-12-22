# PROMPT DE CONTINUIDADE — CAPRI

Repo: https://github.com/lmacrifilho-prog/Capri  
PR #7 (M0008): Draft, aberta e não mesclada.  
PR #8 (M0009): Draft, aberta, base mission/M0008-conversation-context-history, não mesclada.  
Main: 4940282a88f95b113654cf379df26d96cdd484f2, inalterada.  
M0009: **DONE — 7/7 AC PASS**. Commit de código validado: 3fb53d902140a59190c96f5c94623e25872fff2a.  
CI #567: https://github.com/lmacrifilho-prog/Capri/actions/runs/51148576612 — 2/2 SUCCESS.  
Artefato GUI #17586491309 inspecionado: https://github.com/lmacrifilho-prog/Capri/actions/runs/51148576612/artifacts/17586491309.

## Resultado M0009
- Domain contracts/schemas, registry e policy deny-by-default.
- Approval backend vinculado estruturalmente, expiração e uso único; revalidação no dispatcher.
- Timeout, cancelamento, byte limits e teto de quatro workers com teste concorrente determinístico.
- Executor read-only text-metrics.
- Audit SQLite metadata-only, teste de persistência/reopen e composição no bootstrap Windows.
- CI Windows x64 + Windows 11 2/2, 180 testes workspace/job, Rustfmt, Clippy, build release, integração real Ollama e GUI smoke.
- AC-M0009-01..07: PASS; fichas em 07_STATE/EVIDENCE/M0009/.

## Limitação controlada — B-008 / M0009-R6
O broker/modal visual GPUI de aprovação humana não está conectado. O bootstrap concede zero grants e não habilita tools Sensitive/Destructive. Não conceder grants nem expor ferramentas sensíveis até implementar a UI que mostre ação, alvo, consequência e escopo e receba decisão humana explícita. O contrato backend não é autorização para ativar tool sensível.

## Próximo trabalho
M0009 encerrada na branch. A próxima missão planejada é M0010; não iniciar nem mesclar PRs sem instrução/autorização específica do usuário. Ao iniciar M0010, ler os documentos obrigatórios da missão e conferir o HEAD atual. Resolver B-008 antes de ativar a primeira ferramenta sensível.
