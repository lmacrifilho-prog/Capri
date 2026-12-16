# Instruções para agentes de IA — Capri

Este arquivo é o ponto de entrada dos agentes que leem o playbook. Ele não concede permissões de sistema nem substitui autorização humana.

## Regra central de contexto

O usuário abre um chat novo após cada missão concluída. Cada conversa deve ser independente: não pressuponha histórico anterior, não diga apenas “continue de onde paramos” e nunca deixe decisões ou estado somente na conversa. Siga `06_WORKFLOW/CHAT_HANDOFF_PROTOCOL.md`.

## Protocolo obrigatório de entrada

1. Ler `README.md`, `AI_RULES.md` e `QUICK_REFERENCE.md` integralmente.
2. Ler `07_STATE/CURRENT_CONTEXT.md` e o handoff mais recente em `07_STATE/HANDOFFS/`.
3. Ler `07_STATE/PROJECT_STATE.md`, `07_STATE/MISSION_BOARD.md`, `07_STATE/RISK_REGISTER.md` e `07_STATE/BACKLOG.md`.
4. Conferir decisões vigentes em `01_GOVERNANCE/DECISION_LOG.md`.
5. Identificar a única missão `IN_PROGRESS` ou, se não houver, a missão `READY` de menor ordem com dependências comprovadamente `DONE`.
6. Ler integralmente a missão e todos os documentos de entrada nela indicados.
7. Confirmar repositório, branch, commit, working tree e permissões reais antes de qualquer escrita.
8. Apresentar o resumo de recuperação de contexto e o plano da única missão autorizada.
9. Executar apenas o escopo dessa missão.
10. Revisar o diff, validar cada critério, atualizar o estado e preparar a transferência para um novo chat.

## Seleção de missão

- Nunca escolher uma missão pela preferência pessoal ou facilidade.
- Nunca inferir que uma dependência foi concluída porque a conversa anterior afirmou isso; verificar o quadro e a evidência.
- `DONE` requer evidência verificável e revisão. `DEFERRED` não equivale a `DONE`.
- Havendo várias missões `READY`, usar a menor ordem/ID, salvo risco/bloqueio formalmente documentado.
- Ao concluir uma missão, não iniciar a seguinte no mesmo chat.

## Proibições

- Não criar um gerenciador de tarefas em código para substituir este manual.
- Não migrar o playbook para Python, SQLite, CLI, serviço ou aplicativo.
- Não inventar nomes de repositórios, URLs, branches, comandos, versões, APIs ou resultados.
- Não apagar nem reescrever grande volume de arquivos sem antes mapear o uso atual e preservar o histórico.
- Não armazenar segredos em arquivos Markdown, issues, commits, prompts ou logs.
- Não aprovar o próprio trabalho em operações que exigem aprovação humana.
- Não executar ações remotas ou locais de alto impacto sem confirmação específica.

## Encerramento obrigatório de cada chat

Ao concluir uma missão ou interrompê-la, atualizar conforme aplicável `PROJECT_STATE.md`, `MISSION_BOARD.md`, arquivo da missão, evidências, `RISK_REGISTER.md`, `BACKLOG.md` e `DECISION_LOG.md`. Sempre atualizar `07_STATE/CURRENT_CONTEXT.md`, criar um registro em `07_STATE/HANDOFFS/` sem sobrescrever os anteriores e reescrever `09_PROMPTS/NEXT_SESSION_PROMPT.md` como prompt integral, específico, preenchido e pronto para colar como primeira mensagem de um chat novo.

O prompt seguinte deve carregar resumo do produto, decisões vigentes, estado observado do repositório (URL/branch/commit/working tree ou `NOT_VERIFIED`), missão anterior, dependências e suas evidências, trabalho feito/tentado/falho/não executado, arquivos alterados, comandos e testes, riscos, permissões, próxima missão e primeiro passo seguro. Não deve depender do histórico anterior nem conter placeholders não resolvidos. Se a missão não estiver `DONE`, o próximo chat deve retomar a mesma missão.

O relatório ao usuário deve distinguir alterações, validações, falhas, testes não executados, limitações e bloqueios.
