# Registro de riscos vivo — M0003 concluída; riscos residuais ativos

| ID | Risco | Prob. | Impacto | Mitigação | Dono | Estado |
|---|---|---|---|---|---|---|
| R-001 | Working tree local e alterações preexistentes não observáveis pela API GitHub | Alta | Alto | Manter NOT_VERIFIED; antes de qualquer modificação de workspace local, obter baseline explícita e preservar alterações. DEC-011 limitou somente M0001. | Engenharia/usuário | OPEN — NOT_VERIFIED para trabalho local |
| R-002 | Windows 10 22H2 sem suporte regular geral para edições abrangidas | Alta | Alto | Documentar ESU/LTSC/Windows 11 e política de release; não confundir compatibilidade e segurança | Produto | OPEN |
| R-003 | GPUI pré-1.0 com breaking changes | Alta | Alto | Fixar revisão, isolar UI e validar APIs | Arquitetura | OPEN |
| R-004 | Prompt injection via provider/browser/Skill | Alta | Crítico | Separação instrução/dado, tool policy e testes de ameaça | Segurança | OPEN |
| R-005 | Tool/agent executa side effect não autorizado | Média | Crítico | Deny-by-default, aprovação vinculada e revalidação backend | Segurança | OPEN |
| R-006 | Exposição de credenciais/histórico | Média | Crítico | Secret storage, minimização, masking e auditoria | Segurança | OPEN |
| R-007 | Computer Use atua no alvo errado | Média | Crítico | Resolver target, preview, aprovação, pós-condição e kill switch; OCR apenas como fallback local, explicitamente delimitado, não confiável e sem autorização própria | Computer Use | OPEN |
| R-008 | Storage/migração perde dados | Média | Alto | Transação, backup/restore e testes de crash | Dados | OPEN |
| R-009 | Dependência/licença/supply-chain incompatível | Média | Alto | Dependency review, lockfile, audit e SBOM | Engenharia | OPEN |
| R-010 | Distribuição/instalador não confiável ou bloqueado | Média | Alto | Provenance, hash/assinatura, instalação limpa e rollback | Release | OPEN |
| R-011 | Integração documental da M0001 | Média | Médio | PR #2 e PR #3 integradas em main | Engenharia | CLOSED |
| R-012 | Não há CI/workflows nem testes de aplicação no snapshot remoto | Alta | Médio | Definir CI e estratégia em missão autorizada; não antecipar implementação | Engenharia | OPEN |
| M0002-R1 | Detalhes de implementação ainda pendentes podem ser confundidos com decisões aprovadas | Média | Alto | DEC-012 ratifica a baseline e distingue limites aprovados de detalhes abertos em OPEN_PRODUCT_DECISIONS.md | Produto/usuário | MITIGATED — escolhas específicas continuam abertas |
| M0002-R2 | Requisitos Must podem perder rastreabilidade ou prova | Média | Alto | Matriz individual requisito→missão→AC→teste e verificação de órfãos | Engenharia | MITIGATED — AC-05 PASS documental |
| M0002-R3 | Lifecycle Windows pode ser comunicado incorretamente | Média | Alto | PLATFORMS_SUPPORT com fonte oficial Microsoft, ESU diferenciado e aceitação de risco no release | Engenharia | MITIGATED — comunicação especificada; risco de suporte persiste |
| M0003-R1 | GPUI pré-1.0 e par de crates pode mudar | Alta | Alto | Isolar Presentation; fixar gpui + gpui_platform e toolchain em M0004; smoke test em M0005; testar runtime Win10 22H2 x64 e Win11 x64 | Arquitetura | OPEN — compatibilidade runtime não verificada |
| M0003-R2 | Policy/dispatcher ainda não implementados | Média | Crítico | Único fluxo arquitetural; implementar/testar em M0009 e M0017 | Segurança | OPEN — implementação futura |
| M0003-R3 | Criptografia integral, retention e backup não decididos | Média | Alto | ADR-CAPRI-016 PROPOSED; não implementar política sem decisão do responsável de produto | Produto/usuário | OPEN — decisão necessária |
| M0003-R4 | Credential Manager possui limite de blob, vínculo à sessão/perfil e campo Persist ainda sem escolha | Média | Médio | Limite 2.560 bytes; sem fallback plaintext; M0004 audita semântica; resolver Persist e testar logoff/login/perfil em M0007 antes da aceitação do adapter | Windows/Provider | OPEN — Persist não decidido |
| M0003-R5 | UI Automation varia conforme accessibility provider da aplicação alvo | Alta | Alto | Worker MTA, snapshots, target fingerprint, postcondition; testes reais em M0013/M0014 | Computer Use | OPEN — validação futura |
| M0003-R6 | Versões de wrapper/SQLite e toolchain ainda não fixadas | Média | Alto | Pin e auditoria de licença/versão efetiva em M0004 | Engenharia | OPEN — dependência de M0004 |
| M0003-R7 | OCR pode reconhecer texto/alvo incorretamente ou expor conteúdo de tela | Média | Alto | Fallback somente local, explícito e delimitado; resultado não confiável; sem egress/retenção; approval e revalidação iguais a Computer Use; bloquear ambiguidade/áreas seguras | Segurança/Computer Use | OPEN — testes M0013/M0014 |

## Avaliação M0002

A baseline CAPRI-1.0-RB-0.1 foi aprovada pelo usuário e ratificada por DEC-012. Os limites aprovados estão separados dos detalhes nominais/técnicos ainda abertos. AC-M0002-01..07 estão PASS e a PR #4 foi integrada/verificada em main no commit e401f4e46dfcb754f5b3b8429025d1525c8d2314; o risco de integração documental da M0002 está encerrado. A working tree local continua NOT_VERIFIED. Nenhum risco de implementação é declarado mitigado por ausência de testes; riscos de produto permanecem abertos.

## Avaliação M0003

M0003 está DONE após 7/7 critérios PASS documental, revisão dos três esclarecimentos e merge autorizado da PR #6 no commit 83ad6ad7bd0ab062a4dfc764822f6f8968c48247. A conclusão documental não encerra riscos de implementação. ADR-CAPRI-010..015 registram escolhas técnicas; ADR-CAPRI-016 mantém criptografia adicional, retenção e backup como decisão PROPOSED. A seleção de Credential Manager está aprovada, mas CREDENTIALW.Persist permanece OPEN. OCR está previsto somente como fallback local e não confiável; testes permanecem para M0013/M0014. A compatibilidade runtime de GPUI no Windows 10 22H2 não foi provada e permanece gate M0005. Riscos de implementação permanecem abertos até testes reais.
