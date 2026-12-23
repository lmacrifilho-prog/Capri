# Contexto atual da Capri

Atualizado em 2026-12-23 (America/Sao_Paulo). Repo: https://github.com/lmacrifilho-prog/Capri

## Snapshot observado
- Missão atual: M0010 — Sistema de Skills, estado IN_REVIEW; NÃO DONE.
- Branch: `mission/M0010-skill-system`.
- HEAD documental: `6ff0b48bfb86db26b8ea20b659375638e2bcea2c`; HEAD de código integrado: `d35764db7df9d098eccaf7d7222caaf89e03b39f`.
- Main observada: `4940282a88f95b113654cf379df26d96cdd484f2`; nenhuma alteração nesta sessão.
- PR #9 aberta/Draft/não mesclada; head é o HEAD de código integrado, base `mission/M0009-controlled-tool-execution`.
- PR #10 e #12 seguem abertas/Draft, sem merge; suas alterações foram copiadas para a branch M0010.
- Working tree local do usuário: NOT_VERIFIED.

## Missões e gates
- M0008 DONE, 7/7 AC PASS.
- M0009 DONE, 7/7 AC PASS; B-008 permanece GATED.
- M0010: AC 01–07 têm PASS histórico; B-009 PASS (teste integrado diretório real→filesystem reader→SQLite→reopen→ImportedInactive, executor 0; CI PR #713 2/2 no HEAD a5834c3).
- M0010-R2 visual gate PASS: CI #730 2/2, artefato #17692207633; PNG 1044×788 inspecionado, painel completo e botões Aprovar/Negar visíveis. Evidência em `07_STATE/EVIDENCE/M0010/CI-RUN-51403566030-2026-12-23.md`.
- PR #10/CI #716 2/2: testes GPUI de interação e guarda geométrica de Negar; essa guarda está integrada na branch M0010.

## CI integrada
- Commit integrado d35764d reúne feature opt-in, fixture inativa, captura dedicada, layout review-first e guarda geométrica do botão Negar.
- Push CI #733, run `51409638483`: execução no evento push; Windows x64 em andamento, job Windows 11 ignorado por evento push.
- É obrigatória CI pull_request 2/2 no HEAD integrado; não tratar #733 push como validação Windows 11.

## Bloqueios e riscos
- **M0010-R7 / B-010 OPEN — bloqueia DONE:** `FileSystemSkillPackageDirectoryReader` valida symlink/type/canonical path/metadata e depois abre por nome. Há janela TOCTOU sob mutação concorrente hostil. Corrigir abertura segura por handle sem seguir reparse points e validar o handle efetivamente aberto; adicionar testes nos targets suportados.
- **R-011 / B-011 OPEN:** API GitHub retornou `private=false`, `visibility=public`, mas DEC-004/playbook registram repositório privado. Não alterar visibilidade sem aprovação humana.
- B-008 permanece GATED; nenhum grant Sensitive/Destructive criado.
- Cancelamento do executor é cooperativo (M0010-R6, risco residual documentado/aceito).

## Próxima execução autorizada
Retomar M0010. Primeiro mitigar M0010-R7/B-010 com abertura e validação por handle, sem seguir reparse points, e testes concorrentes/negativos. Depois atualizar evidência, disparar CI PR 2/2 no HEAD final, inspecionar artefato e reavaliar DoD/R-011. Não fazer merge, não alterar visibilidade e não iniciar M0011.