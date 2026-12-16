# Contrato de provedores de modelo

## Responsabilidades do gateway

Normalizar capacidades de providers sem fingir que todos suportam os mesmos recursos. Separar metadados do provider, configuração do modelo, credenciais e políticas de chamada.

## Contrato mínimo

- listar/selecionar provider e model suportado;
- validar configuração antes de conectar;
- enviar messages/context e parâmetros suportados;
- streaming com evento e encerramento bem tipados quando disponível;
- retornar usage/rate limits apenas quando provider informa;
- mapear erros para tipos internos sem perder detalhes seguros;
- suportar cancelamento best-effort;
- nunca expor secrets.

## Capacidades opcionais

Streaming, tool calling, multimodal, structured output, embeddings, context window metadata, cancellation e usage. Cada capacidade precisa de discovery/declaração verificada. Não assumir suporte baseado no nome do modelo.

## Política de compatibilidade

Documentar provider/model/endpoint/API version/test date/limitações. Mudanças API passam por testes de contrato e atualização da matriz. Requests devem ter timeout, tamanho máximo e política para retry.
