# Política de dados de teste

- Usar dados sintéticos por padrão.
- Nunca incluir conversa privada, token, senha, arquivo pessoal ou captura de desktop real em fixture/commit.
- Dados artificiais devem preservar o formato e a classe do cenário sem reproduzir conteúdo identificável.
- Credenciais de integração ficam em secrets locais/CI com escopo mínimo e não são impressas no log.
- Teste de integração real deve ser opt-in, claramente rotulado e evitar ações irreversíveis.
- Não usar conta/provedor do usuário para stress test ou carga sem autorização.
- Limpar dados de teste de forma verificável e não apagar dados do usuário.
- Sanitização aplicada a uma evidência deve ser descrita.
