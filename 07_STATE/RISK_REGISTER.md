# Registro de riscos vivo — Capri

| ID | Risco | Prob. | Impacto | Mitigação | Estado |
|---|---|---|---|---|---|
| R-001 | Working tree local do usuário não observável | Alta | Alto | Não afirmar estado local | OPEN |
| R-002 | Compatibilidade Windows 10 22H2 não demonstrada | Alta | Alto | Não declarar suporte Win10 | OPEN |
| R-003 | GPUI pré-1.0 e APIs sujeitas a breaking changes | Média | Alto | Pins exatos, lockfile e CI | MITIGATED |
| R-004 | Prompt injection em provider/browser/Skill | Alta | Crítico | Separação instrução/dado e policy futura | OPEN |
| R-005 | Side effect não autorizado | Média | Crítico | Deny-by-default e aprovação backend | OPEN |
| R-006 | Exposição de credenciais/histórico | Média | Crítico | AC-M0007-03 mitigado no escopo do aplicativo: varredura/logs/export, SQLite, Debug/DTO e Credential Manager passaram na CI #423. Dependências, logs do SO, ferramentas externas e dumps permanecem fora da auditoria | OPEN — risco residual amplo |
| R-007 | Computer Use atua no alvo errado | Média | Crítico | Resolver target, preview, aprovação e pós-condição | OPEN |
| R-008 | Storage/migração perde dados | Média | Alto | Transação, backup/restore e testes | OPEN |
| R-009 | Dependência/licença/supply chain incompatível | Média | Alto | Review, lockfile, audit e SBOM | OPEN |
| R-010 | Distribuição não confiável | Média | Alto | Provenance, hash/assinatura e rollback | OPEN |
| M0006-R1 | Compatibilidade fora do runner gráfico não comprovada | Média | Alto | Limitar conclusão ao Windows 11 ARM64 com app x64 emulado; Win10/x64 nativo pendentes | OPEN |
| M0006-R2 | Evidência de foco não equivale a teclado físico | Média | Médio | Documentar PostMessage e ForegroundActivationGranted=False | OPEN |
| M0006-R3 | DPI físico limitado ao runner de 96 DPI | Média | Médio | Escala 1,5× coberta apenas por teste simulado | OPEN |
| M0006-R4 | CI pós-merge precisava confirmação | Média | Alto | Run #12 SUCCESS; risco de integração encerrado | CLOSED |
| M0007-R1 | Identidade de tag Ollama mutável | Média | Alto | DEC-013; digest SHA-256 ligado a descriptor/perfil/evidência e revalidação antes/depois de /api/show; CI #50186653669 passou | MITIGATED |
| M0007-R2 | Política de persistência Credential Manager | Média | Alto | DEC-014 aprova LocalMachine; fábrica explícita e teste de segunda instância passaram nos dois runners da CI #423. Providers autenticados continuam desabilitados até integração específica | MITIGATED |
| M0007-R3 | Ciclo integrado de UI | Média | Alto | Teste GPUI/runtime/SQLite cobre create/test/edit/retest/disable/delete e reabertura; passou Windows x64 e Win11 na CI #423 | MITIGATED — AC-02 PASS |
| M0007-R4 | Exposição de credencial em logs/export/config | Média | Alto | Auditoria estática 13 arquivos, teste Credential Manager LocalMachine/SQLite/Debug/DTO e rejeição de endpoint com path passaram na CI #423. Dependências/SO/dumps externos permanecem fora do escopo do AC | MITIGATED — AC-03 PASS |
| M0007-R5 | Connect/write síncronos não são canceláveis no meio da chamada | Média | Alto | Cancelamento cooperativo antes de I/O e durante leitura; connect/write limitados por deadline e documentados | MITIGATED WITH LIMITATION |
| M0007-R6 | Tag Ollama pode mudar durante inspeção de metadados | Média | Alto | Digest SHA-256; inventário relido após show e conexão revalida antes/depois; CI Windows #50186653669 passou | MITIGATED |

M0007 tem 6/6 critérios PASS após a CI #423. AC-02 e AC-03 estão mitigadas. A missão permanece IN_PROGRESS devido à limitação M0007-R5 e gates residuais do Definition of Done. Providers autenticados continuam desabilitados até integração específica; R-006 amplo permanece OPEN para dependências, SO e ferramentas externas.
