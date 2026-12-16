# Modelo de componentes — referência

## Componentes lógicos

| Componente | Responsabilidade | Não deve |
|---|---|---|
| App Shell | ciclo de vida, janela, roteamento e composição GPUI | executar chamadas de rede diretamente |
| Presentation | views, estado de tela, interação e acessibilidade | ser fonte autoritativa de permissão |
| Application Use Cases | coordenar operações e regras de fluxo | conhecer SDK concreto da UI |
| Domain | entidades, invariantes, políticas de domínio | acessar filesystem/rede/GPUI |
| Provider Gateway | contratos para chat/modelos | receber segredo em log |
| Conversation Service | turnos, contexto, streaming, cancelamento | duplicar regra de autorização |
| Tool Registry | descobrir/validar ferramentas | executar sem Policy Engine |
| Policy Engine | validar actor, permission, risk e approval | depender de botão/UI para segurança |
| Skill Manager | catalogar, inspecionar, habilitar/revogar Skills | executar ao importar |
| Agent Orchestrator | tarefas, dependências, limite e estado | delegar privilégios arbitrários |
| External Adapters | browser/MCP/HTTP providers | expor capacidades sem escopo |
| Computer Use Adapter | ler/atuar em UI via APIs controladas | executar ações no modo read-only |
| Persistence | dados, migração, retenção e backup | armazenar segredos em texto puro |
| Observability | logs, auditoria, métricas e diagnósticos | capturar conteúdo sensível por padrão |
| Dev/Ops Panel | estado de runtime e controles internos | contornar serviços/políticas |

## Regras de dependência

- Presentation → Application API.
- Application → Domain + Ports/Traits.
- Infrastructure → implementações dos Ports.
- Domain não depende de Presentation/Infrastructure.
- Policy Engine intercepta antes de qualquer side effect.
- Dev panel consulta os mesmos contratos do produto, não cria caminho paralelo de execução.

## Alocação física

M0003 decide se componentes permanecem em módulos de um crate ou em vários crates. Critérios: compilação independente útil, ownership claro, isolamento de risco, reuso real, ciclo de release e custo de manutenção. Microserviço/IPC não é padrão obrigatório.
