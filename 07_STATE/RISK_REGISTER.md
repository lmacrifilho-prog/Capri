# Registro de riscos vivo — Capri / M0006

| ID | Risco | Prob. | Impacto | Mitigação | Estado |
|---|---|---|---|---|---|
| R-001 | Working tree local do usuário não observável | Alta | Alto | Não afirmar estado local; preservar alterações e solicitar snapshot apenas se necessário | OPEN |
| R-002 | Compatibilidade Windows 10 22H2 não demonstrada | Alta | Alto | Não declarar suporte sem alvo e edição identificados | OPEN |
| R-003 | GPUI pré-1.0 e APIs sujeitas a breaking changes | Média | Alto | Pins exatos, lockfile e CI no Windows | MITIGATED |
| R-004 | Prompt injection em provider/browser/Skill | Alta | Crítico | Separação instrução/dado e policy nas missões futuras | OPEN |
| R-005 | Side effect não autorizado | Média | Crítico | Deny-by-default e aprovação no backend | OPEN |
| R-006 | Exposição de credenciais/histórico | Média | Crítico | Secret storage, minimização e masking | OPEN |
| R-007 | Computer Use atua no alvo errado | Média | Crítico | Resolver target, preview, aprovação e pós-condição | OPEN |
| R-008 | Storage/migração perde dados | Média | Alto | Transação, backup/restore e testes | OPEN |
| R-009 | Dependência/licença/supply chain incompatível | Média | Alto | Review, lockfile, audit e SBOM | OPEN |
| R-010 | Distribuição não confiável | Média | Alto | Provenance, hash/assinatura e rollback | OPEN |
| M0006-R1 | API GPUI diverge da expectativa | Média | Alto | Build e testes reais no Windows; runs #139/#140 pendentes | OPEN |
| M0006-R2 | CI não conclui ou falha em novos testes | Média | Alto | Acompanhar logs do HEAD exato; corrigir, não contornar | OPEN |
| M0006-R3 | Capturas/resize/DPI ainda sem prova observada | Média | Alto | Smoke ampliado; inspecionar PNGs e métricas do run #140 | OPEN |
| M0006-R4 | Windows 11 gráfico é ARM64 com binário x64 emulado | Alta | Médio | Delimitar conclusão ao ambiente efetivo | OPEN |
| M0006-R5 | Windows 10 22H2 não testado | Alta | Alto | Não declarar suporte Win10 com base no runner Windows 11 | OPEN |
| M0006-R6 | Envio de mensagens ao HWND não equivale a teclado físico/leitor de tela | Média | Médio | Registrar limite e solicitar validação assistiva/teclado físico dedicada | OPEN |

M0006: 0/6 AC PASS; seis NOT_VERIFIED. O smoke cobre geometria e mensagens Win32, mas nenhuma captura foi inspecionada nesta atualização.
