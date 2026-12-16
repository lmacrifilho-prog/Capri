# Requisitos de produto e sistema — Capri 1.0

Este catálogo é baseline inicial a detalhar em M0002. IDs são estáveis. Nenhum requisito conta como implementado apenas por estar descrito.

## Requisitos funcionais

| ID | Requisito | Prioridade | Evidência esperada |
|---|---|---|---|
| FR-001 | Iniciar e encerrar a aplicação de forma previsível | Must | testes de ciclo de vida |
| FR-002 | Exibir shell e navegação consistente | Must | teste UI e captura |
| FR-003 | Configurar provedores e modelos suportados | Must | fluxo funcional e teste de validação |
| FR-004 | Manter conversa com mensagens ordenadas | Must | testes de domínio/UI |
| FR-005 | Persistir histórico com política de privacidade | Must | teste de persistência e exclusão |
| FR-006 | Cancelar geração/operação quando aplicável | Must | teste de cancelamento e estado final |
| FR-007 | Expor registry de ferramentas e schemas | Must | teste de registry |
| FR-008 | Validar entrada/saída antes/depois de tool call | Must | testes negativos |
| FR-009 | Aplicar permissões e aprovação por risco | Must | testes de política |
| FR-010 | Registrar eventos operacionais sanitizados | Must | teste de auditoria |
| FR-011 | Instalar/inspecionar Skills sem execução implícita | Must | teste de segurança |
| FR-012 | Executar Skills aprovadas em ambiente limitado | Must/subject to architecture | teste de isolamento |
| FR-013 | Orquestrar agentes e tarefas com limites | Must | teste de concorrência/falha |
| FR-014 | Suportar integração externa aprovada | Must/limited | testes de contrato |
| FR-015 | Permitir Computer Use somente nos modos aprovados | Must | teste de política e UI |
| FR-016 | Mostrar estado e controles no painel próprio | Must | walkthrough e testes |
| FR-017 | Exportar informações diagnósticas sem segredo | Should | teste de sanitização |
| FR-018 | Disponibilizar documentação e release identificável | Must | checklist de release |
| FR-019 | Definir decisão de voz/avatar | Must as decision | ADR e registro de decisão |

## Requisitos não funcionais

| ID | Categoria | Requisito |
|---|---|---|
| NFR-001 | Segurança | Negação por padrão; privilégios mínimos; autorização revalidada no backend |
| NFR-002 | Privacidade | Minimização, retenção definida, exclusão compreensível e masking |
| NFR-003 | Confiabilidade | Falhas de rede/provedor não devem corromper histórico nem travar UI |
| NFR-004 | Responsividade | Operações bloqueantes fora da thread da UI; medir interações críticas |
| NFR-005 | Observabilidade | Estados, erros, correlation IDs e logs sanitizados |
| NFR-006 | Recuperação | Cancelamento e shutdown coerentes; operações interrompidas ficam identificadas |
| NFR-007 | Compatibilidade | Testes reais para Windows 10 22H2 e Windows 11 conforme matriz aprovada |
| NFR-008 | Manutenibilidade | Módulos com contratos, testes e dependências direcionais |
| NFR-009 | Distribuição | Artefatos versionados, verificáveis e instaláveis |
| NFR-010 | Licenças | Dependências e componentes de terceiros compatíveis com distribuição |

## Regras de aceitação

M0002 deve decompor requisitos em cenários verificáveis com pré-condições, passos, resultado esperado, casos negativos e prioridade. Cada requisito Must deve mapear para pelo menos uma missão, critério e teste/validação. Métricas quantitativas (latência, RAM, tamanho) só entram após definir hardware de referência, metodologia e objetivo; não inventar números arbitrários.

## Requisitos pendentes de decisão

- Lista de provedores/modelos da 1.0.
- Formato e política de armazenamento do histórico.
- Escopo mínimo de ferramentas e Skills nativas.
- Limites exatos de autonomia do Computer Use.
- Estratégia de integração com browser e servidores MCP.
- Distribuição, assinatura, atualização e canal de release.
- Voz/avatar: incluir ou adiar.
