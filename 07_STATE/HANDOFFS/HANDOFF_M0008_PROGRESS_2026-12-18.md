# Handoff — M0008 concluída — atualizado em 2026-12-19

## Estado remoto

- Repo: https://github.com/lmacrifilho-prog/Capri
- Branch: `mission/M0008-conversation-context-history`
- Main/base: `4940282a88f95b113654cf379df26d96cdd484f2` — sem alteração da M0008.
- Commit funcional validado: `7a8ea66f0666d5a64cf4e0cc8857776fd4d146d0`.
- PR #7: aberta, Draft, não mesclada.
- M0008: **DONE — 7/7 AC PASS; R2/R3/R4 mitigados com limites documentados**.
- Working tree local: NOT_VERIFIED.
- M0006/M0007 DONE e integradas; M0009 não iniciada e aguarda autorização.

## Entrega

Domain/Application de conversa, ContextSnapshot com orçamento/truncamento conservador, cancelamento, SQLite, adapter local Ollama NDJSON e interface GPUI com histórico/composer/status/perfil, renomear e excluir. Renomeação preserva rascunho/cursor. Exclusão é transacional, com cascade, bloqueio Streaming e confirmação. DEC-017 aprovou retenção, exclusão, ausência de backup/sync gerenciados, ausência de criptografia própria adicional e sem anexos. DEC-018 resolveu seleção de perfil Ready após startup sem hot-swap durante geração.

## Riscos R2/R3/R4

- R2 MITIGATED: CI instalou Ollama oficial, baixou qwen2.5:0.5b (397 MB), verificou identidade e concluiu streaming real em /api/chat. Máquina do usuário não observada.
- R3 MITIGATED: janela 4.096, reserva 768 resposta + 256 template, entrada 3.072; tamanho UTF-8 + 16 por mensagem; mensagens antigas primeiro. Não é tokenizer exato por modelo.
- R4 MITIGATED: GPUI TestApp digita texto e envia Ctrl+Enter, com resultado aprovado nos dois runners. Manual UAT e envio completo com runtime/perfil da instalação pessoal permanecem pré-release.

## Validação

- CI #50397034238: https://github.com/lmacrifilho-prog/Capri/actions/runs/50397034238; 2/2 SUCCESS no HEAD funcional `7a8ea66f0666d5a64cf4e0cc8857776fd4d146d0`.
- Windows x64 job `155489637026`: 150 testes workspace, smoke real Ollama (1 pass), fmt, Clippy, release build.
- Windows 11 job `155489637597`: testes, build, janela, resize/DPI/focus, fechamento limpo e upload.
- Artifact ID 17272580938: https://github.com/lmacrifilho-prog/Capri/actions/runs/50397034238/artifacts/17272580938.
- Fichas AC-01..07, CI report, risco R2/R3/R4 e renomeação em `07_STATE/EVIDENCE/M0008/`.

## Limitações ainda pré-release

Sem disk-full/power-loss real ou métrica quantitativa de latência; sem validação Windows 10 22H2 ou Windows x64 gráfico nativo nesta CI; UAT manual com usuário e perfil pessoal não feito. SQLite sem criptografia própria adicional; ACL não equivale a criptografia; secure_delete não garante apagamento forense absoluto.

**Próximo passo de governança:** revisão do diff/PR #7. Manter Draft até autorização humana de merge. Não alterar main, não mesclar e não iniciar M0009 sem instrução/aprovação explícita.
