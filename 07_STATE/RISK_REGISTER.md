# Registro de riscos vivo — Capri

**Atualizado:** 2026-12-22 (America/Sao_Paulo)  
**Evidência M0008:** CI #50397034238 — 2/2 jobs SUCCESS, commit `7a8ea66f0666d5a64cf4e0cc8857776fd4d146d0`.

| ID | Risco | Prob. | Impacto | Mitigação | Estado |
|---|---|---|---|---|---|
| R-001 | Working tree local do usuário não observável | Alta | Alto | Não afirmar estado local | OPEN |
| R-002 | Compatibilidade Windows 10 22H2 não demonstrada | Alta | Alto | Não declarar suporte Win10 | OPEN |
| R-003 | GPUI pré-1.0 | Média | Alto | Pins exatos, lockfile e CI | MITIGATED |
| R-004 | Prompt injection futura | Alta | Crítico | Separação instrução/dado e policy | OPEN |
| R-005 | Side effect não autorizado | Média | Crítico | Deny-by-default e aprovação backend | OPEN |
| R-006 | Exposição de credenciais/histórico fora do escopo de auditoria | Média | Crítico | Auditoria M0007 no escopo app; dependências/SO/dumps externos ficam fora | OPEN — residual |
| R-007 | Computer Use atua no alvo errado | Média | Crítico | Resolver target, preview, aprovação e pós-condição | OPEN |
| R-008 | Storage/migração perde dados | Média | Alto | Transação e testes; validar backup/restore futuro | OPEN |
| R-009 | Supply chain/licenças | Média | Alto | Review, lockfile, audit e SBOM futuro | OPEN |
| R-010 | Distribuição não confiável | Média | Alto | Provenance, hash/assinatura e rollback | OPEN |
| M0006-R1..R4 | Limites de ambiente/foco/DPI | Média | Alto/Médio | Documentados nas evidências M0006 | OPEN |
| M0007-R5 | Cancelamento connect/write síncronos não é imediato | Média | Alto | Deadline, background executor, OutcomeUnknown | ACCEPTED WITH RESIDUAL RISK — DEC-015 |
| M0008-R1 | Implementação/validação da exclusão local | Média | Alto | DEC-017; cascade, bloqueio Streaming, rollback/reopen e CI Windows 2/2 | MITIGATED — AC-07 PASS |
| M0008-R2 | Ollama real não exercitado com instalação e modelo efetivos | Média | Médio | CI Windows instalou Ollama oficial, baixou qwen2.5:0.5b, verificou digest e concluiu geração real por /api/chat | MITIGATED — USER MACHINE NOT VERIFIED |
| M0008-R3 | Contexto pode exceder janela de tokens | Média | Médio | Orçamento de entrada 3.072, reserva de resposta/template, truncamento do histórico mais antigo e rejeição da mensagem atual se não couber | MITIGATED — TOKENIZER IS CONSERVATIVE UTF-8 UPPER BOUND |
| M0008-R4 | Composer GPUI não exercitado por interação | Média | Médio | Teste GPUI simula digitação e Ctrl+Enter; validado nos dois runners Windows | MITIGATED — MANUAL UAT / SUCCESSFUL SEND WITH USER PROFILE REMAINS |
| M0008-R5 | Falha de armazenamento durante exclusão | Média | Alto | Teste com falha injetada confirma rollback/reopen; disk-full/power-loss e latência quantitativa não simulados | MITIGATED — LIMITATIONS DOCUMENTED |
| M0008-R6 | SQLite sem criptografia adicional própria | Média | Alto | DEC-017 aceita ACL protegida como controle 1.0; BitLocker opcional; cópias externas fora do alcance | ACCEPTED WITH RESIDUAL RISK — DEC-017 |

## M0008 — conclusão de riscos

CI #50397034238 (https://github.com/lmacrifilho-prog/Capri/actions/runs/50397034238) passou nos dois jobs Windows no commit `7a8ea66f0666d5a64cf4e0cc8857776fd4d146d0`. R2 foi exercitado por instalação do Ollama oficial e inferência real com `qwen2.5:0.5b`. R3 tem orçamento/truncamento conservador implementado e testado. R4 tem teste automatizado GPUI de digitação/atalho; validação manual física e envio bem-sucedido em uma instalação pessoal continuam como UAT pré-release.

R1 e R2/R3/R4 não devem ser interpretados como garantias sobre o computador do usuário. Working tree local continua NOT_VERIFIED. M0008 está DONE na branch, 7/7 AC PASS. PR #7 permanece Draft e não mesclada; `main` permanece em `4940282a88f95b113654cf379df26d96cdd484f2`. M0009 não iniciada.


## M0009 — riscos atualizados em 2026-12-22

| ID | Risco | Prob. | Impacto | Mitigação/evidência | Estado |
|---|---|---|---|---|---|
| M0009-R1 | Schema incompleto ou permissivo permite entrada ambígua | Média | Alto | Subset explícito, limites de profundidade/tamanho e rejeição fail-closed; testes negativos em AC-01 | MITIGATED — CI final pendente |
| M0009-R2 | Aprovação reutilizada em outra operação/alvo/parâmetros | Média | Crítico | Igualdade estrutural de tool/version/target/params/principal, expiração, uso único e burn em mismatch; testes em AC-03 | MITIGATED — UI port permanece gate |
| M0009-R3 | UI contornada por chamada direta ao backend | Média | Crítico | Policy Engine no dispatcher, principal fixo Model e revalidação pré-execução; testes de revogação pós-approval em AC-04 | MITIGATED — CI final pendente |
| M0009-R4 | Timeout/cancelamento reportado como parada confirmada apesar de efeito incerto | Média | Alto | Timeout gera TimedOutOutcomeUnknown, propaga cancellation e não faz retry; teste em AC-05 | MITIGATED — CI final pendente |
| M0009-R5 | Audit armazena payload privado ou segredo | Média | Crítico | SQLite guarda apenas metadata; schema sem colunas de input/output/target/content; arquivo real reaberto e colunas permitidas conferidas em AC-07 | MITIGATED — CI final pendente |
| M0009-R6 | Ausência de broker/modal de aprovação humana na interface | Média | Crítico | Sem grants no bootstrap e sem tool sensível ativa; fail-closed sem port. Broker GPUI obrigatório antes de registrar/conceder a primeira tool sensível | MITIGATED WITH ACTIVATION GATE |
| M0009-R7 | Runtime parcial não composto no bootstrap de produção | Média | Alto | Sink SQLite e dispatcher compostos no bootstrap Windows; erro de storage/factory não instala dispatcher; grants permanecem vazios | MITIGATED — CI final pendente |
| M0009-R8 | Validação CI interrompida por commits sucessivos | Alta | Alto | Erros fmt corrigidos até 618f277; CI #564 run 51147020392 executando dois jobs. Nenhum AC promovido antes da conclusão | OPEN |
| M0009-R9 | Limite de quatro workers sem teste de estresse dedicado | Média | Médio | Limite imposto atomicamente; testes de timeout/cancelamento e limites de payload existem. Teste de concorrência sob carga continua recomendado | OPEN — residual |

## Situação de validação

A execução #564 (https://github.com/lmacrifilho-prog/Capri/actions/runs/51147020392) está ligada ao commit de código 618f277dc733672e04b84eea8ec855709c0bc732. Na última consulta, Windows x64 e Windows 11 estavam em andamento; captura GUI e artefato pendentes. Não marcar ACs como PASS antes do resultado 2/2 e inspeção da captura.

Main permanece 4940282a88f95b113654cf379df26d96cdd484f2; PR #7 e PR #8 continuam Draft e sem merge.
