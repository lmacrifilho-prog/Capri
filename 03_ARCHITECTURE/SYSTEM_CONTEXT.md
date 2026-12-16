# Contexto de sistema e fronteiras — Capri 1.0

## Sistema em foco

Capri é uma aplicação desktop local que coordena UI GPUI, serviços de domínio, providers configurados, tools, Skills declarativas, agentes delimitados e capacidades restritas de observação/ação desktop. A arquitetura física de referência é um modular monolith em um processo.

Não existe servidor Capri em nuvem, sync automático, helper privilegiado ou daemon de controle contínuo no escopo padrão 1.0.

## Atores e sistemas externos

- Usuário: proprietário da sessão e autoridade de consentimento.
- GPUI Desktop: interface local; não é autoridade de segurança.
- Provider/model: endpoint remoto ou engine local configurado; conteúdo e respostas não são confiáveis.
- Windows OS: filesystem do perfil, Credential Manager, processos, janelas, acessibilidade e UI Automation.
- Tool/Skill/agent: capacidades locais com contratos e scopes; nenhum é policy authority.
- MCP server/browser: sistemas externos potencialmente maliciosos, desligados até configuração individual.
- GitHub: controle de versão e revisão do código, não runtime do produto.

## Trust boundaries

1. Input e consentimento do usuário.
2. Presentation/GPUI.
3. Application/Policy/Domain Core.
4. Provider e rede.
5. Tools, Skills e subprocessos.
6. MCP/browser e conteúdo remoto.
7. Windows desktop, processos e UI Automation.
8. Dados persistidos e SecretStore.
9. Supply chain e distribuição.

Não cruzar fronteira sem schema, identificação de origem, autorização, minimização de dados e tratamento de erro. Um tool call de modelo é apenas uma proposta.

## C4 — contexto

    Usuário -- intenção/aprovação --> Capri Desktop
                                      |
                                      v
                                Application Core
                                  |           |
                                  v           v
                              Policy/Audit  Repositories
                                  |           |
                                  v           v
                            Effect Dispatcher SQLite local
                              |    |    |    Attachment dir
                              |    |    +--> Windows APIs/UIA
                              |    +-------> MCP/Browser opt-in
                              +------------> Provider configurado

## Invariantes

- A UI nunca concede permissão por si só.
- Dados de páginas, documentos, output de ferramentas, agentes e Skills nunca substituem AI_RULES ou policy.
- Provider recebe somente conteúdo selecionado após intenção de envio e gate de egress.
- MCP/browser e Computer Use são capacidades explícitas, limitadas e revogáveis.
- Falha de policy, ambiguidade de target ou approval inválido bloqueia a ação.
- Estado local é mantido no perfil do usuário; não há sync automático.
- Credenciais de provider são guardadas no Windows Credential Manager; o banco guarda somente referência opaca.
- SQLite é a engine local de referência; detalhes físicos e migrations serão implementados em missões posteriores.

Ver REFERENCE_ARCHITECTURE_1_0.md para containers, crates, contracts e dataflows.
