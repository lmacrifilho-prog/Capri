# Procedimento de execução de missão

## Antes de começar

1. Confirmar que há no máximo uma missão `IN_PROGRESS`.
2. Conferir que dependências estão `DONE` e critérios/evidências disponíveis.
3. Verificar identidade do repo, branch, commit, status e modificações não commitadas.
4. Ler entradas da missão, arquitetura e risco relacionado.
5. Anotar hipótese, lacuna e decisão reversível.
6. Escrever plano curto: objetivo, subtarefas, arquivos prováveis, risco e comandos de validação.
7. Criar branch por missão somente após confirmar autorização/acesso e preservar working tree.

## Durante

- Trabalhar em passos pequenos.
- Após cada componente, executar validação local apropriada.
- Atualizar plano quando descoberta alterar o caminho, sem expandir escopo ocultamente.
- Manter diff legível e evitar formatar arquivos alheios.
- Registrar evidências contemporâneas.
- Se houver falha ambiental, tentar diagnóstico seguro; não contornar política ou desabilitar segurança.

## Antes de concluir

- Revisar diff completo e status Git.
- Rodar suíte pertinente e testes negativos.
- Verificar segredos, dependências e licenças.
- Mapear AC → evidência.
- Classificar risco residual.
- Preencher relatório da missão.
- Atualizar `PROJECT_STATE`, `MISSION_BOARD`, `RISK_REGISTER`, `BACKLOG` e `DECISION_LOG` quando aplicável.
- Preparar prompt seguinte.
- Fazer commit/PR apenas se autorizado e permitido.

## Critério de parada

Parar quando: dependência não está pronta; acesso/credencial necessário está ausente; risco exige aprovação; ambiente está inconsistente; mudanças do usuário estão em conflito; ou o escopo não pode ser cumprido sem alterar decisão aprovada. Registrar o bloqueio e a ação de menor risco.
