# Checklist de revisão arquitetural

- Contexto e fronteiras de confiança estão explícitos?
- Domínio não depende de GPUI, provider ou storage concreto?
- Existe caminho para executar tool sem policy?
- Approval é vinculada a uma ação exata e tem expiração/replay protection?
- Conteúdo de modelo/browser/Skill/MCP é tratado como não confiável?
- Segredos têm armazenamento e fluxo de rotação?
- UI thread pode ser bloqueada por rede/arquivo/parsing?
- Tasks têm owner, budget, cancelamento e shutdown?
- Persistência tem migração, backup e política de exclusão?
- Computer Use distingue observe/action e verifica pós-condição?
- Logs podem vazar prompt/PII/token?
- Dependências nativas têm versão/licença/manutenção avaliadas?
- Windows API tem versão mínima, fallback e teste real?
- GPUI está pinada e APIs validadas na revisão usada?
- Decisão está documentada em ADR, com trade-offs e gatilho de revisão?
