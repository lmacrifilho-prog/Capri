# Registro de riscos vivo — Capri

| ID | Risco | Prob. | Impacto | Mitigação | Estado |
|---|---|---|---|---|---|
| R-001 | Working tree local do usuário não observável | Alta | Alto | Não afirmar estado local | OPEN |
| R-002 | Compatibilidade Windows 10 22H2 não demonstrada | Alta | Alto | Não declarar suporte Win10 | OPEN |
| R-003 | GPUI pré-1.0 e APIs sujeitas a breaking changes | Média | Alto | Pins exatos, lockfile e CI | MITIGATED |
| R-004 | Prompt injection em provider/browser/Skill | Alta | Crítico | Separação instrução/dado e policy futura | OPEN |
| R-005 | Side effect não autorizado | Média | Crítico | Deny-by-default e aprovação backend | OPEN |
| R-006 | Exposição de credenciais/histórico | Média | Crítico | Secret storage, minimização e redaction; auditoria de todas as superfícies de segredo M0007 ainda pendente | OPEN |
| R-007 | Computer Use atua no alvo errado | Média | Crítico | Resolver target, preview, aprovação e pós-condição | OPEN |
| R-008 | Storage/migração perde dados | Média | Alto | Transação, backup/restore e testes | OPEN |
| R-009 | Dependência/licença/supply chain incompatível | Média | Alto | Review, lockfile, audit e SBOM | OPEN |
| R-010 | Distribuição não confiável | Média | Alto | Provenance, hash/assinatura e rollback | OPEN |
| M0006-R1 | Compatibilidade fora do runner gráfico não comprovada | Média | Alto | Limitar conclusão ao Windows 11 ARM64 com app x64 emulado; Win10/x64 nativo pendentes | OPEN |
| M0006-R2 | Evidência de foco não equivale a teclado físico | Média | Médio | Documentar PostMessage e ForegroundActivationGranted=False | OPEN |
| M0006-R3 | DPI físico limitado ao runner de 96 DPI | Média | Médio | Escala 1,5× coberta apenas por teste simulado | OPEN |
| M0006-R4 | CI pós-merge precisava confirmação | Média | Alto | Run #12 SUCCESS; risco de integração encerrado | CLOSED |
| M0007-R1 | Identidade de tag Ollama mutável | Média | Alto | DEC-013; digest SHA-256 ligado a descriptor/perfil/evidência e revalidação antes/depois de /api/show; CI #50186653669 passou | MITIGATED |
| M0007-R2 | Política de persistência Credential Manager em aberto | Alta | Alto | Exigir Session/Local/Enterprise explicitamente; não habilitar provider autenticado sem decisão | OPEN |
| M0007-R3 | Ciclo integrado completo de UI ainda não demonstrado | Média | Alto | SQLite v4, storage/ACL e Application testados; automatizar create/edit/test/list/disable/delete via runtime/GPUI | OPEN — AC-02 |
| M0007-R4 | Adapter Ollama e contract tests passaram; auditoria de superfícies de segredo pendente | Média | Alto | CI #50186653669 passou discovery/HTTP/timeout/cancelamento read/digest/capabilities; auditar logs/export/config/backup/dumps | PARTIALLY MITIGATED — AC-03 OPEN |
| M0007-R5 | Connect/write síncronos não são canceláveis no meio da chamada | Média | Alto | Cancelamento cooperativo antes de I/O e durante leitura; connect/write limitados por deadline e documentados | MITIGATED WITH LIMITATION |
| M0007-R6 | Tag Ollama pode mudar durante inspeção de metadados | Média | Alto | Digest SHA-256; inventário relido após show e conexão revalida antes/depois; CI Windows #50186653669 passou | MITIGATED |

M0007 permanece IN_PROGRESS com 4/6 critérios PASS; AC-02 e AC-03 seguem NOT_VERIFIED. Riscos residuais de segurança, política de credenciais e interação gráfica continuam explícitos.


**Atualização M0007 — 2026-12-17:** Run #50189107851 SUCCESS (2/2 jobs) no HEAD documental `cace08986da3bfc2fbf587206e5109c99766b4d7`. A captura da tela Provedores mostra estado vazio e não fecha AC-02. Auditoria de superfícies de credencial e decisão CREDENTIALW.Persist seguem pendentes para AC-03. Evidência: `07_STATE/EVIDENCE/M0007/CI-RUN-50189107851-2026-12-17.md`.
