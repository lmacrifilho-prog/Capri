# Contexto atual da Capri

Atualizado em 2026-12-22 (America/Sao_Paulo). Repo: https://github.com/lmacrifilho-prog/Capri

## Estado observado
- Main: `4940282a88f95b113654cf379df26d96cdd484f2` (inalterada).
- Branch ativa: `mission/M0010-skill-system`.
- HEAD de código validado: `9a3ed2e887d7736fc2c02f2b6a84f04a54db1fd7`.
- PR #9: Draft, aberta, não mesclada; base `mission/M0009-controlled-tool-execution`.
- PR #7 e #8: Draft, abertas e não mescladas. Working tree local do usuário: NOT_VERIFIED.

## Missões
- M0008 DONE, 7/7 AC PASS; CI #50397034238.
- M0009 DONE, 7/7 AC PASS; CI #567, 2/2 SUCCESS. B-008 continua gated.
- M0010 IN_REVIEW, 7/7 AC PASS; CI #629 2/2 SUCCESS no HEAD acima. Não iniciar M0011.

## M0010 — implementação validada
- Domain: manifesto v1 estrito, origem local, SHA-256, allowlist Markdown, limites, path traversal/scripts rejeitados.
- Application: importação inativa, catálogo in-memory, review de capability/risk/permissions, SkillApprovalPort fail-closed, aprovação única, ToolDispatcher central, dependências previamente ativas, revogação/cancelamento cooperativo.
- Desktop: rota Skills, catálogo, review de ativação, capability/risco/permissões, ações Aprovar/Negar e Revogar.
- ACs PASS: 01 import/list não executa conteúdo; 02 manifesto inválido/origem/campos/capabilities fail-closed; 03 permissões visíveis na revisão antes de ativar; 04 policy/secrets não podem ser alterados; 05 mudança de capabilities requer nova aprovação; 06 revogação bloqueia novas chamadas e sinaliza cancelamento; 07 injection/traversal/scripts cobertos.
- Testes-chave: `importing_injection_never_executes_content`, `schema_origin_and_unknown_policy_fields_fail_closed`, `unknown_tool_capability_is_rejected`, `preactivation_review_contains_risk_and_exact_permissions`, `ui_skill_approval_is_exact_one_time_and_fails_closed`, `skills_activation_review_exposes_capabilities_before_confirmation`, `calls_require_activation_exact_capability_and_tool_policy`, `changed_capabilities_in_new_version_need_new_approval`, `revoke_denies_new_calls_and_cancels_active_cooperative_call`, `hash_path_scripts_and_missing_document_are_rejected`.
- [CI #629](https://github.com/lmacrifilho-prog/Capri/actions/runs/51219487550) — Windows x64/Windows 11 GUI 2/2 SUCCESS; [artefato #17616425367](https://github.com/lmacrifilho-prog/Capri/actions/runs/51219487550/artifacts/17616425367).

## Limitações e decisões
- Artifact GUI tem capturas do shell, navegação, foco/seleção e resize, mas não uma captura da tela de revisão de Skills; o estado de review é testado pela árvore de acessibilidade GPUI. Captura do runner usa PrintWindow porque foreground activation não foi concedida.
- Catálogo não persiste; file picker não conectado (B-009).
- Dependências precisam estar previamente ativas; não há resolução/instalação automática.
- Cancelamento é cooperativo, não kill forçado.
- Scripts permanecem bloqueados. Nenhum segredo/policy é exposto nem grants são concedidos.
- B-008/M0009-R6 continua como gate antes da primeira ferramenta Sensitive/Destructive.
- Nenhuma PR mesclada; não iniciar M0011 até autorização/encerramento formal da M0010.
