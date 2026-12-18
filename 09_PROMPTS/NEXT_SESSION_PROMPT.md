# PROMPT DE CONTINUIDADE — CAPRI

Repo: https://github.com/lmacrifilho-prog/Capri  
Branch: `mission/M0008-conversation-context-history`  
PR #7: Draft, aberta e NÃO mesclada.  
Main/base: `4940282a88f95b113654cf379df26d96cdd484f2`  
HEAD funcional validado: `1f1de18dce5a152aa6ebb6f7d761e53c043de37c`  
Working tree local: `NOT_VERIFIED`.

## Estado

M0006 DONE 6/6; M0007 DONE 6/6; M0008 DONE na branch 7/7 AC PASS. Não reabrir nem reiniciar a M0008 sem motivo concreto. M0009 NÃO INICIADA; não começar sem instrução/autorização explícita.

## Evidência final M0008

CI #505: https://github.com/lmacrifilho-prog/Capri/actions/runs/50382768222, 2/2 SUCCESS no commit `1f1de18dce5a152aa6ebb6f7d761e53c043de37c`. Windows x64 job 155439768204 e Windows 11 job 155439769133, 145 testes do workspace aprovados por runner. Smoke de janela e artefato de sete arquivos: https://github.com/lmacrifilho-prog/Capri/actions/runs/50382768222/artifacts/17265167584. Fichas e relatório em `07_STATE/EVIDENCE/M0008/`.

## Decisões

DEC-013 Ollama local; DEC-014 Credential Manager LocalMachine para providers autenticados futuros; DEC-015 risco residual connect/write; DEC-016 protocolo Ollama NDJSON; DEC-017 retenção até exclusão explícita, sem sync/backup gerenciados/crypto própria, sem anexos; DEC-018 seleção explícita de perfil Ready para a próxima mensagem, sem hot-swap durante geração. B-002 e B-007 RESOLVED.

## Limitações

Ollama real do usuário não testado; sem teste manual de composer; sem orçamento/truncamento numérico de tokens; sem disk-full/power-loss real; sem métrica quantitativa de latência; sem validação Windows 10 22H2 ou Windows x64 gráfico nativo nesta CI. ACL não equivale a criptografia; secure_delete não garante apagamento forense absoluto.

## Governança

Revisar o diff e a PR #7. Não fazer merge, fechar PR, alterar main, publicar release ou iniciar M0009 sem autorização humana. Não afirmar working tree local limpa. Não implementar escopo futuro (anexos, sync, browser, tools, telemetria de conteúdo) sem aprovação.
