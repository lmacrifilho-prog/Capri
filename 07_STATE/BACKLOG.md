# Backlog controlado

Este arquivo recebe melhorias descobertas fora da missão ativa. Não é autorização para execução imediata. Itens que afetam a baseline são ligados ao registro 02_PRODUCT/OPEN_PRODUCT_DECISIONS.md.

| ID | Item | Origem | Valor | Risco/dependência | Prioridade | Estado |
|---|---|---|---|---|---|---|
| B-001 | Provider inicial da Capri 1.0 | M0002 / PD-M0002-01 / DEC-013 | Alto | Contrato local, identidade e capabilities por candidato; M0007 | Decision resolved | APPROVED — Ollama local; modelos dinâmicos descobertos e verificados por perfil; nenhum modelo global fixo |
| B-002 | Fixar wrapper/versão SQLite e decidir criptografia adicional, retenção, backup e exclusão | M0002 / PD-M0002-02; ADR-CAPRI-012; DEC-017 | Alto | privacidade/perda de dados; M0004/M0008 | Must decision | POLICY APPROVED — SQLite 0.44.0; sem criptografia adicional, sem retenção temporal/backup recorrente; exclusão explícita por conversa com secure_delete de melhor esforço; cópias externas fora do alcance. Implementação e testes em andamento na M0008 AC-07 |
| B-003 | Escolher catálogo inicial de tools nativas e side effects | M0002 / PD-M0002-03 | Alto | permissões/risco; M0009 | Must decision | OPEN — catálogo pendente |
| B-004 | Decidir execução de scripts em Skills | M0002 / PD-M0002-04 | Alto | sandbox/supply chain; M0010 | Must decision | OPEN — proposta restritiva aguardando aprovação |
| B-005 | Confirmar subset browser/MCP, Computer Use, voz/avatar, instalação/update, Windows, ARM64, export/import e telemetria | M0002 / PD-M0002-05..13 | Alto | segurança/custo/privacidade/suporte e impacto na DAG | Must decisions por tema | OPEN — ver OPEN_PRODUCT_DECISIONS.md |
| B-006 | Definir escopo de persistência do Windows Credential Manager para credenciais de provider | ADR-CAPRI-013 / M0007 / DEC-014 | Alto | SESSION vs LOCAL_MACHINE vs ENTERPRISE, roaming/perfil e expectativa de retenção | Must decision | RESOLVED — DEC-014 aprova LocalMachine; providers autenticados permanecem desabilitados até integração específica e validação |
| B-007 | Trocar o modelo ativo/carregado após a inicialização sem reiniciar a Capri | Solicitação explícita do usuário; fronteira M0007/M0008 | Alto | Ciclo de vida de requests, streaming/cancelamento, estado da conversa e seleção explícita do par provider/model; escopo 1.0 ainda não classificado | Product decision / M0008 | OPEN — M0008 deve definir o contrato para troca explícita e impedir hot-swap durante requisição ativa; mudança de Must/escopo exige decisão/CR. |

## Regras

Todo item precisa de motivo, impacto, dependência e critério de inclusão. Itens não entram em missão ativa sem priorização e aprovação quando alterarem baseline. Backlog não substitui aprovação de CR/ADR.
