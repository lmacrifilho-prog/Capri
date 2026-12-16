# Armazenamento e migrações

## Questões a decidir

Tecnologia de persistência; diretórios; ACL; criptografia em repouso; chave; backup; recuperação; concorrência; WAL; transações; migração; retenção; exportação; exclusão; portabilidade e integridade.

## Regras

- Persistir somente dados necessários.
- Separar segredo de configuração e histórico.
- Usar transações para alterações relacionadas.
- Cada versão de schema possui migração sequencial e teste upgrade/downgrade quando aplicável.
- Fazer backup antes de migração destrutiva, com caminho e restore testado.
- Tratar crash durante gravação.
- Garantir que exclusão alcance anexos, índices e cópias derivadas conforme escopo.
- Não armazenar dados em diretório temporário sem política de limpeza.

## Testes

DB novo, DB versão anterior, migration interrompida, dados inválidos, arquivo bloqueado, disco cheio, corrupção, permissão negada, backup e restore, exclusão e concorrência.
