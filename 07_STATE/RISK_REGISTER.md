# Registro de riscos vivo — após encerramento M0002

| ID | Risco | Prob. | Impacto | Mitigação | Dono | Estado |
|---|---|---|---|---|---|---|
| R-001 | Working tree local e alterações preexistentes não observáveis pela API GitHub | Alta | Alto | Manter NOT_VERIFIED; antes de qualquer modificação de workspace local, obter baseline explícita e preservar alterações. DEC-011 limitou somente M0001. | Engenharia/usuário | OPEN — NOT_VERIFIED para trabalho local |
| R-002 | Windows 10 22H2 sem suporte regular geral para edições abrangidas | Alta | Alto | Documentar ESU/LTSC/Windows 11 e política de release; não confundir compatibilidade e segurança | Produto | OPEN |
| R-003 | GPUI pré-1.0 com breaking changes | Alta | Alto | Fixar revisão, isolar UI e validar APIs | Arquitetura | OPEN |
| R-004 | Prompt injection via provider/browser/Skill | Alta | Crítico | Separação instrução/dado, tool policy e testes de ameaça | Segurança | OPEN |
| R-005 | Tool/agent executa side effect não autorizado | Média | Crítico | Deny-by-default, aprovação vinculada e revalidação backend | Segurança | OPEN |
| R-006 | Exposição de credenciais/histórico | Média | Crítico | Secret storage, minimização, masking e auditoria | Segurança | OPEN |
| R-007 | Computer Use atua no alvo errado | Média | Crítico | Resolver target, preview, aprovação, pós-condição e kill switch | Computer Use | OPEN |
| R-008 | Storage/migração perde dados | Média | Alto | Transação, backup/restore e testes de crash | Dados | OPEN |
| R-009 | Dependência/licença/supply-chain incompatível | Média | Alto | Dependency review, lockfile, audit e SBOM | Engenharia | OPEN |
| R-010 | Distribuição/instalador não confiável ou bloqueado | Média | Alto | Provenance, hash/assinatura, instalação limpa e rollback | Release | OPEN |
| R-011 | Integração documental da M0001 | Média | Médio | PR #2 e PR #3 integradas em main | Engenharia/usuário | CLOSED |
| R-012 | Não há CI/workflows nem testes de aplicação no snapshot remoto | Alta | Médio | Definir CI e estratégia em missão autorizada; não antecipar implementação | Engenharia | OPEN |
| M0002-R1 | Detalhes de implementação ainda pendentes podem ser confundidos com decisões aprovadas | Média | Alto | DEC-012 ratifica a baseline e distingue limites aprovados de detalhes abertos em OPEN_PRODUCT_DECISIONS.md | Produto/usuário | MITIGATED — escolhas específicas continuam abertas |
| M0002-R2 | Requisitos Must podem perder rastreabilidade ou prova | Média | Alto | Matriz individual requisito→missão→AC→teste e verificação de órfãos | Engenharia | MITIGATED — AC-05 PASS documental |
| M0002-R3 | Lifecycle Windows pode ser comunicado incorretamente | Média | Alto | PLATFORMS_SUPPORT com fonte oficial Microsoft, ESU diferenciado e aceitação de risco no release | Produto | MITIGATED — comunicação especificada; risco de suporte persiste |

## Avaliação M0002

A baseline `CAPRI-1.0-RB-0.1` foi aprovada pelo usuário e ratificada por DEC-012. Os limites aprovados estão separados dos detalhes nominais/técnicos ainda abertos. AC-M0002-01..07 estão PASS e a PR #4 foi integrada/verificada em `main` no commit `e401f4e46dfcb754f5b3b8429025d1525c8d2314`; o risco de integração documental da M0002 está encerrado. A working tree local continua NOT_VERIFIED. Nenhum risco de implementação é declarado mitigado por ausência de testes; riscos de produto permanecem abertos. M0003 está READY, não iniciada.
