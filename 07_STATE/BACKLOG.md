# Backlog controlado

| ID | Item | Origem | Prioridade | Estado |
|---|---|---|---|---|
| B-001 | Provider inicial da Capri 1.0 | M0002 / DEC-013 | Must decision | RESOLVED — Ollama local; descoberta dinâmica e verificação por perfil |
| B-002 | Storage, criptografia, retenção, backup e exclusão | PD-M0002-02 / DEC-017 | Must decision | **RESOLVED** — DEC-017 aprovada; exclusão, cascade, bloqueio Streaming, rollback e confirmação GPUI implementados; AC-07 PASS; CI #505 2/2 SUCCESS. Sem criptografia adicional própria em 1.0, risco residual aceito |
| B-003 | Catálogo inicial de tools nativas | PD-M0002-03 | Must decision | OPEN — M0009 concluiu a fundação do dispatcher; catálogo inicial e autorização de cada tool dependem de definição explícita de escopo |
| B-004 | Execução de scripts em Skills | PD-M0002-04 | Must decision | OPEN — scripts arbitrários não executam por padrão |
| B-005 | Browser/MCP, Computer Use, voz/avatar, instalação/update, Windows, ARM64, export/import e telemetria | PD-M0002-05..13 | Must decisions por tema | OPEN — M0012: MCP discovery/Streamable HTTP e registro guardado no Dispatcher validados; Browser isolado/proxy implementados em slice, mas FSA browser-process não provado no Evergreen Stable 159; R2/R8 DNS ainda residuais; R5 depende de auditoria integrada e licenças internas; OAuth e execução remota fora do escopo atual |
| B-006 | Persistência Credential Manager | DEC-014 | Must decision | RESOLVED — LocalMachine; não habilita providers autenticados |
| B-007 | Troca explícita de perfil/modelo após startup | DEC-018 | Médio | RESOLVED — usuário escolhe perfil Ready para próxima mensagem; sem hot-swap durante geração |
| B-008 | Broker/modal GPUI de aprovação antes de habilitar a primeira tool sensível | M0009-R6 / FR-009 | Must antes da primeira tool sensível | GATED — sem grants e sem tools sensíveis ativas; backend nega sem port. Implementar interface de ação/alvo/consequência/escopo antes de ativação |
| B-009 | Persistência do catálogo de Skills e seleção/importação de pacotes pela UI | M0010 residual | Should | RESOLVED / PASS — seletor GPUI + leitor restrito + SQLite + ACL privada + restauração inativa; teste integrado diretório→SQLite→reopen→ImportedInactive (executor permanece 0); CI PR #713 2/2 SUCCESS no HEAD a5834c3 |
| B-010 | Eliminar TOCTOU no leitor de pacotes declarativos e limitar enumeração antes de alocar | M0010-R7 | Must para segurança do importador | **RESOLVED / PASS** — traversal por handles, no-follow, validação do handle, limite de enumeração; CI PR #760 2/2 SUCCESS (Windows x64 + Windows 11), reader symlink/reparse/limit tests PASS; evidência CI-RUN-51419749656-2026-12-23.md |
| B-011 | Aplicar privacidade do repositório conforme DEC-004 | DEC-004 / DEC-019 | Must decision | **N/A_APPROVED — DEC-019** — visibilidade pública explicitamente aceita pelo responsável; não é requisito nem bloqueio; nenhuma mudança necessária |
| B-012 | Alinhar limites de ID e serialização JSON entre Domain e catálogo SQLite de Skills | Revisão de código M0010 | Must para persistência coerente | **RESOLVED / PASS** — V1/V2 preservadas; V3 amplia `files_json` para 1 MiB; SHA-256 runtime; testes migração V1→V3, V2→V3, SkillId 96 caracteres e round-trip JSON escapado; CI PR #51429298118 2/2 SUCCESS (Windows x64 + Windows 11); evidência `CI-RUN-51429298118-2026-12-23.md` |
| B-013 | Restaurar integridade do aviso AOM PATENTS vendorizado de rav1e e provar sua entrega nos pacotes binários quando a feature AV1 estiver ativa | M0012-R5 | Must para supply-chain closeout | OPEN — cópia atual contém 14 U+FFFD em sete linhas; comparar/restaurar bytes upstream e validar pacote legal-notices; evidência `R5-RAV1E-PATENT-NOTICE-INTEGRITY-2026-12-30.md` |
| B-014 | Unificar o limite de workers DNS entre MCP e Browser e provar saturação cruzada | M0012-R2/R8 | Must para closeout seguro | OPEN — dois semáforos module-local com capacidade 1 permitem até dois workers simultâneos; exigir um gate `Arc<Semaphore>` compartilhado e teste mixed MCP/Browser com timeout |

## Regras

Backlog não autoriza execução imediata. Mudança da baseline exige CR/ADR e aprovação humana.