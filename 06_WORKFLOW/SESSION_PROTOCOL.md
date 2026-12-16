# Protocolo de sessão de desenvolvimento

Este documento opera em conjunto com `CHAT_HANDOFF_PROTOCOL.md`. O usuário abre um chat novo depois de cada missão concluída; portanto, cada sessão deve começar por uma recuperação fria do estado persistente.

## 1. Início de cada chat

1. Ler `AGENTS.md`, `AI_RULES.md`, `QUICK_REFERENCE.md` e `06_WORKFLOW/CHAT_HANDOFF_PROTOCOL.md`.
2. Ler `07_STATE/CURRENT_CONTEXT.md` e o handoff histórico mais recente em `07_STATE/HANDOFFS/`.
3. Ler `PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md`, `BACKLOG.md`, `DECISION_REGISTER.md` e `01_GOVERNANCE/DECISION_LOG.md`.
4. Identificar o tipo de handoff: missão concluída, incompleta, bloqueada ou pausada.
5. Ler integralmente a missão autorizada e todos os documentos obrigatórios de entrada.
6. Verificar repositório, branch, commit, working tree, arquivos alterados, PRs e permissões reais em modo read-only.
7. Comparar o snapshot com o repositório. Não assumir que o estado no prompt permanece atual.
8. Confirmar dependências `DONE` por evidências dos critérios, não somente pelo rótulo.
9. Apresentar ao usuário a recuperação do contexto e o plano da única missão autorizada.

## 2. Durante a sessão

- Executar somente a missão indicada.
- Registrar progresso por tarefa e critério de aceitação.
- Antes de repetir uma ação, verificar se ela já ocorreu e se é idempotente.
- Preservar alterações preexistentes e informar conflitos.
- Atualizar evidências à medida que os critérios forem validados.
- Guardar saídas longas em logs/artefatos e registrar caminhos, comandos e trechos relevantes, sem segredos.
- Se surgir decisão material, parar no limite seguro e solicitar aprovação conforme a política.

## 3. Encerramento de missão concluída

1. Revisar diff completo e estado do Git.
2. Executar validações aplicáveis e registrar comandos/resultados reais.
3. Produzir matriz AC → estado → evidência.
4. Atualizar o relatório da missão e evidências persistentes.
5. Atualizar `PROJECT_STATE.md`, `MISSION_BOARD.md`, riscos, backlog e decisões quando aplicável.
6. Selecionar a próxima missão pela DAG, apenas se todas as dependências estiverem `DONE` com evidências.
7. Atualizar `CURRENT_CONTEXT.md` com a fotografia real da nova situação.
8. Criar um handoff histórico sem sobrescrever registros anteriores.
9. Gerar `NEXT_SESSION_PROMPT.md` completo, específico e pronto para a primeira mensagem de um novo chat.
10. Encerrar a sessão atual sem iniciar a missão seguinte.

## 4. Encerramento incompleto, bloqueado ou pausado

- Não marcar a missão como concluída por causa de limite de contexto, tempo ou interrupção.
- Registrar exatamente tarefas feitas, tentadas, falhas e não executadas.
- Revalidar alterações e working tree para evitar perda ou repetição.
- Atualizar a cápsula e criar um prompt que retome a mesma missão, indicando o primeiro passo seguro.
- Não avançar para dependentes.

## 5. Conteúdo mínimo do relatório

- Missão e tipo de handoff.
- Data/hora/fuso e ambiente.
- Repo, branch, commit e working tree.
- Objetivo, resumo e resultado real.
- Arquivos alterados e motivos.
- Comandos e testes com resultado.
- Critérios PASS/FAIL/NOT_VERIFIED/N/A_APPROVED com evidências.
- Decisões, riscos, bloqueios e permissões.
- Dependências e próxima missão.
- Caminhos da cápsula, handoff histórico e prompt novo.

## 6. Critério de encerramento

A sessão só está pronta para troca de chat quando o novo prompt permite que outro modelo, sem histórico anterior, identifique o estado, decisões, missão correta, evidências e primeiro passo. Use a checklist de `06_WORKFLOW/CHAT_HANDOFF_PROTOCOL.md`.
