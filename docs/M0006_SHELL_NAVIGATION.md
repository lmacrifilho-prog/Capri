# M0006 — Shell, navegação e sistema visual

**Código de referência:** `apps/capri-desktop/src/lib.rs`  
**Status:** implementação consolidada em validação; não declarar AC aprovado antes das evidências finais.

## Estrutura do shell

Janela GPUI com sidebar de navegação, barra contextual e área principal flexível. A sidebar mede 252 px; o tamanho inicial proposto da janela é 1200×800 px e o mínimo nativo é 760×520 px. Navegação e conteúdo têm rolagem independentes. Rotas de missões futuras são apresentadas como planejadas e sem serviço funcional.

## Catálogo

| Grupo | Área | Missão responsável | Estado na M0006 |
|---|---|---|---|
| Workspace | Visão geral | M0006 | Disponível |
| Workspace | Conversas | M0008 | Planejada |
| Integrações | Provedores | M0007 | Planejada |
| Capacidades | Ferramentas | M0009 | Planejada |
| Capacidades | Skills | M0010 | Planejada |
| Capacidades | Agentes | M0011 | Planejada |
| Capacidades | Computer Use | M0013/M0014 | Planejada |
| Sistema | Painel operacional | M0015 | Planejada |

A M0006 não implementa os serviços dessas rotas. Não há operações fictícias nem chamadas de rede/arquivo no render path.

## Layout e densidade

- Sidebar de 252 px, com navegação interna rolável.
- Barra contextual e regiões de navegação/conteúdo com identificadores estáveis para diagnóstico e teste.
- Conteúdo principal com rolagem vertical independente.
- Cartões da Visão geral quebram em linhas conforme o espaço disponível.
- Contêineres flexíveis devem tolerar conteúdo abaixo da largura intrínseca e evitar overflow horizontal.
- O ScrollHandle mantém a rota focada/selecionada visível.
- Escala de espaçamento: 4, 8, 12, 16, 24 e 32 px.
- Tipografia: 9–12 px para metadados; 13–14 px para corpo; 15–18 px para títulos de cartão; 29 px para título principal.

## Tokens visuais

Os tokens-fonte e seus valores HEX estão centralizados no módulo `design_tokens` de `apps/capri-desktop/src/lib.rs`; a especificação completa encontra-se em `docs/UI_DESIGN_SYSTEM.md`. Alterações devem modificar a constante e a documentação na mesma revisão.

## Semântica, foco e teclado

- Raiz de aplicação: Role Application e nome Capri.
- Navegação principal: Role Navigation e rótulo “Navegação principal”.
- Conteúdo principal: Role Main e rótulo “Conteúdo principal”.
- Contexto: Role Complementary e rótulo “Contexto da tela”.
- Itens: Role Button, FocusHandle, tab stop, ID estável, rótulo acessível e atalho declarado.
- A rota ativa é anunciada no nome acessível como “página atual”; não aplicar aria-selected a um controle com Role Button.
- Tab/Shift+Tab move o foco sem ativar rota; Enter/Espaço e clique ativam a rota focada.
- Foco visual: contorno de 2 px no token FOCUS_RING e superfície ativa.

## Estados de apresentação

- **Empty:** informa ausência de conteúdo e o contexto da rota.
- **Loading:** informa operação em andamento quando um serviço real vier a existir.
- **Error:** informa falha e próximo passo seguro, sem retry fictício.
- Nesta missão, os três estados são padrões de apresentação; nenhum backend é simulado.

## Plano de evidência Windows

O workflow de pull request usa Windows 11 Enterprise ARM64 e build x64 emulado. O smoke nativo recolhe:
1. captura inicial;
2. captura após resize menor;
3. captura após resize maior;
4. captura do foco após sete Tabs, ainda sem ativar rota;
5. captura após Enter ativar Painel operacional;
6. arquivo de métricas com bounds, DPI e informações da sessão.

O script verifica dimensões efetivas, diversidade amostrada de pixels, DPI não nulo, envio de teclas para o HWND validado e encerramento limpo via WM_CLOSE. A inspeção visual das imagens permanece obrigatória; o teste de pixels não detecta todos os casos de clipping ou hierarquia incorreta.

## Limitações

Windows 11 ARM64 com binário x64 emulado não comprova hardware x64 nativo. Windows 10 22H2 não foi testado. Mensagens Win32 direcionadas ao HWND não equivalem a teclado físico. Compatibilidade com leitores de tela ainda exige verificação assistiva dedicada.
