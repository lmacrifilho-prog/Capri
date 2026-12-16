# Controle de mudanças

## Quando abrir Change Request (CR)

Abrir CR quando a proposta alterar requisito, comportamento de produto, plataforma-alvo, tecnologia-base, arquitetura, DAG, critério de aceitação, política de segurança, dependência crítica, modelo de dados incompatível ou calendário/escopo da 1.0.

## Conteúdo mínimo

1. Identificador e solicitante.
2. Problema e evidência que motivam a mudança.
3. Estado atual e estado proposto.
4. Alternativas avaliadas (incluindo não alterar).
5. Impacto em requisitos, código, dados, compatibilidade, segurança, testes e missões dependentes.
6. Plano de migração/rollback.
7. Risco residual.
8. Aprovação e data.

## Fluxo

Proposta → análise de impacto → decisão humana se material → atualização de decisões/requisitos/roadmap/missões → implementação em missão autorizada → validação → encerramento do CR.

## Não fazer

Não “corrigir” o roadmap silenciosamente. Não editar a dependência de uma missão só para liberar a fila. Não marcar requisito como removido sem versão e razão. Preservar histórico da decisão substituída.
