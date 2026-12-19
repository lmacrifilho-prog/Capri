# PROMPT DE CONTINUIDADE — CAPRI

Repo: https://github.com/lmacrifilho-prog/Capri  
Branch: `mission/M0008-conversation-context-history`  
PR #7: Draft, aberta e NÃO mesclada.  
Main/base: `4940282a88f95b113654cf379df26d96cdd484f2`  
Commit funcional validado: `7a8ea66f0666d5a64cf4e0cc8857776fd4d146d0`  
Working tree local: `NOT_VERIFIED`.

## Estado

M0006 DONE 6/6; M0007 DONE 6/6; M0008 DONE na branch 7/7 AC PASS. Não reabrir M0008 sem motivo concreto. R2/R3/R4 estão MITIGATED com limitações explícitas; evidências em `07_STATE/EVIDENCE/M0008/RISK-M0008-R2-R3-R4.md`. M0009 NÃO INICIADA; não começar sem instrução/autorização explícita do usuário.

## Evidência final M0008

CI #50397034238: https://github.com/lmacrifilho-prog/Capri/actions/runs/50397034238 — 2/2 SUCCESS no commit `7a8ea66f0666d5a64cf4e0cc8857776fd4d146d0`.
- Windows x64 job `155489637026`: 150 testes de workspace, fmt, Clippy, build release e smoke separado com Ollama oficial + qwen2.5:0.5b; geração real passou.
- Windows 11 Enterprise ARM64/app x64 job `155489637597`: 150 testes de workspace, build, smoke de janela, resize/DPI/focus, fechamento limpo e captura.
- Artefato GUI de 7 arquivos: https://github.com/lmacrifilho-prog/Capri/actions/runs/50397034238/artifacts/17272580938.
- Relatórios `CI-RUN-50397034238-2026-12-18.md`, `AC-M0008-01.md`, `AC-M0008-04.md`, `AC-M0008-07.md` e `RISK-M0008-R2-R3-R4.md`.

## Riscos residuais

- R2: runner real passou; a instalação pessoal do usuário não foi verificada.
- R3: orçamento conservador UTF-8, não tokenizer exato por modelo.
- R4: GPUI automatizado passou; UAT manual e envio completo com perfil pessoal não feitos.
- Sem disk-full/power-loss real, métrica quantitativa de latência, Windows 10 22H2 ou smoke gráfico Windows x64 nativo. ACL não equivale a criptografia; secure_delete não garante apagamento forense absoluto.

## Governança

Revisar o diff e a PR #7. Não fazer merge, fechar PR, alterar main, publicar release ou iniciar M0009 sem autorização humana. Não afirmar working tree local limpa. Não implementar escopo futuro (anexos, sync, browser, tools, telemetria de conteúdo) sem aprovação.
