# Estratégia de testes

## Pirâmide

- Unit tests: regras de domínio, validação, transições, parsing e policy.
- Component/integration tests: storage, provider adapters, tool dispatcher, Skills e orchestrator.
- UI tests: fluxos GPUI, estados vazios/erro/cancelamento, foco e acessibilidade.
- System tests: aplicativo completo, integração Windows e fluxos end-to-end.
- Security tests: permission bypass, injection, secret leakage, path traversal, replay, invalid schemas e sandbox escape quando aplicável.
- Manual exploratory: UX, instalação, Computer Use e comportamento em OS real.

## Obrigatórios por feature

Para cada requisito Must definir: happy path, validação negativa, limite, falha de dependência, cancelamento/timeout e regressão. Não é necessário duplicar cada caso em todos os níveis; justificar a camada escolhida.

## Determinismo

Testes de unidade não dependem de rede real. Providers fakes são usados para cenários determinísticos; integração real é separada, opt-in e usa credenciais fora do repositório. Fixtures não devem conter dados privados.

## Relatório

Ambiente, commit, toolchain, comando exato, resultado, duração se relevante, teste ignorado e motivo. Uma execução parcial deve ser rotulada como parcial.

## Cobertura

Cobertura é indicador, não critério suficiente. Priorizar comportamento, branches de decisão e riscos críticos. Não perseguir percentuais sem relação com requisitos.
