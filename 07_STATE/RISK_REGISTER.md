# Registro de riscos vivo — atualização M0001

| ID | Risco | Prob. | Impacto | Mitigação | Dono | Estado |
|---|---|---|---|---|---|---|
| R-001 | Working tree local e alterações preexistentes não observáveis pela API GitHub | Alta | Alto | Limitação aceita para M0001 pela DEC-011, pois o AC-02 foi restringido ao estado remoto. Manter `NOT_VERIFIED`; antes de qualquer modificação futura do workspace local, obter baseline explícita e preservar alterações | Engenharia/usuário | ACCEPTED_SCOPE_LIMITATION |
| R-002 | Windows 10 22H2 sem suporte regular geral para edições abrangidas | Alta | Alto | Definir ESU/LTSC/Windows 11 e política de release; distinguir compatibilidade e segurança | Produto | OPEN |
| R-003 | GPUI pré-1.0 com breaking changes | Alta | Alto | Fixar revisão, isolar UI e validar APIs | Arquitetura | OPEN |
| R-004 | Prompt injection via provider/browser/Skill | Alta | Crítico | Separação instrução/dado, tool policy e testes de ameaça | Segurança | OPEN |
| R-005 | Tool/agent executa side effect não autorizado | Média | Crítico | Deny-by-default, aprovação vinculada e revalidação backend | Segurança | OPEN |
| R-006 | Exposição de credenciais/histórico | Média | Crítico | Secret storage, minimização, masking e auditoria | Segurança | OPEN |
| R-007 | Computer Use atua no alvo errado | Média | Crítico | Resolver target, preview, aprovação, pós-condição e kill switch | Computer Use | OPEN |
| R-008 | Storage/migração perde dados | Média | Alto | Transação, backup/restore e testes de crash | Dados | OPEN |
| R-009 | Dependência/licença/supply-chain incompatível | Média | Alto | Dependency review, lockfile, audit e SBOM | Engenharia | OPEN |
| R-010 | Distribuição/instalador não confiável ou bloqueado | Média | Alto | Provenance, hash/assinatura, instalação limpa e rollback | Release | OPEN |
| R-011 | Estado documental da missão ainda não integrado em main | Média | Médio | Revisar branch mission/M0001-repository-diagnostic; merge somente após aprovação humana | Engenharia/usuário | OPEN |
| R-012 | Não há CI/workflows nem testes de aplicação no snapshot remoto | Alta | Médio | Definir CI e estratégia em missão autorizada; não criar workflow durante M0001 | Engenharia | OPEN |

## Avaliação da sessão

O repositório remoto foi identificado e inventariado, e as referências remotas preexistentes foram preservadas. A limitação do working tree local foi aceita exclusivamente como exclusão de escopo de M0001 pela DEC-011: permanece `NOT_VERIFIED`, sem alegação de limpeza e sem autorização para descartá-lo. A atualização documental está isolada em branch e depende de revisão humana; merge não foi realizado.

Riscos anteriores de produto, segurança, Windows, GPUI, storage e supply chain permanecem abertos e serão tratados nas missões próprias. Nenhum deles foi considerado resolvido por esta inspeção.
