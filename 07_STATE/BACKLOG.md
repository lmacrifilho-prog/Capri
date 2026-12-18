# Backlog controlado

Este arquivo recebe melhorias descobertas fora da missão ativa. Não é autorização para execução imediata. Itens que afetam a baseline são ligados ao registro 02_PRODUCT/OPEN_PRODUCT_DECISIONS.md.

| ID | Item | Origem | Valor | Risco/dependência | Prioridade | Estado |
|---|---|---|---|---|---|---|
| B-001 | Provider inicial da Capri 1.0 | M0002 / PD-M0002-01 / DEC-013 | Alto | Contrato local, identidade e capabilities por candidato; M0007 | Decision resolved | APPROVED — Ollama local; modelos dinâmicos descobertos e verificados por perfil; nenhum modelo global fixo |
| B-002 | Fixar wrapper/versão SQLite e decidir criptografia adicional, retenção, backup e exclusão | M0002 / PD-M0002-02; ADR-CAPRI-012; DEC-017 | Alto | privacidade/perda de dados; M0004/M0008 | Must decision | IMPLEMENTED — política aprovada e implementação/testes adicionados na M0008; CI final pendente para promoção de AC-07. Criptografia adicional permanece fora do escopo 1.0 com risco residual aceito por DEC-017. |
| B-003 | Escolher catálogo inicial de tools nativas e side effects | M0002 / PD-M0002-03 | Alto | permissões/risco; M0009 | Must decision | OPEN — catálogo pendente |
| B-004 | Decidir execução de scripts em Skills | M0002 / PD-M0002-04 | Alto | sandbox/supply chain; M0010 | Must decision | OPEN — proposta restritiva aguardando aprovação |
| B-005 | Confirmar subset browser/MCP, Computer Use, voz/avatar, instalação/update, Windows, ARM64, export/import e telemetria | M0002 / PD-M0002-05..13 | Alto | segurança/custo/privacidade/suporte e impacto na DAG | Must decisions por tema | OPEN — ver OPEN_PRODUCT_DECISIONS.md |
| B-006 | Definir escopo de persistência do Windows Credential Manager para credenciais de provider | ADR-CAPRI-013 / M0007 / DEC-014 | Alto | SESSION vs LOCAL_MACHINE vs ENTERPRISE, roaming/perfil e expectativa de retenção | Must decision | RESOLVED — DEC-014 aprova LocalMachine; providers autenticados permanecem desabilitados até integração específica e validação |
| B-007 | Trocar o modelo ativo/carregado após a inicialização sem reiniciar a Capri | DEC-013; DEC-018; M0008 | Médio | Ciclo de vida de requests, streaming/cancelamento, estado da conversa e seleção explícita do par provider/model | RESOLVED — DEC-018 | Usuário seleciona perfil Ollama Ready após startup sem reiniciar Capri; seleção é recusada durante geração e vale para a próxima mensagem. O modelo da requisição ativa permanece fixo. Unload/hot-swap e controle de memória do Ollama não fazem parte da 1.0. |

## Regras

Todo item precisa de motivo, impacto, dependência e critério de inclusão. Itens não entram em missão ativa sem priorização e aprovação quando alterarem baseline. Backlog não substitui aprovação de CR/ADR.
