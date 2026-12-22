# Contexto atual da Capri

Atualizado em 2026-12-22 (America/Sao_Paulo). Repo: https://github.com/lmacrifilho-prog/Capri

## Estado observado
- Main: `4940282a88f95b113654cf379df26d96cdd484f2` (inalterada).
- Branch ativa: `mission/M0010-skill-system`.
- HEAD de código: `85f7eb0eb849f5699d51748d3def81e7b59817c3`.
- PR #9: Draft, aberta e não mesclada; base `mission/M0009-controlled-tool-execution`.
- PR #7 e #8: Draft, abertas e não mescladas. Working tree local do usuário: NOT_VERIFIED.

## Missões
- M0008 DONE, 7/7 AC PASS; CI #50397034238.
- M0009 DONE, 7/7 AC PASS; CI #567, run 51148576612, dois jobs SUCCESS. B-008 continua gated.
- M0010 IN_PROGRESS; branch e PR #9 criadas; implementação inicial no HEAD informado; 0/7 AC promovidos a PASS oficialmente.

## M0010 — implementação atual
- Domain: SkillId/SkillVersion, manifesto estrito, origem local, SHA-256, allowlist de Markdown, limites de tamanho/quantidade, path traversal e scripts rejeitados.
- Application: importação inativa, catálogo em memória, review de versão/capabilities/risco/permissões, SkillApprovalPort fail-closed, ativação com dependências ativas, invocação apenas de capabilities exatas via ToolDispatcher, revogação/cancelamento cooperativo.
- Desktop: rota Skills exibe catálogo, metadados, capacidades, risco, permissões e aviso de bloqueio.
- Testes relevantes: `injection_remains_plain_content`, `schema_origin_and_unknown_policy_fields_fail_closed`, `hash_path_scripts_and_missing_document_are_rejected`, `importing_injection_never_executes_content`, `preactivation_review_contains_risk_and_exact_permissions`, `missing_approval_and_denial_leave_skill_inactive`, `calls_require_activation_exact_capability_and_tool_policy`, `changed_capabilities_in_new_version_need_new_approval`, `dependencies_must_be_active_before_skill_activation`, `revoke_denies_new_calls_and_cancels_active_cooperative_call`.
- CI push #51162032475 e PR #51162043108: IN_PROGRESS no último estado observado. O job PR contém Windows x64 + Windows 11 GUI; não há resultado final nem artefato confirmado.
- Tentativa anterior #51160640269 falhou por teste de arquivo vazio sem SKILL.md; corrigido na validação para retornar MissingSkillDocument em vez de TooManyFiles. HEAD atual inclui a correção.
- Resultados parciais em HEAD anterior 39ffdee: Clippy, compilação, 75 testes Application, 25 GPUI e 2 binários passaram; domain teve 29/30, com o caso corrigido.
 
## Limitações e decisões
- Catálogo não persiste; arquivo não é importado via file picker.
- SkillApprovalPort não tem adapter/modal GPUI conectado; runtime padrão não permite ativação, por design.
- AC-03 NOT_VERIFIED até demonstrar review visível e aprovação explícita integrada à UI.
- Dependências devem estar previamente ativas; não há resolução/instalação automática.
- Scripts permanecem bloqueados. Nenhum segredo/policy é exposto no manifesto nem permissões concedidas automaticamente.
- B-008/M0009-R6 continua como trava antes da primeira ferramenta Sensitive/Destructive.
- Nenhuma PR mesclada; não iniciar M0011. Próximo passo é consultar os dois runs atuais, inspecionar logs/artefato se completos, corrigir falhas, então validar ACs e atualizar evidências.