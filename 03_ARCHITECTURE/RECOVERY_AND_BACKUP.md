# Backup, recuperação e continuidade de dados

## Objetivo

Garantir que falhas de processo, app, SO, storage ou atualização não levem silenciosamente à perda/corrupção de conversas e configurações.

## Decisões obrigatórias

- Identificar dados críticos e dados regeneráveis.
- Definir localização e escopo de backup.
- Definir retenção, criptografia e proteção de backup.
- Definir formato exportável/importável e compatibilidade de versão quando requisito aprovado.
- Definir política para secrets: nunca incluí-los em exportação comum.
- Definir restauração por etapas e comportamento quando esquema antigo não puder migrar.

## Testes

Backup consistente com app ativo, restore em perfil limpo, migração interrompida, disco cheio, arquivo bloqueado, corrupção parcial, remoção de anexos, restore de versão anterior e falha de update.

## UX

Explicar o que é salvo e onde; nunca afirmar backup concluído sem verificar integridade. Ações destrutivas devem oferecer export/backup antes quando apropriado, sem bloquear o usuário em falsas garantias.
