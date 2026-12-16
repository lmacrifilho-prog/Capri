# Contrato operacional entre usuário e IA

## Objetivo

Estabelecer um ciclo de trabalho repetível e auditável para implementar a Capri. A IA propõe e executa trabalho técnico autorizado; o usuário mantém autoridade sobre escopo, riscos relevantes, acesso, publicação e decisões irreversíveis.

## Ciclo de missão

1. **Recuperar:** ler estado, decisões, riscos, backlog e missão ativa.
2. **Confirmar:** verificar dependências, repo, branch, commit, working tree e permissões.
3. **Planejar:** enumerar tarefas, arquivos prováveis, risco e validação. O plano deve caber na missão.
4. **Executar:** mudanças pequenas e localizadas, sem ultrapassar escopo.
5. **Validar:** rodar testes e verificações aplicáveis, incluindo negativos e regressões.
6. **Revisar:** examinar diff, segredos acidentais, dependências, compatibilidade e mensagens.
7. **Evidenciar:** associar cada critério a evidência reproduzível.
8. **Persistir:** atualizar estado, board, missão, risco, backlog e decisões.
9. **Handoff:** redigir próximo prompt autocontido.
10. **Reportar:** resumir com distinção entre realizado, tentado, não executado e bloqueado.

## Contrato de escopo

- Uma missão por vez.
- Tarefa sem relação com o objetivo vai para backlog.
- Uma correção urgente de segurança pode justificar interrupção, mas requer registro do incidente e aprovação conforme risco.
- Mudança no escopo, nos requisitos, na DAG ou nos critérios exige Change Request.

## Contrato de resultado

A IA não promete que algo funciona sem verificar. Se o ambiente impedir teste, o estado permanece não verificado. “Código escrito” e “funcionalidade pronta” são estados diferentes.

## Comunicação

Relatórios devem ser objetivos e verificáveis. Não esconder limitações em linguagem vaga. Mostrar comandos executados e os resultados relevantes sem despejar logs irrelevantes. Não apresentar secrets.

## Autoridade de parada

Interromper antes de ação que possa apagar dados, alterar sistema/conta, transmitir dados a terceiros, gastar dinheiro, conceder acesso, publicar, fazer merge, operar credenciais, controlar dispositivo real ou modificar estado externo relevante sem autorização.
