# Registro de riscos vivo — encerramento M0005 / preparação M0006

| ID | Risco | Prob. | Impacto | Mitigação | Dono | Estado |
|---|---|---|---|---|---|---|
| R-001 | Working tree local não observável | Alta | Alto | Manter NOT_VERIFIED; obter fotografia local antes de qualquer mudança local | Engenharia/usuário | OPEN |
| R-002 | Windows 10 22H2 sem suporte regular geral para edições abrangidas | Alta | Alto | Documentar ESU/LTSC e política de release | Produto | OPEN |
| R-003 | GPUI pré-1.0 com breaking changes | Alta | Alto | Pins exatos, lockfile, CI e testes | Arquitetura | MITIGATED |
| R-004 | Prompt injection via provider/browser/Skill | Alta | Crítico | Separação instrução/dado, tool policy e testes | Segurança | OPEN |
| R-005 | Side effect não autorizado | Média | Crítico | Deny-by-default e aprovação backend | Segurança | OPEN |
| R-006 | Exposição de credenciais/histórico | Média | Crítico | Secret storage, minimização e masking | Segurança | OPEN |
| R-007 | Computer Use atua no alvo errado | Média | Crítico | Resolver target, preview, aprovação e pós-condição | Computer Use | OPEN |
| R-008 | Storage/migração perde dados | Média | Alto | Transação, backup/restore e testes | Dados | OPEN |
| R-009 | Dependência/licença/supply chain incompatível | Média | Alto | Review, lockfile, audit e SBOM | Engenharia | OPEN |
| R-010 | Distribuição não confiável ou bloqueada | Média | Alto | Provenance, hash/assinatura e rollback | Release | OPEN |
| M0005-R1 | Captura visual válida da janela Capri ausente | Média | Alto | HWND verificado + PrintWindow e inspeção PNG no run #56; PNG versionado | Engenharia | CLOSED |
| M0005-R2 | GPUI 0.3.0 pré-1.0 pode divergir | Média | Alto | Pins, Cargo.lock v4 e CI --locked aprovadas; manter monitoramento de upgrade | Engenharia | MITIGATED |
| M0005-R3 | Windows 11 ARM64 não é hardware x64 nativo; Windows 10 22H2 não testado neste gate | Média | Alto | Não generalizar compatibilidade; executar matriz específica antes de declaração de suporte | Engenharia | OPEN — limitação registrada; não invalida AC-M0005-01 no ambiente efetivamente testado |
| M0005-R4 | Evidência incompleta para AC-M0005 | Média | Alto | AC-01..06 PASS; logs #56 e PNG versionado em 07_STATE/EVIDENCE/M0005 | Engenharia | CLOSED |

M0005 está DONE (6/6 PASS). M0005-R1 e R4 foram fechados pela execução #56 e evidência permanente versionada. R3 continua residual, limitado a cobertura de plataforma não executada; nenhuma alegação de compatibilidade Win10 22H2 ou hardware x64 nativo foi feita. Os riscos herdados R-001 a R-010 permanecem no escopo global e devem ser tratados pelas missões correspondentes.

## Riscos específicos da M0006

| ID | Risco | Prob. | Impacto | Mitigação | Dono | Estado |
|---|---|---|---|---|---|---|
| M0006-R1 | API de navegação, foco ou composição GPUI 0.3.0 pode divergir das premissas do shell | Média | Alto | Compilar no workspace pinado, cobrir com testes e concentrar detalhes GPUI em Desktop/Presentation | Engenharia | OPEN |
| M0006-R2 | Evidência visual/teclado pode cobrir somente Windows 11 ARM64 com binário x64 emulado | Alta | Alto | Identificar SO/build/arquitetura/escala em cada evidência; manter Win10 22H2 e hardware x64 nativo como NOT_VERIFIED até teste real | Engenharia | OPEN |


## Atualização M0006 — 2026-12-15

- HEAD 12b1ade: erros de formatação e Clippy intermediários foram corrigidos; validação final ainda em andamento.
- Push #74 / 49625149127 e PR #75 / 49625164492 estavam IN_PROGRESS na última observação.
- Captura real M0006, navegação visível, resize e DPI ainda não foram confirmados; M0006-R1 e M0006-R2 permanecem OPEN.
- Host gráfico Windows 11 Enterprise ARM64 executa o binário x64 em emulação; cobertura Win10 22H2 e Windows x64 nativo permanece NOT_VERIFIED.
