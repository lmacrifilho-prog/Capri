# PROMPT DE CONTINUIDADE — CAPRI / REVISÃO FORMAL M0011

Este é um chat novo. Reconcilie o estado atual do GitHub antes de qualquer escrita; outros agentes podem ter alterado a branch.

## Snapshot validado em 2026-12-24
- Repositório: https://github.com/lmacrifilho-prog/Capri
- Branch: `mission/M0011-agent-orchestration`.
- HEAD remoto documental atual: `f9dddc19911b4174b320af9994c823f72429b45b`.
- Código validado pela CI: `a50d44d01bf554cf2af881ad9f3beb3847e155c8`.
- CI PR #13 / run #1203 / ID `51597484907`: **2/2 SUCCESS** (Windows x64 e Windows 11 ARM64 host / x64 target), Rust/Cargo 1.100.1.
- Após o commit de código validado, compare confirmou 13 commits somente Markdown, sem arquivos de código alterados.
- Evidência: `07_STATE/EVIDENCE/M0011/CI-RUN-51597484907-2026-12-24.md`.
- AC-M0011-01..07: **7/7 PASS**, revalidados.
- Testes por target: Application 119, Desktop/GPUI 29, Startup 2, Domain 41, Infrastructure 90 e skill_catalog_import 1 — **282/282**.
- Executor: paralelismo limitado a escopos somente de leitura; tarefas com capacidades mutáveis, rede, clipboard write ou desktop interaction são exclusivas. Transições, tokens, audit e checkpoints permanecem serializados.
- Smoke Ollama real no x64: distribuição Windows oficial, `qwen2.5:0.5b`, identidade e streaming `/api/chat` — 1/1 PASS.
- Captura Agents Windows 11: artifact 17771744892, PNG SHA-256 `c8272af7858c02881bb38e43e7c672db0cde20179377a7ce2ab6d66b049693e8`.
- Main: `4940282a88f95b113654cf379df26d96cdd484f2`.
- PR #13: aberta, Draft, base `mission/M0009-controlled-tool-execution`; não mesclada.
- Estado M0011: **IN_REVIEW**, não DONE.

## Próximo objetivo
Fazer revisão formal e independente do diff/PR #13 e reconciliar comentários/findings. Não reimplementar partes que já passaram sem finding concreto.

Antes de editar:
1. Verificar branch HEAD, PR head/base/state/draft, main e CI mais recente.
2. Se houver qualquer commit de código posterior a `a50d44d`, a CI #1203 não valida esse novo código; executar nova CI.
3. Preservar trabalho de agentes concorrentes e usar SHA esperado ao atualizar refs.

## Estado técnico e limitações
- Domain DAG/TaskGraph, budgets e fingerprints; Application scheduler/session/AgentTaskExecutor; gateway delegado exclusivamente pelo ToolDispatcher; Infrastructure SQLite audit/checkpoint/agent-run definition; restore fail-closed; Agents UI com progresso, resultados, decisões de recuperação e confirmação de retry.
- O runner executa em paralelo apenas tarefas prontas com escopos somente de leitura e respeita `max_concurrency`. Capacidades mutáveis/rede/desktop tornam a tarefa exclusiva. Os testes de concorrência e isolamento passaram nos dois targets.
- Cancelamento continua cooperativo. Journal e checkpoint são stores SQLite separados; audit é gravado antes do checkpoint, replay do audit tail é idempotente e restore falha fechado em caso de inconsistência.
- B-008 permanece GATED; nenhum grant Sensitive/Destructive deve ser criado ou ativado.

## Governança
- Não mudar a PR de Draft para Ready e não fazer merge sem autorização explícita posterior do responsável.
- Não alterar main, base da PR ou visibilidade do repositório.
- Não iniciar M0012 automaticamente. A revisão formal independente e a decisão humana da PR #13 são o próximo gate.
- Se houver findings, registrar gravidade, arquivo/linha, reprodução e correção mínima; não enfraquecer gates de segurança para obter PASS.
