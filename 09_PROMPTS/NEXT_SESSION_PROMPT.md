# PROMPT DE CONTINUIDADE — CAPRI / M0010

Este é um chat novo. Não dependa do histórico da conversa anterior; reconcilie o repositório antes de escrever.

## Produto e decisões
- Capri 1.0 desktop em Rust + GPUI; playbook 2.1.0 em Markdown.
- Repositório observado: https://github.com/lmacrifilho-prog/Capri.
- Branches por missão; PR Draft; merge, publicação, grants e alterações de acesso exigem aprovação humana específica.
- DEC-004/playbook registram repositório privado; GitHub API retornou `private=false` e `visibility=public` em 2026-12-23. Não alterar visibilidade sem confirmação do responsável.
- Segurança deny-by-default. Skills são conteúdo declarativo; import/list não executa scripts. B-008 permanece GATED.

## Snapshot da sessão anterior
- Main observada: `4940282a88f95b113654cf379df26d96cdd484f2`.
- Branch M0010: `mission/M0010-skill-system`; HEAD observado antes desta gravação: `47b7d9126b8cc8aba13dece6941f6c8075e50593` (releia ref no início).
- Código integrado de captura/viewport: commit `d35764db7df9d098eccaf7d7222caaf89e03b39f`.
- PR #9 aberta, Draft e não mesclada; PR #10/#12 também abertas Draft, mas suas mudanças foram integradas na branch M0010. Nenhuma PR foi mesclada.
- Estado local/working tree do usuário: NOT_VERIFIED.

## Missão autorizada
Retomar exclusivamente M0010 — Sistema de Skills. Não iniciar M0011.

## Evidências existentes
- AC-M0010-01..07: PASS histórico; verificar novamente no HEAD atual.
- B-009 PASS pela integração diretório real→FileSystem reader→SkillService→SQLite→reopen→ImportedInactive; executor 0; CI PR #713 2/2 no HEAD a5834c3.
- PR #10/CI #716 2/2 validou testes GPUI e guarda geométrica do botão Negar.
- PR #12/CI #730 2/2 validou captura dedicada; artefato #17692207633 inspecionado, PNG 1044×788, painel completo e botões Aprovar/Negar visíveis; fixture manteve ImportedInactive.
- Commit d35764d integrou workflow/fixture/captura/layout e guarda geométrica do botão Negar à branch M0010.
- CI #741 run `51410780750` (pull_request no HEAD `47b7d9126b8cc8aba13dece6941f6c8075e50593`) estava em execução na última observação; Windows x64 + Windows 11 GUI são exigidos. CI #740 push do mesmo HEAD também em andamento. Não assumir sucesso; consultar estado atual.
- Documento final da revisão do DoD: `07_STATE/EVIDENCE/M0010/FINAL-DOD-REVIEW-2026-12-23.md`.
- Handoff: `07_STATE/HANDOFFS/HANDOFF_M0010_DOD_REVIEW_2026-12-23.md`.

## Bloqueio técnico obrigatório — M0010-R7 / B-010
No arquivo `crates/capri-infrastructure/src/skill_package_directory_reader.rs`, o leitor verifica tipo/canonical path/metadata e em seguida abre pelo nome com `File::open(path)`. Sob mutação concorrente hostil, o path pode apontar para outro objeto entre a validação e a abertura. Não houve exploração demonstrada, mas a janela TOCTOU é plausível e não está mitigada; ela bloqueia DONE.

### Primeiro trabalho
1. Ler AGENTS.md, AI_RULES.md, QUICK_REFERENCE.md, CURRENT_CONTEXT.md, PROJECT_STATE.md, MISSION_BOARD.md, RISK_REGISTER.md, BACKLOG.md, DECISION_LOG.md, DEFINITION_OF_DONE.md, SECURITY_RULES.md, HUMAN_APPROVALS.md, CHAT_HANDOFF_PROTOCOL.md e M0010 integralmente.
2. Reconfirmar HEAD, PRs, main, CI #741/#740 e estado local; agentes paralelos podem ter alterado o repo.
3. Implementar abertura por handle sem seguir symlinks/reparse points; validar o tipo, identidade e localização do handle efetivamente aberto; limitar leitura com o mesmo handle.
4. Criar regressões para substituição concorrente de arquivo, symlink/reparse point e escape da raiz nos targets suportados (Windows prioritário).
5. Executar Rust 1.100.1: fmt, Clippy -D warnings, workspace tests, integração B-009 e release build. Obter CI pull_request 2/2 SUCCESS no HEAD final (Windows x64 + Windows 11 GUI).
6. Baixar e inspecionar artefato visual para garantir que painel e ambos os controles permanecem completos.
7. Atualizar ACs, riscos, backlog, missão, board, project state, current context, evidência, descrição da PR #9 e handoff.
8. Manter M0010 IN_REVIEW até R7 ser mitigado ou receber aceitação humana formal. Não aceitar o risco por inferência.

## Outros limites
- B-008 GATED: não criar grants Sensitive/Destructive, nem ativar ferramentas sensíveis.
- Fixture de CI permanece ImportedInactive; não clicar Aprovar/Negar durante captura.
- Não fazer merge, não alterar main, não alterar visibilidade sem aprovação e não iniciar M0011.
- Working tree local do usuário permanece NOT_VERIFIED até inspeção com acesso ao ambiente.
- Ao concluir M0010, gerar handoff e prompt autocontido para o chat seguinte conforme CHAT_HANDOFF_PROTOCOL.md.