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

# PROMPT DE CONTINUIDADE — CAPRI / M0010

Repo: https://github.com/lmacrifilho-prog/Capri
Main: `4940282a88f95b113654cf379df26d96cdd484f2` (inalterada).
Branch ativa: `mission/M0010-skill-system`.
Último HEAD registrado: `85f7eb0eb849f5699d51748d3def81e7b59817c3`.
PR #9: https://github.com/lmacrifilho-prog/Capri/pull/9 — Draft, aberta, base `mission/M0009-controlled-tool-execution`, não mesclada.
PR #7 e #8 continuam Draft e não mescladas.
Working tree local do usuário: NOT_VERIFIED.

## Missões e dependências
- M0009 concluída: 7/7 AC PASS; CI #567 (run 51148576612) 2/2 SUCCESS.
- M0010 é a missão ativa, estado IN_PROGRESS. Não iniciar M0011.
- B-008 continua GATED: não habilitar ferramentas Sensitive/Destructive nem conceder grants sem o broker/modal GPUI de aprovação humana.

## Estado técnico da M0010
- Implementados: manifesto versionado e estrito; origem local; digest SHA-256; limites e allowlist de Markdown; importação em estado inativo; catálogo em memória; review de capability/risk/permissions; aprovação por SkillApprovalPort, fail-closed; ToolDispatcher central com capability exacta; dependências devem estar ativas antes da ativação e são revalidadas após consentimento; revogação bloqueia novas chamadas e solicita cancelamento cooperativo.
- UI Skills exibe metadados, capabilities, risco, permissões, status e bloqueio explícito. Ainda não existe file picker nem adapter/modal GPUI conectado ao SkillApprovalPort. Ativação pela UI permanece indisponível.
- Scripts arbitrários permanecem bloqueados. Nenhuma permissão é concedida pelo manifesto.
- Catálogo não persiste entre reinicializações. Dependências não são instaladas/resolvidas automaticamente.

## CI e correção pendente de confirmação
- CI push run ID `51162032475`; CI PR run ID `51162043108`, ambos para HEAD `85f7eb0eb849f5699d51748d3def81e7b59817c3`, estavam IN_PROGRESS no último registro.
- O job PR tem Windows x64 e Windows 11 Enterprise GUI. O push valida Windows x64.
- Tentativa anterior #51160640269 falhou em um único teste domain: ausência de `SKILL.md` em pacote vazio retornava TooManyFiles. Corrigido em `85f7eb0`; a nova CI precisa confirmar.
- Em HEAD anterior `39ffdee`, Clippy/compilação passaram; 75 testes Application, 25 GPUI, 2 binários passaram; 29/30 domain passaram antes da correção. Não reutilizar esse resultado como CI verde.
- Consultar o status dos runs #51162032475 e #51162043108. Se qualquer job falhar, abrir logs, corrigir e repetir. Se passarem, buscar artefato GUI, baixar, inspecionar visualmente e documentar ressalvas do runner.

## Critérios de aceitação
Todas as fichas em `07_STATE/EVIDENCE/M0010/` começam NOT_VERIFIED até a CI final e revisão:
- AC01 import/list sem executar conteúdo.
- AC02 manifest inválido/schema/origem desconhecida fail-closed.
- AC03 permissões exibidas antes de ativar; falta integrar a revisão/consentimento à UI, portanto manter NOT_VERIFIED até prova end-to-end.
- AC04 manifest não pode alterar policy/secrets; dispatcher central continua autoritativo.
- AC05 nova versão com capabilities alteradas exige nova aprovação.
- AC06 revogação impede novas invocações e cancela cooperação ativa.
- AC07 injection/path traversal/scripts rejeitados.
Não marcar AC03 PASS com base somente no DTO/port. Não declarar missão DONE com AC obrigatório aberto.

## Arquivos principais alterados
- `crates/capri-domain/src/skills.rs`
- `crates/capri-domain/src/lib.rs`
- `crates/capri-domain/Cargo.toml`
- `crates/capri-application/src/skills.rs`
- `crates/capri-application/src/lib.rs`
- `crates/capri-application/src/tools.rs`
- `apps/capri-desktop/src/lib.rs`
- `Cargo.lock`

## Primeiro passo
Conferir branch/HEAD/PR #9 e consultar os dois runs CI atuais. Corrigir falhas, revisar e validar os ACs, baixar/inspecionar artefato GUI se existir, atualizar relatório M0010, fichas, PROJECT_STATE, MISSION_BOARD, RISK_REGISTER, BACKLOG e criar handoff novo. Manter PR Draft; não mesclar nem iniciar a missão seguinte.