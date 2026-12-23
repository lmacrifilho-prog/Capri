# Contexto atual da Capri

Atualizado em 2026-12-22 (America/Sao_Paulo). Repo: https://github.com/lmacrifilho-prog/Capri

## Estado observado
- Main: `4940282a88f95b113654cf379df26d96cdd484f2` (inalterada).
- Branch ativa: `mission/M0010-skill-system`.
- Último HEAD da branch observado nesta sessão: `2f88a3052c345c06a616133cbd2d0a4de775d2bd`. CI #693 (push) e #694 (pull_request) estão revalidando esse commit; ainda sem conclusão.
- PR #9: Draft, aberta, não mesclada; base `mission/M0009-controlled-tool-execution`.
- PR #7 e #8: Draft, abertas e não mescladas. Working tree local do usuário: NOT_VERIFIED.

## Missões
- M0008 DONE, 7/7 AC PASS; CI #50397034238.
- M0009 DONE, 7/7 AC PASS; CI #567, 2/2 SUCCESS. B-008 continua gated.
- M0010 IN_REVIEW, 7/7 AC PASS; CI #629 e revalidação CI #639 2/2 SUCCESS. Não iniciar M0011.

## M0010 — implementação validada
- Domain: manifesto v1 estrito, origem local, SHA-256, allowlist Markdown, limites, path traversal/scripts rejeitados.
- Application: importação inativa, catálogo in-memory, review de capability/risk/permissions, SkillApprovalPort fail-closed, aprovação única, ToolDispatcher central, dependências previamente ativas, revogação/cancelamento cooperativo.
- Desktop: rota Skills, catálogo, seletor nativo de pasta, importação pelo leitor limitado de diretório, review de ativação, capability/risco/permissões, ações Aprovar/Negar e Revogar.
- ACs PASS: 01 import/list não executa conteúdo; 02 manifesto inválido/origem/campos/capabilities fail-closed; 03 permissões visíveis na revisão antes de ativar; 04 policy/secrets não podem ser alterados; 05 mudança de capabilities requer nova aprovação; 06 revogação bloqueia novas chamadas e sinaliza cancelamento; 07 injection/traversal/scripts cobertos.
- Testes-chave: `importing_injection_never_executes_content`, `schema_origin_and_unknown_policy_fields_fail_closed`, `unknown_tool_capability_is_rejected`, `preactivation_review_contains_risk_and_exact_permissions`, `ui_skill_approval_is_exact_one_time_and_fails_closed`, `skills_activation_review_and_approval_are_reachable_through_real_ui_clicks`, `skills_activation_review_can_be_denied_through_real_ui_clicks`, `calls_require_activation_exact_capability_and_tool_policy`, `changed_capabilities_in_new_version_need_new_approval`, `revoke_denies_new_calls_and_cancels_active_cooperative_call`, `packages_survive_reopen_as_data_only_records`, `duplicate_skill_version_is_rejected_without_overwrite`.
- [CI #639](https://github.com/lmacrifilho-prog/Capri/actions/runs/51313789402) — HEAD `0fe29228cb22c8afeea56e39edc94126bc5d520c`, Windows x64/Windows 11 GUI 2/2 SUCCESS; [artefato #17655048264](https://github.com/lmacrifilho-prog/Capri/actions/runs/51313789402/artifacts/17655048264), 7 arquivos, SHA-256 `a4d5cd4281aca2aa18708cc392433fa78a8c4dd9b8dc830baf04935ef271b18f`.

## Limitações e decisões
- Artefato GUI #639 (HEAD anterior) não inclui captura da tela de revisão de Skills. Na branch atual foram adicionados testes GPUI com `cx.simulate_click` para Aprovar e Negar; CI #693/#694 ainda precisa confirmar esses testes. Captura dedicada da revisão/ativação continua pendente.
- B-009 implementado na branch: SQLite persiste somente registros de pacote; reabertura restaura todas as Skills como `ImportedInactive`, sem aprovação/grant. O seletor GPUI usa leitor que limita conteúdo a manifesto e Markdown e rejeita entries não permitidas. Revalidação Windows #693/#694 pendente.
- Dependências precisam estar previamente ativas; não há resolução/instalação automática.
- Cancelamento é cooperativo, não kill forçado.
- Scripts permanecem bloqueados. Nenhum segredo/policy é exposto nem grants são concedidos.
- B-008/M0009-R6 continua como gate antes da primeira ferramenta Sensitive/Destructive.
- Nenhuma PR mesclada; não iniciar M0011 até autorização/encerramento formal da M0010.


## Atualização operacional M0010 — 2026-12-23

- Branch ativa `mission/M0010-skill-system`; HEAD `0f7c13755f585d65dd13f91e227ecf9104c88d38`; PR #9 aberta, Draft e não mesclada.
- [CI #706](https://github.com/lmacrifilho-prog/Capri/actions/runs/51326520922) é a validação atual do HEAD: Windows x64 e Windows 11 ARM64 GUI; ambos em execução na última consulta.
- CI #705 (#51326317262) falhou somente em Rustfmt por 3 diferenças no novo teste de integração; commit `0f7c137` aplicou a formatação indicada. Nenhuma falha de compilação/teste funcional foi observada porque o pipeline foi interrompido antes dessas fases.
- Novo teste `selected_directory_import_persists_to_sqlite_and_reopens_inactive` cobre diretório real → filesystem reader → Domain/Application import → SQLite → reopen → status inativo → sem aprovação restaurada e executor zero.
- UI GPUI agora tem testes de clique ponta a ponta nos botões Revisar/Aprovar/Negar, com árvore de acessibilidade e estados de pós-condição.
- B-009 implementado, ainda sem promoção formal a PASS até CI #706 2/2 SUCCESS.
- AC-03 e AC-01 receberam evidências atualizadas; as demais fichas continuam apoiadas pela baseline #629/#639 até revalidação ampliada.
- B-008 segue GATED; PR #9 sem merge; M0011 não iniciada.
