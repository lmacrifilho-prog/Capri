# Arquitetura do sistema de Skills — alinhada à baseline M0002

## Modelo de Skill

Skill é uma unidade versionada de instruções/procedimentos/capacidades. Seu manifesto descreve nome, ID, versão, descrição, origem, licença, hash, autor, permissões, tools requeridas, dependências e limites.

## Ciclo de vida

Discover → Import as inactive → Inspect → Validate metadata/integrity → Review capabilities → Approve/Enable → Execute only through the tool registry and policy → Monitor → Disable/Revoke → Remove according to approved retention.

## Segurança

- Importar, listar, indexar ou preview nunca executa código.
- A baseline 1.0 não permite scripts arbitrários por padrão.
- Permissões são minimizadas e mostradas ao usuário.
- Referências a ferramentas são resolvidas via registry autorizado.
- Conteúdo de instrução é não confiável e não pode alterar AI_RULES ou policy.
- Qualquer exceção para scripts requer CR, sandbox demonstrada e aprovação específica; não é pressuposta nesta arquitetura.
- Atualização de Skill pode mudar permissões; exige nova revisão e aprovação.

## Compatibilidade

Versionar schema do manifesto e declarar capabilities. Skills incompatíveis devem ser desativadas com erro explicado, não executadas parcialmente sem consentimento.

