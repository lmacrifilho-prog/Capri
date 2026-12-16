# Princípios arquiteturais

## Princípios obrigatórios

1. **Core independente de UI:** regra de negócio testável sem abrir GPUI.
2. **Dependências direcionais:** UI chama casos de uso; casos de uso dependem de contratos; adaptadores implementam contratos; domínio não conhece SDK concreto.
3. **Contratos explícitos:** APIs, schemas, erros, permissões, versionamento e invariantes escritos antes de integração.
4. **Política central autoritativa:** UI pode apresentar aprovação, mas backend valida novamente antes da ação.
5. **Async sem travar UI:** rede, disco, parsing e processos longos fora do ciclo de renderização.
6. **Cancelamento realista:** cancellation token propagado até adaptadores que o suportem; estados parciais persistidos com clareza.
7. **Falha isolada:** falha de provider, tool ou agente não corrompe conversa ou estado global.
8. **Observabilidade segura:** eventos com correlation ID, métricas e logs sanitizados.
9. **Configuração explícita:** nenhum comportamento sensível depende de defaults permissivos ocultos.
10. **Compatibilidade verificável:** API do SO e frameworks testados nos alvos reais.
11. **Segurança por fronteiras:** todo input vindo de modelo, provider, browser, MCP ou Skill é não confiável.
12. **Evolução incremental:** módulos e crates só são separados quando contratos/ownership justificam; não microserviços por estética.

## Direção arquitetural de referência

GPUI apresenta shell e views. Um application layer conduz casos de uso. Domain define entidades e regras sem dependência de UI/rede. Infrastructure implementa providers, storage, Windows APIs, ferramentas e integrações. A fronteira de segurança intercepta toda operação que tenha efeito externo.

A decomposição exata em crates/módulos só será aprovada em M0003 após M0001 e M0002. Não presumir nomes de crates nem criar arquitetura em paralelo à estrutura existente.

## Regras de decisão

Para cada decisão significativa: contexto, drivers, opções (incluindo não fazer), trade-offs, impacto em manutenção/segurança/testes/Windows, decisão, status e data. Reavaliar quando premissas mudarem.
