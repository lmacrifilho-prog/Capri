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