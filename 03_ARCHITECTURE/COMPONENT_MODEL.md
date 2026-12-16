# Modelo de componentes — referência M0003

## Componentes lógicos

| Componente | Responsabilidade | Não deve |
|---|---|---|
| App Shell | lifecycle, janela, roteamento e composição GPUI | executar rede/DB/COM diretamente |
| Presentation | views, view models, foco, acessibilidade e interação | ser fonte autoritativa de permissão |
| Application Use Cases | coordenar fluxos, validação, cancelamento e repositories | conhecer SDK concreto de UI/infra |
| Domain | entidades, invariantes e state machines | acessar GPUI, filesystem, rede, SQLite ou Windows |
| Provider Gateway | contract de chat/capabilities/streaming | conhecer secret em texto/log |
| Conversation Service | turnos, contexto, streaming e persistência | duplicar policy |
| Tool Registry | catálogo, versão, origem e schemas | executar por conta própria |
| Policy Engine | actor, capability, data scope, risk e approval | depender de botão/UI |
| Effect Dispatcher | único caminho para efeitos externos | aceitar operação sem recheck |
| Skill Manager | importar inativo, inspecionar, aprovar e revogar | executar script ao importar |
| Agent Orchestrator | DAG, budgets, estado e delegação | ampliar capability do agente pai |
| External Adapters | provider, HTTP, browser/MCP e tools | expor acesso geral sem scope |
| Computer Use Adapter | Observe/Assisted Action via API Windows | mutar no modo read-only |
| Persistence | SQLite, anexos, migrations e recovery | guardar secrets em texto puro |
| SecretStore Adapter | Credential Manager por usuário | exportar ou logar credential blob |
| Observability | logs, audit e diagnósticos sanitizados | capturar conteúdo sensível por padrão |
| Dev/Ops Panel | mostrar runtime real via Application queries | criar caminho paralelo de execução |

## Crates e direção

Estrutura física de referência:
- apps/capri-desktop
- crates/capri-domain
- crates/capri-application
- crates/capri-infrastructure

Dependências permitidas:
- capri-application → capri-domain
- capri-infrastructure → capri-application + capri-domain
- capri-desktop → capri-application + capri-infrastructure + GPUI
- capri-domain → nenhuma crate interna Capri

A aplicação é um modular monolith em um processo; as crates são fronteiras de compilação, não serviços separados. Adapters distintos permanecem módulos em capri-infrastructure até haver motivo verificável para separar.

## Ownership dos contratos

Ports ficam em capri-application; invariantes e value objects ficam em capri-domain; implementações de ports ficam em capri-infrastructure. A composition root do desktop instancia adapters e injeta traits no Application Core. Views só recebem commands/queries e modelos de apresentação.

## Regras

- Proibido importar GPUI em Domain/Application.
- Proibido importar SQLite/Windows SDK/HTTP client em Domain.
- Proibido chamar Infrastructure diretamente de uma view.
- Proibida dependência circular entre crates.
- Toda operação externa passa pelo Policy Engine e Effect Dispatcher.
- Testes de arquitetura em M0005 devem falhar se os limites de dependência forem violados.

A matriz completa de domínios e FR/NFR está em REFERENCE_ARCHITECTURE_1_0.md.
