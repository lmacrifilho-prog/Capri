# Registro de riscos vivo — Capri

| ID | Risco | Prob. | Impacto | Mitigação | Estado |
|---|---|---|---|---|---|
| R-001 | Working tree local do usuário não observável | Alta | Alto | Não afirmar estado local | OPEN |
| R-002 | Compatibilidade Windows 10 22H2 não demonstrada | Alta | Alto | Não declarar suporte Win10 | OPEN |
| R-003 | GPUI pré-1.0 e APIs sujeitas a breaking changes | Média | Alto | Pins exatos, lockfile e CI | MITIGATED |
| R-004 | Prompt injection em provider/browser/Skill | Alta | Crítico | Separação instrução/dado e policy futura | OPEN |
| R-005 | Side effect não autorizado | Média | Crítico | Deny-by-default e aprovação backend | OPEN |
| R-006 | Exposição de credenciais/histórico | Média | Crítico | Secret storage, minimização, redaction e testes | OPEN |
| R-007 | Computer Use atua no alvo errado | Média | Crítico | Resolver target, preview, aprovação e pós-condição | OPEN |
| R-008 | Storage/migração perde dados | Média | Alto | Transação, backup/restore e testes | OPEN |
| R-009 | Dependência/licença/supply chain incompatível | Média | Alto | Review, lockfile, audit e SBOM | OPEN |
| R-010 | Distribuição não confiável | Média | Alto | Provenance, hash/assinatura e rollback | OPEN |
| M0006-R1 | Compatibilidade fora do runner gráfico não comprovada | Média | Alto | Limitar conclusão ao Windows 11 ARM64 com app x64 emulado; Win10/x64 nativo pendentes | OPEN |
| M0006-R2 | Evidência de foco não equivale a teclado físico | Média | Médio | Documentar PostMessage e ForegroundActivationGranted=False | OPEN |
| M0006-R3 | DPI físico limitado ao runner de 96 DPI | Média | Médio | Escala 1,5× coberta apenas por teste simulado | OPEN |
| M0006-R4 | CI pós-merge precisava confirmação | Média | Alto | Run #12 SUCCESS; risco de integração encerrado | CLOSED |
| M0007-R1 | Identidade de tag mutable e capabilities precisam de verificação por modelo | Média | Alto | DEC-013 aprovada; fixar digest SHA-256, revalidar em descoberta/conexão e manter capabilities sem evidência como Unknown | MITIGATED — CI pendente |
| M0007-R2 | Escopo de persistência do Credential Manager em aberto | Alta | Alto | Exigir Session/Local/Enterprise explicitamente; não ativar cofre global sem decisão | OPEN |
| M0007-R3 | SQLite e lifecycle básico (criar pendente/listar/desativar/remover metadados) já estão compostos, mas edição, evidência persistida e transição Ready ainda faltam | Média | Alto | Manter perfis não ativáveis; implementar edição e persistência de evidência somente com gates de catálogo, segurança e teste | OPEN |
| M0007-R4 | Adapter Ollama local foi adicionado, mas ainda precisa CI completa e contract tests mais amplos; Persist e redaction ponta a ponta seguem abertos | Alta | Alto | Validar discovery/check local em CI e completar timeout/cancelamento durante I/O, classes HTTP, schema, sanitização e auditoria de logs/export/backup/dumps | OPEN |
| M0007-R5 | A UI oferece cancelamento do teste e leitura checa token; connect/write continuam limitados por deadline sem interrupção cooperativa no meio | Média | Alto | Manter limite explícito, provar cancelamento durante read e executar testes Windows; completar connect/write se o transporte suportar cancelamento seguro | OPEN |

M0006: seis critérios possuem evidência PASS versionada e integração confirmada. Riscos de plataforma/método continuam abertos como limitações residuais. M0007 permanece em andamento, sem AC promovido a PASS.


| M0007-R6 | Tag Ollama pode mudar entre listagem e leitura de metadados | Média | Alto | Digest persistido, inventário relido após show e conexão revalida antes/depois de show; falha sem evidência se divergir | MITIGATED — CI pendente |
