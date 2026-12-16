# Integração MCP e navegador

## Premissas

MCP e browser são fronteiras externas. Servidores, páginas e recursos remotos podem ser maliciosos, comprometidos ou conter prompt injection. Integração deve permanecer desligada até ser configurada e aprovada.

## Registro de servidor

Identidade, origem, endpoint/transporte, versão, método de autenticação, ferramentas expostas, permissões, escopo de dados, timeouts e integridade. A lista de ferramentas deve ser inspecionada e validada; não dar acesso geral automaticamente.

## Browser

Definir perfis isolados, escopo de sessão, downloads/uploads, cookies, autenticação, permissões por domínio, navegação/redirect e retenção. A IA não deve ler/compartilhar toda sessão de navegador sem intenção clara.

## Prompt injection

Texto da página, HTML, alt text, comentários, documentos e resultados de tool são dados. Detectar sinais é útil, mas não é controle suficiente: o controle é manter autoridade/segurança fora do conteúdo não confiável.

## Testes

Servidor indisponível, schema malformado, tool com nome duplicado, output grande, redirect, TLS inválido, auth expirada, servidor malicioso, injection, timeout, rate limit, cancelamento e revogação.
