# Contexto atual da Capri

Atualizado em 2026-12-19 (America/Sao_Paulo). Repositório: https://github.com/lmacrifilho-prog/Capri  
Main/base: `4940282a88f95b113654cf379df26d96cdd484f2` (inalterada). Branch: `mission/M0008-conversation-context-history`. Commit funcional validado: `7a8ea66f0666d5a64cf4e0cc8857776fd4d146d0`.  
PR #7: Draft, aberta, não mesclada. Working tree local: `NOT_VERIFIED`.

## Missões

- M0006 DONE, 6/6 PASS, PR #1 integrada.
- M0007 DONE, 6/6 PASS, PR #6 integrada.
- M0008 DONE na branch, **7/7 AC PASS**; CI #50397034238 2/2 SUCCESS.
- **M0009 IN_PROGRESS** — branch `mission/M0009-controlled-tool-execution`, base `33010bb3da264a47e8fe7f4fe561cd3f95c86992`.

## M0008: resultado

Conversation/Message Domain, ConversationService, ContextSnapshot com orçamento conservador, cancelamento, SQLite, adapter Ollama NDJSON e UI GPUI implementados. A UI inclui histórico, seleção explícita de perfil Ready, composer, resposta progressiva, status, painel acessível de contexto, renomeação e exclusão confirmada. Renomeação preserva rascunho/cursor; exclusão é transacional e bloqueada durante Streaming.

| AC | Estado |
|---|---|
| AC-01 Envio/recebimento | PASS |
| AC-02 Histórico/restart | PASS |
| AC-03 Estados distintos | PASS |
| AC-04 Contexto minimizado/explicável + orçamento | PASS |
| AC-05 Cancelamento | PASS |
| AC-06 Falhas/UX responsiva | PASS |
| AC-07 Exclusão/anexos | PASS |

Fichas em `07_STATE/EVIDENCE/M0008/AC-M0008-01.md` a `AC-M0008-07.md`.

## CI final M0008

[CI #50397034238](https://github.com/lmacrifilho-prog/Capri/actions/runs/50397034238) — 2/2 SUCCESS, commit `7a8ea66f0666d5a64cf4e0cc8857776fd4d146d0`.
- Windows x64 job `155489637026`: 150 testes do workspace, smoke Ollama real (1 pass), fmt, Clippy e build release.
- Windows 11 ARM64/app x64 job `155489637597`: testes, build, captura de janela/resize/focus e processo encerrado com ExitCode 0.
- Artefato GUI (7 arquivos): https://github.com/lmacrifilho-prog/Capri/actions/runs/50397034238/artifacts/17272580938.
- Relatórios `CI-RUN-50397034238-2026-12-18.md` e `RISK-M0008-R2-R3-R4.md`.

## Riscos

R2 MITIGATED — runner com Ollama real; máquina do usuário não verificada.  
R3 MITIGATED — orçamento UTF-8 conservador; tokenizer exato não implementado.  
R4 MITIGATED — GPUI keyboard interaction automatizada; UAT manual/envio com perfil pessoal ainda pré-release.  
R5 mitigado com limitações; R6 aceito em DEC-017. Permanecem fora da CI: disk-full/power-loss, latência quantitativa, Windows 10 22H2 e smoke gráfico Windows x64 nativo.

DEC-016 fixa protocolo Ollama NDJSON. DEC-017 resolve B-002; DEC-018 resolve B-007. PR #7 continua Draft; não mesclar nem iniciar M0009 sem autorização humana explícita.


## M0009 — contexto de abertura (2026-12-22)

- Branch: `mission/M0009-controlled-tool-execution`; criada a partir do HEAD M0008 `33010bb3da264a47e8fe7f4fe561cd3f95c86992`.
- CI #50460977467: 2/2 jobs SUCCESS; PR #7 permanece Draft, aberta e sem merge.
- `main` continua em `4940282a88f95b113654cf379df26d96cdd484f2`; working tree local NOT_VERIFIED.
- M0003 e M0008 são dependências DONE por evidência; M0008 7/7 AC PASS.
- Arquitetura observada: quatro crates (`capri-domain`, `capri-application`, `capri-infrastructure`, `capri-desktop`). Primeiro módulo de ferramentas criado em `capri-domain::tools`; Application ainda sem registry/dispatcher.
- Plano inicial: contratos de manifesto, schema, risco e permissões em Domain; registry, policy engine, approvals e dispatcher em Application; adapters e audit persistente em Infrastructure depois de contratos estáveis. Sem shell arbitrário; deny-by-default.
- M0009 AC-01..07 permanecem NOT_VERIFIED; nenhum AC pode ser promovido antes de CI e evidência ponta a ponta.