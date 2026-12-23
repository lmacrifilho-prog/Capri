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

## Estado técnico vigente — B-012 concluído

A CI PR #51429298118 terminou 2/2 SUCCESS no HEAD `8ff51caf297c1dd12580e220d85225abfbebd47d`; push #51429280224 também SUCCESS. Gates técnicos M0010 concluídos: AC-M0010-01..07, B-009, B-010, B-012 e M0010-R2 PASS. Migrações SQLite V1/V2 preservadas e V3 implementa `files_json` até 1 MiB; checksums runtime e regressões V1→V3, V2→V3 e round-trip JSON aprovadas.

Evidência: `07_STATE/EVIDENCE/M0010/CI-RUN-51429298118-2026-12-23.md`; screenshot de revisão no artifact #17704905129 inspecionado.

### Próximo objetivo
1. Revalidar HEAD, main e PR #9 antes de qualquer escrita; agentes paralelos podem ter alterado o repositório.
2. Fazer revisão final independente do diff e dos comentários da PR #9; documentar findings sem aprovar em nome do responsável.
3. PR #9 permanece Draft e não mesclada. A decisão de marcar Ready for Review pertence ao responsável; não merge sem autorização expressa.
4. B-008 segue GATED; não criar grants Sensitive/Destructive nem ativar tools sensíveis.
5. DEC-019 encerra B-011/R-011; a visibilidade pública está aceita. Não alterar configuração.
6. Main permanece inalterada; não iniciar M0011 sem decisão formal após a revisão da PR.

## Outros limites
- B-008 GATED: não criar grants Sensitive/Destructive, nem ativar ferramentas sensíveis.
- Fixture de CI permanece ImportedInactive; não clicar Aprovar/Negar durante captura.
- Não fazer merge, não alterar main, não alterar visibilidade sem aprovação e não iniciar M0011.
- Working tree local do usuário permanece NOT_VERIFIED até inspeção com acesso ao ambiente.
- Ao concluir M0010, gerar handoff e prompt autocontido para o chat seguinte conforme CHAT_HANDOFF_PROTOCOL.md.

## Snapshot mais recente — 2026-12-23

- CI PR #51429298118 e push #51429280224 SUCCESS; PR CI 2/2.
- HEAD de código validado: `8ff51caf297c1dd12580e220d85225abfbebd47d`; main `4940282a88f95b113654cf379df26d96cdd484f2`.
- Suítes por target: Application 78, Desktop/GPUI 28, Startup 2, Domain 30, Infrastructure 71, skill_catalog_import 1.
- B-012 RESOLVED/PASS; ACs 01–07, B-009, B-010 e R2 PASS.
- PR #9 Draft/aberta/sem merge; revisão formal independente não registrada. M0010 IN_REVIEW somente até decisão formal da PR.
