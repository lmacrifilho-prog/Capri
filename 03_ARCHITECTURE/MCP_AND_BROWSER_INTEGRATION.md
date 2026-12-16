# Integração MCP e navegador — alinhada à baseline M0002

## Premissas

MCP e browser são fronteiras externas. Servidores, páginas e recursos remotos podem ser maliciosos ou comprometidos e conter prompt injection. Integração permanece desligada até configuração individual explícita.

M0003 não seleciona subset de protocolo, transporte ou servidor concreto; isso fica para M0012 dentro dos limites já aprovados.

## Registro de servidor

Identidade, origem, endpoint/transporte, versão, método de autenticação, ferramentas expostas, permissões, escopo de dados, timeouts e integridade. A lista de ferramentas deve ser inspecionada e validada; não dar acesso geral automaticamente.

## Browser

Definir perfis isolados, escopo de sessão, downloads/uploads, cookies, autenticação, permissões por domínio, navegação/redirect e retenção. A IA não deve ler/compartilhar toda sessão de navegador sem intenção clara.

## Enforcements

- Servidor desconectado por padrão.
- Configuração e capabilities habilitadas individualmente.
- Tool invocation sempre passa por registry, schema, Policy Engine e Effect Dispatcher.
- Redirect, origem, TLS, auth e destino são validados.
- Revogação invalida futuras chamadas e approvals pendentes.
- Output de página/MCP é dado não confiável; detecção de injection não substitui enforcement.
- Falha de policy ou servidor resulta em bloqueio, não fallback permissivo.

## Testes

Servidor indisponível, schema malformado, tool com nome duplicado, output grande, redirect, TLS inválido, auth expirada, servidor malicioso, injection, timeout, rate limit, cancelamento e revogação.
