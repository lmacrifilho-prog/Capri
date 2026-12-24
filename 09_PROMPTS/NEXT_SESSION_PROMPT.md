# PROMPT DE CONTINUIDADE — CAPRI / REVISÃO FINAL M0011

Este é um chat novo. Reconcilie o estado atual do GitHub antes de qualquer escrita; outros agentes podem ter alterado a branch.

## Snapshot validado em 2026-12-24
- Repositório: https://github.com/lmacrifilho-prog/Capri
- Branch: mission/M0011-agent-orchestration.
- Código validado pela CI: d0f22708136a5f56b064daf10dc39b239a065374.
- CI PR #13 / run #1188 51588540255: **2/2 SUCCESS** (Windows x64 e Windows 11 ARM64 host / x64 target).
- Evidência: 07_STATE/EVIDENCE/M0011/CI-RUN-51588540255-2026-12-24.md.
- AC-M0011-01..07: **7/7 PASS**.
- Captura Agents Windows 11: artifact 17768923162; PNG SHA-256 c8272af7858c02881bb38e43e7c672db0cde20179377a7ce2ab6d66b049693e8.
- Main: 4940282a88f95b113654cf379df26d96cdd484f2.
- PR #13: aberta, Draft, base mission/M0009-controlled-tool-execution; não mesclada.
- Estado M0011: **IN_REVIEW**, não DONE.

## Próximo objetivo
Fazer revisão formal e independente do diff/PR #13 e reconciliar comentários/findings. Não reimplementar partes que já passaram sem falha reproduzível ou finding concreto.

Antes de editar:
1. Verificar branch HEAD, PR head/base/state/draft, main e CI mais recente.
2. Se HEAD diferir do código validado em d0f2270, a CI #1188 não valida as novas alterações de código; executar nova CI.
3. Preservar trabalho de agentes concorrentes e usar SHA esperado ao atualizar refs.

## Estado técnico e limitações
- Domain DAG/TaskGraph, budgets e fingerprints; Application scheduler/session/AgentTaskExecutor; gateway delegado exclusivamente pelo ToolDispatcher; Infrastructure SQLite audit/checkpoint/agent-run definition; restore fail-closed; Agents UI com progresso, resultados, decisões de recuperação e confirmação de retry.
- O runner executa tarefas prontas sequencialmente por opção conservadora; não alegar fan-out paralelo. O scheduler aplica os limites configurados.
- Cancelamento continua cooperativo. Journal e checkpoint são stores SQLite separados; replay do audit tail é idempotente e restore falha fechado em caso de inconsistência.
- B-008 permanece GATED; nenhum grant Sensitive/Destructive deve ser criado ou ativado.

## Governança
- Não mudar a PR de Draft para Ready e não fazer merge sem autorização explícita posterior do responsável.
- Não alterar main, base da PR ou visibilidade do repositório.
- Não iniciar M0012 automaticamente. A revisão formal e a decisão humana da PR #13 são o próximo gate.
- Se houver findings, registrar gravidade, arquivo/linha, reprodução e correção mínima; não enfraquecer gates de segurança para obter PASS.
