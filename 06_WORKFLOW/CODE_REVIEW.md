# Checklist de revisão de código

- O diff atende somente à missão?
- Mudanças existentes do usuário foram preservadas?
- Contratos e invariantes são claros?
- UI thread não executa I/O bloqueante?
- Erros não são ocultados nem tratados como sucesso?
- Async cancellation/timeouts são coerentes?
- Permissões são verificadas na fronteira real de execução?
- Inputs/outputs externos são validados?
- Dados sensíveis são minimizados e mascarados?
- Há teste positivo, negativo, limite e regressão?
- Dependências/licenças e lockfile foram revisados?
- Compatibilidade Windows foi respeitada?
- Logs são úteis sem vazar segredo?
- Docs e migrações estão atualizados?
- Nenhum TODO/stub é anunciado como concluído?
- O DoD e evidências estão completos?
