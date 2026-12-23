# Backlog controlado

| ID | Item | Origem | Prioridade | Estado |
|---|---|---|---|---|
| B-001 | Provider inicial da Capri 1.0 | M0002 / DEC-013 | Must decision | RESOLVED — Ollama local; descoberta dinâmica e verificação por perfil |
| B-002 | Storage, criptografia, retenção, backup e exclusão | PD-M0002-02 / DEC-017 | Must decision | **RESOLVED** — DEC-017 aprovada; exclusão, cascade, bloqueio Streaming, rollback e confirmação GPUI implementados; AC-07 PASS; CI #505 2/2 SUCCESS. Sem criptografia adicional própria em 1.0, risco residual aceito |
| B-003 | Catálogo inicial de tools nativas | PD-M0002-03 | Must decision | OPEN — M0009 concluiu a fundação do dispatcher; catálogo inicial e autorização de cada tool dependem de definição explícita de escopo |
| B-004 | Execução de scripts em Skills | PD-M0002-04 | Must decision | OPEN — scripts arbitrários não executam por padrão |
| B-005 | Browser/MCP, Computer Use, voz/avatar, instalação/update, Windows, ARM64, export/import e telemetria | PD-M0002-05..13 | Must decisions por tema | OPEN — ver OPEN_PRODUCT_DECISIONS.md |
| B-006 | Persistência Credential Manager | DEC-014 | Must decision | RESOLVED — LocalMachine; não habilita providers autenticados |
| B-007 | Troca explícita de perfil/modelo após startup | DEC-018 | Médio | RESOLVED — usuário escolhe perfil Ready para próxima mensagem; sem hot-swap durante geração |
| B-008 | Broker/modal GPUI de aprovação antes de habilitar a primeira tool sensível | M0009-R6 / FR-009 | Must antes da primeira tool sensível | GATED — sem grants e sem tools sensíveis ativas; backend nega sem port. Implementar interface de ação/alvo/consequência/escopo antes de ativação |
| B-009 | Persistência do catálogo de Skills e seleção/importação de pacotes pela UI | M0010 residual | Should | RESOLVED / PASS — seletor GPUI + leitor restrito + SQLite + ACL privada + restauração inativa; teste integrado diretório→SQLite→reopen→ImportedInactive (executor permanece 0); CI PR #713 2/2 SUCCESS no HEAD a5834c3 |
| B-010 | Eliminar TOCTOU no leitor de pacotes declarativos e limitar enumeração antes de alocar | M0010-R7 | Must para segurança do importador | MITIGAÇÃO IMPLEMENTADA — abertura por handles relativos, no-follow, validação do handle e limite de enumeração. CI #752 revelou falha apenas no fixture de junction; fixture corrigido via PowerShell no commit e133c7b. CI PR #759 pendente |
| B-011 | Confirmar divergência entre visibilidade pública observada e DEC-004 (repositório privado) | DEC-004 / revisão M0010 | Must decision | OPEN — API retornou private=false/visibility=public; não alterar sem autorização humana |

## Regras

Backlog não autoriza execução imediata. Mudança da baseline exige CR/ADR e aprovação humana.