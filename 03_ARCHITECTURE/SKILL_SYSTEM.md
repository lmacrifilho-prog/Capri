# Arquitetura do sistema de Skills

## Modelo de Skill

Skill é uma unidade versionada de instruções/procedimentos/capacidades. Seu manifesto descreve nome, ID, versão, descrição, origem, licença, hash, autor, permissões, tools requeridas, dependências e limites.

## Ciclo de vida

Discover → Import as inactive → Inspect → Validate metadata/integrity → Review capabilities → Approve/Enable → Execute through tool registry → Monitor → Disable/Revoke → Remove according to retention.

## Segurança

- Importar nunca executa código.
- Listar/preview não executa scripts.
- Permissões são minimizadas e mostradas ao usuário.
- Referências a ferramentas são resolvidas via registry autorizado.
- Conteúdo de instrução é não confiável e não pode alterar AI_RULES ou policy.
- Scripts, caso aprovados futuramente, requerem sandbox, recursos limitados e análise independente.
- Atualização de Skill pode mudar permissões; exige nova revisão e aprovação.

## Compatibilidade

Versionar schema do manifesto e declarar capabilities. Skills incompatíveis devem ser desativadas com erro explicado, não executadas parcialmente sem consentimento.
