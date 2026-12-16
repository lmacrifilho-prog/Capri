# Glossário controlado

| Termo | Definição |
|---|---|
| Agent | Unidade de raciocínio/execução com objetivo, contexto e conjunto limitado de capacidades |
| Tool | Função invocável por contrato validado e política explícita |
| Skill | Pacote declarativo que descreve conhecimento/procedimento e, quando aprovado, pode referenciar capacidades |
| Provider | Integração com serviço/modelo que recebe requisições e retorna respostas |
| Model | Modelo específico selecionado dentro de um provider |
| Context | Conjunto de mensagens, instruções e dados selecionados para uma operação |
| Task | Trabalho rastreável, potencialmente composto por subtarefas |
| Orchestrator | Componente que coordena execução, dependências, limites e estado de agentes/tarefas |
| Computer Use | Capacidade de observar ou interagir com interfaces desktop |
| Read-only | Modo que não altera estado externo nem envia comandos de mutação |
| Approval | Decisão explícita do usuário sobre uma operação identificada |
| Policy Engine | Componente autoritativo que avalia identidade, permissão, risco e contexto antes da execução |
| Audit Event | Registro de evento relevante com dados sanitizados e correlação |
| GPUI | Framework de UI em Rust usado na aplicação desktop |
| IPC | Comunicação entre processos, se a arquitetura vier a exigir separação de processo |
| ADR | Architecture Decision Record, registro de decisão arquitetural |
| DoD | Definition of Done, critérios de conclusão |
| Gate | Condição de saída de uma fase |
