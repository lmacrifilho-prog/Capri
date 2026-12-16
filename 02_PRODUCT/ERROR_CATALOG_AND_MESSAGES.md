# Catálogo de erros e mensagens de usuário

## Regras de comunicação

Mensagem deve responder: o que aconteceu, impacto no que o usuário tentou fazer, se houve ação parcial, e próximo passo seguro. Não mostrar stack trace em mensagem comum. Disponibilizar detalhe técnico sanitizado em diagnóstico.

## Catálogo inicial

| Código lógico | Categoria | Mensagem/ação esperada |
|---|---|---|
| CAPRI-PROVIDER-NOT-CONFIGURED | Configuração | Orientar a configurar provider; não exibir ação como enviada |
| CAPRI-AUTH-FAILED | Autenticação | Informar credencial inválida/expirada sem mostrá-la |
| CAPRI-RATE-LIMIT | Quota | Informar limite e retry apenas se seguro |
| CAPRI-NETWORK-TIMEOUT | Rede | Informar timeout e se a operação externa pode ter concluído |
| CAPRI-TOOL-INVALID-INPUT | Validação | Explicar que a chamada foi rejeitada antes da execução |
| CAPRI-POLICY-DENIED | Autorização | Informar que a ação foi bloqueada pela política |
| CAPRI-APPROVAL-EXPIRED | Aprovação | Solicitar novo preview/approval; não reutilizar token |
| CAPRI-TASK-CANCELLED | Cancelamento | Informar se a tarefa parou ou se conclusão externa é incerta |
| CAPRI-STORAGE-FAILURE | Persistência | Orientar preservação de dados e diagnóstico; não continuar gravando cegamente |
| CAPRI-COMPUTER-USE-AMBIGUOUS | Computer Use | Explicar que o alvo não pôde ser identificado com segurança |
| CAPRI-CAPABILITY-UNAVAILABLE | Compatibilidade | Informar SO/API/recurso indisponível e alternativa quando houver |
| CAPRI-INTERNAL-ERROR | Interno | Mostrar correlation ID, sem dados privados |

## Catálogo vivo

M0002 deve aprovar taxonomia final, códigos, localização de mensagens e consistência entre UI/log. Código lógico não precisa ser texto exibido ao usuário.
