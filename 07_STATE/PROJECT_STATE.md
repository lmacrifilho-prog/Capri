# Estado persistente do projeto Capri

**Atualizado:** 2026-12-19 (America/Sao_Paulo)  
**Repositório:** https://github.com/lmacrifilho-prog/Capri  
**Main:** `4940282a88f95b113654cf379df26d96cdd484f2` (PR #6 integrada; M0008 ainda não mesclada).  
**Branch M0008:** `mission/M0008-conversation-context-history`; commit funcional validado `7a8ea66f0666d5a64cf4e0cc8857776fd4d146d0`.  
**PR #7:** Draft e aberta, não mesclada.  
**Working tree local:** `NOT_VERIFIED`.

## Estado das missões

- M0003: DONE.
- M0004: DONE.
- M0005: DONE, 6/6 PASS.
- M0006: DONE, 6/6 PASS.
- M0007: DONE, 6/6 PASS; PR #6 integrada.
- **M0008: DONE na branch, 7/7 AC PASS; CI #50397034238 2/2 SUCCESS.**
- **M0009: IN_PROGRESS** na branch `mission/M0009-controlled-tool-execution`, criada a partir do HEAD validado da M0008 (`33010bb3da264a47e8fe7f4fe561cd3f95c86992`).

## Fechamento de M0008

- AC-01..07 PASS. Fichas individuais em `07_STATE/EVIDENCE/M0008/`.
- CI #50397034238: https://github.com/lmacrifilho-prog/Capri/actions/runs/50397034238.
- Windows x64 job `155489637026`: 150 testes do workspace, smoke real Ollama (1 pass), fmt, Clippy e release build.
- Windows 11 GUI job `155489637597`: suíte do workspace, build, smoke de janela/resize/focus e captura.
- Artefato GUI: https://github.com/lmacrifilho-prog/Capri/actions/runs/50397034238/artifacts/17272580938.
- DEC-017 resolveu B-002; DEC-018 resolveu B-007.
- Renomeação em `FEATURE-M0008-CONVERSATION-RENAME.md`.
- R2/R3/R4 mitigados com resíduos descritos em `RISK-M0008-R2-R3-R4.md`: usuário não teve sua própria instalação Ollama verificada; orçamento não é tokenizer exato; teste GPUI não é UAT físico com perfil pessoal.
- R5 mitigado com limitações; R6 aceito com risco residual.
- `main` continua em `4940282a88f95b113654cf379df26d96cdd484f2`; PR #7 requer revisão e aprovação humana específica antes de merge.


## Abertura da M0009 — 2026-12-22

- Branch: `mission/M0009-controlled-tool-execution`.
- Base: `33010bb3da264a47e8fe7f4fe561cd3f95c86992`; CI #50460977467 com 2/2 jobs SUCCESS.
- Dependências M0003/M0008 verificadas por evidência. M0008: 7/7 AC PASS.
- PR #7 permanece Draft e sem merge; `main` permanece inalterada. Working tree local continua `NOT_VERIFIED`.
- Inspeção de arquitetura: modular monolith de quatro crates. Criado `capri_domain::tools` com ToolId, ToolVersion, ToolRisk, ToolPermission, ToolOrigin, ToolValue, ToolSchema e ToolManifest; testes adicionados. Runtime de execução ainda ausente.
- CI #51138211275 falhou em `cargo fmt --check` no commit `8936ab9976008bd66026f6604b1b9b990d948d0c`; correções adicionais aplicadas no commit `2933cfb0a42bd33ebba21e72572d78d9c3a8107d`, após a CI #51138458205 ainda apontar diferenças de Rustfmt no commit `2ede38b...`. CI do HEAD atual ainda não observada; Clippy, testes e build não foram alcançados. AC-M0009-01..07: `NOT_VERIFIED`.

## Atualização M0009 — 2026-12-22

- PR #8 criada em Draft, base `mission/M0008-conversation-context-history`, head `mission/M0009-controlled-tool-execution`. PR #7 segue Draft. Nenhuma mesclada.
- `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`.
- Pipeline parcial implementado: Domain tool contracts; Application registry, deny-by-default policy, approval ledger single-use, dispatcher, timeout/cancelamento e limite de quatro workers; audit SQLite; ferramenta read-only `text-metrics`; ponto de composição no `ApplicationRuntime`.
- CI #542 falhou em dois erros de compilação, corrigidos em `11440f045789ad9f23a90cee67331fb6a5bd74a5`. CI #544 passou fmt e iniciou Clippy, mas foi cancelada por push subsequente. Runs #545/#546 também canceladas. Nenhuma CI completa e não cancelada foi confirmada para o HEAD atual.
- Adaptador de aprovação humana na UI e bootstrap real do executor/audit ainda pendentes; smoke GUI M0009 não executado.
- AC-M0009-01..07: `NOT_VERIFIED`, 0/7 PASS.
- Evidência: `07_STATE/EVIDENCE/M0009/PROGRESS-APPLICATION-PIPELINE-2026-12-22.md`.
