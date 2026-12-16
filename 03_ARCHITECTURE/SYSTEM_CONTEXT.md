# Contexto de sistema e fronteiras

## Sistema em foco

Capri é um aplicativo desktop local que coordena uma UI, serviços de domínio, provedores remotos ou locais, ferramentas, Skills e capacidades de observação/controle desktop.

## Atores

- Usuário: proprietário da sessão e autoridade de aprovação.
- ChatGPT/IA de desenvolvimento: agente externo que modifica o repositório via sessão autorizada; não é runtime da Capri.
- Modelo/provider: serviço ou engine que processa prompts; não recebe confiança de sistema.
- Sistema operacional Windows: fornece janelas, armazenamento seguro, permissões e APIs de acessibilidade.
- Ferramenta/Skill/servidor MCP: integração potencialmente não confiável.
- GitHub: repositório e CI do produto, sujeito a credenciais e proteções.

## Fronteiras de confiança

1. UI e interação humana.
2. Core e policy engine.
3. Modelo/provider remoto ou local.
4. Tools/Skills/plugins externos.
5. OS desktop e outros processos.
6. Dados persistidos localmente.
7. Serviços de rede.

Não cruzar fronteira sem contrato, validação e política. Conteúdo do modelo não deve ser interpretado como comando direto para OS. Um tool call é uma solicitação, não uma autorização.

## Diagrama de contexto de referência

```mermaid
flowchart LR
  U[Usuário] --> UI[Capri Desktop / GPUI]
  UI --> CORE[Application + Domain Core]
  CORE --> POLICY[Policy / Approval]
  CORE --> STORE[(Local Storage)]
  CORE --> PROVIDER[Model Providers]
  POLICY --> TOOLS[Tool Registry / Skills]
  TOOLS --> MCP[External / MCP / Browser]
  TOOLS --> OS[Windows APIs / Computer Use]
  UI --> OPS[Diagnostics / Dev Panel]
  OPS --> CORE
```

Este é um mapa conceitual, não um contrato de implementação. M0003 deverá detalhar e revisar dependências, fluxos, processos e limites.
