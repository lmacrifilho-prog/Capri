# PROMPT DE CONTINUIDADE — CAPRI / REVISÃO FORMAL M0011

Reconcilie o estado real no GitHub antes de qualquer edição; outros agentes podem atuar simultaneamente. Preserve toda alteração concorrente e use SHA esperado ao atualizar refs.

## Snapshot validado em 2026-12-24

- Repositório: https://github.com/lmacrifilho-prog/Capri
- Branch: `mission/M0011-agent-orchestration`.
- Commit de código validado: `5638c50e8d18983f0640762a092e268dd3ec243b`.
- CI PR #13 / run #1220 / ID `51604853499`: **2/2 SUCCESS** (Windows x64 e Windows 11 Enterprise ARM64 host / x64 target), Rust/Cargo 1.100.1.
- Application 123, Desktop/GPUI 29, Startup 2, Domain 41, Infrastructure 90, skill_catalog_import 1 — **286/286 testes por target**.
- Rustfmt, Clippy `-D warnings`, workspace tests e Release build passaram nos dois ambientes.
- Quatro testes novos passaram: três de hierarquia pai-filho e um de watchdog/deadline real do runner.
- Ollama Windows oficial + `qwen2.5:0.5b`, identidade e streaming `/api/chat`: 1/1 PASS no x64.
- Artifact Windows 11 [17776398316](https://github.com/lmacrifilho-prog/Capri/actions/runs/51604853499/artifacts/17776398316); ZIP SHA-256 `89da7157ff9531f63eb11464eee442a68beb5d21139604772fa8106632950dac`.
- Captura Agents Recovery 1044×788, SHA-256 `c8272af7858c02881bb38e43e7c672db0cde20179377a7ce2ab6d66b049693e8`; Aprovar/Negar individuais e Retomar separados, nenhum acionado.
- Evidência: `07_STATE/EVIDENCE/M0011/CI-RUN-51604853499-2026-12-24.md`; AC-M0011-01..07 **7/7 PASS**, com AC-02 reancorado no CI #1220.
- Main: `4940282a88f95b113654cf379df26d96cdd484f2`, inalterada.
- PR #13: aberta, Draft, não mesclada, base `mission/M0009-controlled-tool-execution`.
- M0011: **IN_REVIEW**, não DONE. B-008 continua GATED. M0012 não iniciada.

## Próximo gate obrigatório

Fazer revisão formal independente do diff/PR #13 e reconciliar comentários/findings. A CI #1220 valida o código até `5638c50`; se houver qualquer commit de código posterior, executar nova CI 2/2 antes de preservar os PASS afetados. Documentação Markdown posterior não invalida a CI de código.

Antes de editar:
1. Consultar PR #13, HEAD da branch, base, main, reviews, comentários e CI atual.
2. Conferir se todos os commits posteriores ao código validado são exclusivamente Markdown.
3. Se outro agente moveu a branch, reconciliar o diff antes de qualquer escrita.

## Limites técnicos e riscos residuais

- O runner usa paralelismo limitado para tarefas independentes de leitura; capacidades mutáveis/rede/desktop são exclusivas.
- Scheduler mantém tarefas-filhas elegíveis após o sucesso do pai e bloqueia após falha; deadline é aplicado por watchdog durante execução.
- Cancelamento é cooperativo. Worker ativo só é terminalizado quando o executor confirma encerramento; sem kill forçado.
- Journal e checkpoint são stores SQLite separados; audit-before-checkpoint, replay idempotente e restore fail-closed mitigam, mas não removem completamente o risco de atomicidade entre arquivos.
- B-008 permanece GATED; não criar grants Sensitive/Destructive nem ativar capacidades sensíveis.

## Governança

- Não converter a PR #13 de Draft para Ready.
- Não fazer merge, não alterar main, base da PR ou visibilidade do repositório sem autorização humana explícita.
- Não iniciar M0012 automaticamente. O próximo gate é revisão independente formal e decisão humana da PR #13.
- Findings devem registrar gravidade, arquivo/linha, reprodução, impacto e correção mínima. Não enfraquecer controles para obter PASS.
