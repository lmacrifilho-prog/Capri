# Catálogo de erros e mensagens de usuário

**Baseline aprovada:** `CAPRI-1.0-RB-0.1`.

## Regras de comunicação

Mensagem deve informar: o que ocorreu; impacto na operação; se houve efeito parcial/externo incerto; e próximo passo seguro. Não mostrar stack trace, token, prompt privado ou payload sensível em mensagem comum. Detalhe técnico sanitizado deve ser acessível pelo painel/diagnóstico com correlation ID.

## Catálogo lógico

| Código lógico | Categoria | Condição | Comportamento/mensagem esperada |
|---|---|---|---|
| CAPRI-PROVIDER-NOT-CONFIGURED | Configuração | Provider não selecionado | Orientar setup; não apresentar mensagem como enviada |
| CAPRI-AUTH-FAILED | Autenticação | Credencial ausente/inválida/expirada | Informar problema sem revelar segredo; não repetir automaticamente |
| CAPRI-RATE-LIMIT | Quota | Provider limita requisição | Informar limite; respeitar Retry-After somente quando confiável |
| CAPRI-NETWORK-TIMEOUT | Rede | Prazo excedido | Informar se o resultado externo é conhecido ou incerto; evitar retry duplicado |
| CAPRI-TOOL-INVALID-INPUT | Validação | Schema/input inválido | Rejeitar antes do dispatcher e indicar campo/categoria não sensível |
| CAPRI-TOOL-OUTPUT-INVALID | Validação | Output inválido/excessivo | Sanitizar/rejeitar/limitar e registrar status |
| CAPRI-POLICY-DENIED | Autorização | Policy nega operação | Informar que nada foi executado quando isso for verificável |
| CAPRI-APPROVAL-REQUIRED | Autorização | Ação exige consentimento | Mostrar alvo, parâmetros, efeito e opção de recusar |
| CAPRI-APPROVAL-EXPIRED | Autorização | Approval expirou/replay | Exigir novo preview/approval; não reutilizar token |
| CAPRI-TASK-CANCELLED | Cancelamento | Cancelamento concluído | Informar estado final e eventual saída parcial |
| CAPRI-CANCELLATION-UNCERTAIN | Cancelamento | Provider/adaptador não confirma parada | Informar resultado incerto; não declarar cancelamento confirmado |
| CAPRI-STORAGE-FAILURE | Persistência | Leitura, escrita ou migração falha | Preservar dados, interromper escrita insegura e orientar diagnóstico |
| CAPRI-COMPUTER-USE-AMBIGUOUS | Computer Use | Alvo não identificado de modo inequívoco | Bloquear ação e pedir nova seleção contextual |
| CAPRI-COMPUTER-USE-POSTCONDITION-FAILED | Computer Use | Pós-condição não observada | Interromper cadeia, exibir resultado desconhecido/divergente |
| CAPRI-CAPABILITY-UNAVAILABLE | Compatibilidade | SO/API/provider não oferece recurso | Informar ambiente/capacidade indisponível e alternativa segura |
| CAPRI-INTEGRATION-UNTRUSTED | Integração | Origem/servidor/MCP não aprovado | Bloquear conexão ou chamada e explicar revisão necessária |
| CAPRI-INTERNAL-ERROR | Interno | Falha inesperada | Mostrar correlation ID; detalhe técnico sanitizado separado |

## Consistência entre UI e logs

- UI usa texto localizado; código lógico permanece estável.
- Logs registram código, estado, correlation ID e contexto operacional minimizado.
- Logs nunca registram Authorization headers, tokens, secrets, cookies, conteúdo integral do prompt ou arquivos por padrão.
- Retry é permitido apenas para operações idempotentes ou protegidas por idempotency key verificada.
- Timeout não prova que a operação externa falhou; resultado pode ser `UNKNOWN`.
- Cada código deve possuir teste de mapeamento para estado e mensagem acionável na missão que implementa o domínio.
