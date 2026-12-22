# M0009 — Pipeline de aplicação, auditoria e validação

**Data:** 2026-12-22  
**Branch:** mission/M0009-controlled-tool-execution  
**Commit de código:** 618f277dc733672e04b84eea8ec855709c0bc732  
**HEAD documental anterior:** 8c04517d7c7d9daf86cf51183b67515ce453a724  
**PR:** #8 — Draft, empilhada sobre mission/M0008-conversation-context-history; não mesclada.  
**Estado:** IN_PROGRESS; 0/7 AC PASS até CI completa e inspeção da captura Windows 11.

## Implementação verificada no código

- Domain: IDs/versões, risco, permissões, origem, valores, schema recursivo e manifesto com limites explícitos.
- Application: registry determinístico; policy deny-by-default; approval service/ledger com expiração e uso único; dispatcher com schema/byte limits, revalidação backend, timeout/cancelamento e teto de quatro workers.
- Aprovação: vincula principal, tool/version, alvo e parâmetros por igualdade estrutural; mismatch consome o grant. O requester é sempre Model; decisão humana é independente.
- Runtime: ApplicationRuntime::with_tool_dispatcher e dispatch_tool só alcançam backend composto; dispatcher ausente retorna fail-closed.
- Infrastructure: executor read-only text-metrics; audit SQLite versionado e metadata-only; arquivo real criado, escrito, fechado e reaberto no teste.
- Windows bootstrap: open_default_tool_audit_sink e factory dispatcher compostos sob %LOCALAPPDATA%/Capri, com auditoria de ACL. Erros mantêm runtime sem dispatcher. Nenhuma permissão é concedida automaticamente.

## Testes de referência por AC

- AC-01: unknown_or_invalid_input_is_rejected_before_execution; unknown_tool_is_rejected_before_execution.
- AC-02: policy_is_deny_by_default_and_requires_explicit_permissions; bootstrap com ToolPolicyEngine::new().
- AC-03: sensitive_approval_is_bound_to_exact_invocation_and_is_single_use; sensitive_dispatch_requires_and_uses_the_configured_human_approval_port; negação e ausência de port fail-closed.
- AC-04: dispatcher_revalidates_policy_and_audits_without_payloads; backend_policy_revocation_blocks_an_already_approved_operation.
- AC-05: timeout_reports_unknown_outcome_and_signals_cancellation; executor_observes_cooperative_cancellation; limites do manifesto e quatro workers.
- AC-06: excessive_output_is_blocked_and_recorded; invalid_output_schema_is_blocked_and_audited.
- AC-07: audit_sink_persists_metadata_only_and_reopens_schema; safe_builtin_executes_through_policy_dispatcher_and_sqlite_audit.

## CI / Windows 11

- CI #558/#559 falhou em formato; #562 revelou import order não corrigido no bootstrap. Correções finais de código ficaram em 618f277.
- CI #564: https://github.com/lmacrifilho-prog/Capri/actions/runs/51147020392 — última consulta IN_PROGRESS em Windows x64 e Windows 11. Runner x64 já havia passado setup/checkout/toolchain; validação workspace ativa. Runner Windows 11 já havia passado setup/checkout/Rust/MSVC; teste/build ativo.
- Nenhum artefato Windows 11 disponível na última consulta. Captura não inspecionada.
- Sete fichas individuais AC-M0009-01.md a AC-M0009-07.md existem; todas mantidas NOT_VERIFIED.

## Limitações e gates

- Interface visual GPUI para aprovação ainda não conectada. Port e testes backend existem; desktop não concede grants e não registra tools sensíveis. Manter assim até broker/modal apresentar ação, alvo, consequência e escopo e exigir ação humana explícita.
- Teto de quatro workers é aplicado atomicamente; não há teste de estresse concorrente dedicado nesta revisão.
- CI e smoke gráfico Windows 11 ainda precisam concluir; inspecionar captura efetiva, não apenas existência do artefato.
- PR #7 e #8 continuam Draft; main permanece 4940282a88f95b113654cf379df26d96cdd484f2.

## Estado dos ACs

| AC | Estado |
|---|---|
| AC-M0009-01 | NOT_VERIFIED |
| AC-M0009-02 | NOT_VERIFIED |
| AC-M0009-03 | NOT_VERIFIED |
| AC-M0009-04 | NOT_VERIFIED |
| AC-M0009-05 | NOT_VERIFIED |
| AC-M0009-06 | NOT_VERIFIED |
| AC-M0009-07 | NOT_VERIFIED |

PASS: 0/7; FAIL: 0; NOT_VERIFIED: 7. Não declarar M0009 DONE enquanto CI e inspeção gráfica estiverem pendentes e gates críticos não estiverem resolvidos/documentados.
