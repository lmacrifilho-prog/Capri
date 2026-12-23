# Contexto atual da Capri

Atualizado em 2026-12-23 (America/Sao_Paulo). Repositório: https://github.com/lmacrifilho-prog/Capri

## Snapshot confirmado
- Missão ativa: M0010 — Sistema de Skills, estado IN_REVIEW; não DONE.
- Branch: `mission/M0010-skill-system`; HEAD atual: `47b7d9126b8cc8aba13dece6941f6c8075e50593`.
- Código integrado de captura/viewport: `d35764db7df9d098eccaf7d7222caaf89e03b39f`; commits seguintes sincronizam evidências/estado/PR.
- Main observada: `4940282a88f95b113654cf379df26d96cdd484f2`; não alterada.
- PR #9 aberta, Draft, não mesclada; head 47b7d91, base `mission/M0009-controlled-tool-execution`. PR #10/#12 também Draft/abertas, sem merge; mudanças auxiliares integradas em #9.
- Working tree local do usuário: NOT_VERIFIED.

## Gates e evidências
- AC-M0010-01..07: PASS histórico; revalidar no HEAD integrado.
- B-009 PASS: import diretório real→filesystem reader→Domain/Application→SQLite→reopen→ImportedInactive; executor 0; CI PR #713 2/2 no HEAD a5834c3.
- M0010-R2 visual gate PASS: CI #730 2/2; artefato #17692207633 inspeccionado; PNG 1044×788 mostra painel completo e os botões Aprovar/Negar.
- PR #10/CI #716 2/2: interação GPUI + geometria do botão Negar. A guarda foi integrada em d35764d.
- CI #741, run `51410780750`, evento pull_request no HEAD 47b7d91: em execução; validar Windows x64 e Windows 11 GUI. CI #740 push no mesmo HEAD também foi disparada. Runs #733/#734 e #735–#739 cancelados por commits sucessivos e não são provas de sucesso.

## Bloqueios
- **M0010-R7 / B-010 OPEN — bloqueia DONE:** TOCTOU entre verificação de path/type/metadata e `File::open(path)` em `FileSystemSkillPackageDirectoryReader`. Mitigar por abertura segura/validação do handle sem seguir symlinks/reparse points e criar regressões para substituição concorrente, reparse point e escape da raiz.
- **R-011 / B-011 OPEN:** GitHub API retornou `private=false`, `visibility=public`, apesar de DEC-004/playbook registrarem repositório privado. Não alterar visibilidade sem autorização humana.
- B-008 permanece GATED; nenhum grant Sensitive/Destructive foi criado. Cancelamento do executor é cooperativo.

## Próxima execução autorizada
Retomar M0010. Primeiro mitigar M0010-R7/B-010 e adicionar testes; revalidar CI PR 2/2 no HEAD mais recente e inspecionar a captura. Depois reconciliar ACs/DoD e R-011/B-011. Não fazer merge, não alterar visibilidade e não iniciar M0011.