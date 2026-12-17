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
| M0007-R1 | Provider/model nominal de 1.0 e capabilities ainda não aprovados | Alta | Alto | Manter catálogo vazio; resolver PD-M0002-01 antes de declarar suporte | OPEN |
| M0007-R2 | Escopo de persistência do Credential Manager em aberto | Alta | Alto | Exigir Session/Local/Enterprise explicitamente; não ativar cofre global sem decisão | OPEN |
| M0007-R3 | Adapter SQLite de perfis implementado, mas ainda sem composição no runtime, caminho/ACL comprovados ou UI CRUD/lifecycle | Média | Alto | Compor com LocalAppData privado/ACL; integrar serviços e tela Provedores; manter perfil não ativável até teste verificado | OPEN |
| M0007-R4 | Testes de provider ainda usam fakes e não validam API real; Credential Manager tem round-trip sintético Session na CI; logs/export/config sem auditoria ponta a ponta | Alta | Alto | Run #166 passou 64 testes e confirmou redaction Debug de endpoint/perfil; implementar adapter HTTP/contract tests, auditar logs/config/export/backups/dumps e validar Persist antes da produção | OPEN |
| M0007-R5 | Teste de rede síncrono pode bloquear render GPUI | Média | Alto | Separar validação local de I/O e aprovar runtime/concorrência antes da integração | OPEN |

M0006: seis critérios possuem evidência PASS versionada e integração confirmada. Riscos de plataforma/método continuam abertos como limitações residuais. M0007 permanece em andamento, sem AC promovido a PASS.
