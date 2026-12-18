# Registro de riscos vivo — Capri

| ID | Risco | Prob. | Impacto | Mitigação | Estado |
|---|---|---|---|---|---|
| R-001 | Working tree local do usuário não observável | Alta | Alto | Não afirmar estado local | OPEN |
| R-002 | Compatibilidade Windows 10 22H2 não demonstrada | Alta | Alto | Não declarar suporte Win10 | OPEN |
| R-003 | GPUI pré-1.0 e APIs sujeitas a breaking changes | Média | Alto | Pins exatos, lockfile e CI | MITIGATED |
| R-004 | Prompt injection em provider/browser/Skill | Alta | Crítico | Separação instrução/dado e policy futura | OPEN |
| R-005 | Side effect não autorizado | Média | Crítico | Deny-by-default e aprovação backend | OPEN |
| R-006 | Exposição de credenciais/histórico | Média | Crítico | AC-M0007-03 mitigado no escopo do aplicativo; CI #423/#425. Risco de logging interno de dependências, logs do SO, ferramentas externas e dumps permanece fora da auditoria de M0007 | OPEN — risco residual amplo |
| R-007 | Computer Use atua no alvo errado | Média | Crítico | Resolver target, preview, aprovação e pós-condição | OPEN |
| R-008 | Storage/migração perde dados | Média | Alto | Transação, backup/restore e testes | OPEN |
| R-009 | Dependência/licença/supply chain incompatível | Média | Alto | Review, lockfile, audit e SBOM | OPEN |
| R-010 | Distribuição não confiável | Média | Alto | Provenance, hash/assinatura e rollback | OPEN |
| M0006-R1 | Compatibilidade fora do runner gráfico não comprovada | Média | Alto | Limitar conclusão ao Windows 11 ARM64 com app x64 emulado; Win10/x64 nativo pendentes | OPEN |
| M0006-R2 | Evidência de foco não equivale a teclado físico | Média | Médio | Documentar PostMessage e ForegroundActivationGranted=False | OPEN |
| M0006-R3 | DPI físico limitado ao runner de 96 DPI | Média | Médio | Escala 1,5× coberta apenas por teste simulado | OPEN |
| M0006-R4 | CI pós-merge precisava confirmação | Média | Alto | Run #12 SUCCESS; risco de integração encerrado | CLOSED |
| M0007-R1 | Identidade de tag Ollama mutável | Média | Alto | DEC-013; digest SHA-256 ligado a descriptor/perfil/evidência e revalidação antes/depois de /api/show; CI #50186653669 passou | MITIGATED |
| M0007-R2 | Política de persistência Credential Manager | Média | Alto | DEC-014 aprova LocalMachine; fábrica explícita e round-trip por segunda instância passaram nas CI #423/#425. Providers autenticados continuam desabilitados até integração específica | MITIGATED |
| M0007-R3 | Ciclo integrado de UI | Média | Alto | Teste GPUI/runtime/SQLite cobre create/test/edit/retest/disable/delete e reabertura; passou Windows x64 e Win11 nas CI #423/#425 | MITIGATED — AC-02 PASS |
| M0007-R4 | Exposição de credencial em logs/export/config | Média | Alto | Auditoria estática 13 arquivos, teste Credential Manager LocalMachine/SQLite/Debug/DTO e rejeição de endpoint com path passaram nas CI #423/#425. Dependências/SO/dumps externos permanecem fora do escopo do AC | MITIGATED — AC-03 PASS |
| M0007-R5 | Cancelamento de connect/write síncronos não é imediato | Média | Alto | Background executor mantém UI responsiva; deadlines limitam chamadas síncronas; cancelamento cooperativo antes do I/O/durante leitura; OutcomeUnknown evita evidência tardia; DEC-015 aceita o limite para M0007/1.0; transporte totalmente cancelável fica para missão futura | ACCEPTED WITH RESIDUAL RISK — DEC-015 |
| M0007-R6 | Tag Ollama pode mudar durante inspeção de metadados | Média | Alto | Digest SHA-256; inventário relido após show e conexão revalida antes/depois; CI Windows #50186653669 passou | MITIGATED |
| M0008-R1 | Implementação/validação da política de exclusão e persistência local | Média | Alto | DEC-017; exclusão com confirmação por título, FK cascade, secure_delete de melhor esforço, bloqueio de streaming; testes positivo, negativo, rollback, reabertura e CI final | IMPLEMENTED — CI PENDING |
| M0008-R2 | Provider Ollama real do usuário não testado | Média | Médio | Testes usam servidor loopback simulado; exigir smoke controlado com instalação real e perfil Ready antes da validação de release | OPEN |
| M0008-R3 | Contexto inclui todo histórico concluído da conversa selecionada | Média | Médio | Isolamento por conversa/status implementado; não há limite por tokens/truncamento. Monitorar falha por janela de contexto e planejar orçamento explícito sem inventar corte | OPEN |
| M0008-R4 | Fluxo de envio não foi exercitado manualmente na UI e screenshot não captura Conversas | Média | Médio | Teste E2E cobre Application/adapter/SQLite e GPUI testa árvore da rota; falta teste manual/automatizado do composer com GUI real | OPEN |
| M0008-R5 | Falha de armazenamento em exclusão não pode remover parcialmente o histórico | Média | Alto | Teste de falha injetada após o DELETE verifica rollback da transação/cascade e preservação após reopen; UI executa I/O no background_executor. Não foi medido SLA/latência quantitativa nem simulado disk-full/power-loss; manter esses cenários como validação pré-release | MITIGATED — LIMITATIONS DOCUMENTED |
| M0008-R6 | Histórico SQLite sem criptografia adicional própria | Média | Alto | DEC-017 aceita ACL protegida como controle da Capri 1.0; documentar que SYSTEM/administradores e cópias de disco/backup não estão protegidos por criptografia própria; BitLocker opcional do usuário | ACCEPTED WITH RESIDUAL RISK — DEC-017 |

M0007 está DONE com 6/6 critérios PASS; CI #423 e #425 concluídas com 2/2 jobs SUCCESS; M0007-R5 foi aceito com risco residual pela DEC-015. Connect/write permanecem síncronos e deadline-bounded. Providers autenticados continuam desabilitados até integração específica; R-006 amplo permanece OPEN para dependências, SO e ferramentas externas.
