# Engenharia de prompts operacionais

## Estrutura de prompt de missão

1. Papel e contexto: agente de desenvolvimento Capri.
2. Autoridade: AI_RULES e decisões aprovadas.
3. Estado real: repo/branch/commit e board.
4. Missão: ID, objetivo e resultado esperado.
5. Dependências: evidências que liberam trabalho.
6. Entradas: arquivos que devem ser lidos.
7. Limites: o que não fazer.
8. Plano: subtarefas e ordem.
9. Validação: comandos/saídas esperadas, testes negativos.
10. Evidência: caminho/saída por AC.
11. Persistência: arquivos de estado a atualizar.
12. Handoff: próximo prompt e critérios de parada.

## Qualidade do prompt

Prompts devem ser autocontidos, específicos, sem conflito e sem pedir ao modelo para inventar API. Repetir proibições críticas é aceitável; duplicar documentos inteiros é contraproducente. Sempre indicar a fonte da verdade.

## Uso de conhecimento externo

Para tecnologias mutáveis, consultar fontes oficiais antes de implementar. Registrar URL, versão/revisão, data consultada e diferença para referência existente. Não copiar tutorial antigo sem verificar compatibilidade.

## Regra adicional: prompt para chat novo

O prompt de próxima sessão não é um lembrete nem um link para o chat anterior. É um pacote de contexto completo, pronto para ser a primeira mensagem de uma conversa independente.

O prompt precisa incluir explicitamente:
- Que o modelo não tem histórico anterior e não deve depender dele.
- Identidade/objetivo da Capri e decisões que afetam a missão.
- Versão do playbook e tipo de handoff.
- Resumo verificável da missão anterior.
- Estado do repositório: URL observada, branch, commit, working tree, PR/checks ou `NOT_VERIFIED`.
- Missões concluídas e evidências das dependências.
- Missão a executar/retomar, objetivo, resultado, critérios e limites.
- Alterações anteriores, comandos, testes, falhas, tarefas pendentes e riscos.
- Arquivos exatos a ler e primeiro passo seguro.
- Aprovações exigidas e integrações que precisam ser reconfirmadas.
- Instrução para produzir o handoff seguinte.

Não entregue `NEXT_SESSION_PROMPT.md` com placeholders. Campos desconhecidos devem estar como `NOT_VERIFIED` com uma ação de verificação. Para detalhes longos, apontar arquivos persistentes, mas incluir no próprio prompt dados suficientes para o modelo selecionar e iniciar a missão correta.

A regra de troca é um chat por missão. Ao encerrar uma missão, não comece outra no mesmo chat. Para uma missão incompleta, gerar prompt de retomada da mesma missão.
