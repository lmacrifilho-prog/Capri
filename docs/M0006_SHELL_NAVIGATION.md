# M0006 — Shell, navegação e sistema visual

**Código de referência:** `apps/capri-desktop/src/lib.rs`  
**Status:** implementação validada; 6/6 critérios de aceitação com evidência PASS.  
**CI de código e smoke gráfico:** [run #154 — SUCCESS](https://github.com/macrifilho13-netizen/Capri/actions/runs/49822717531). O HEAD documental anterior também passou o [run #157](https://github.com/macrifilho13-netizen/Capri/actions/runs/49830124298); a sincronização desta documentação está submetida ao CI no HEAD mais recente da PR.

## Estrutura do shell
Janela GPUI com sidebar de navegação, barra contextual e área principal flexível. A sidebar mede 252 px; a janela inicial configurada é 1200×800 px e o mínimo nativo 760×520 px. Navegação e conteúdo têm rolagens independentes. Rotas de missões futuras são apresentadas como planejadas e sem serviço funcional.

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
- Contêineres flexíveis evitam overflow horizontal intrínseco; a inspeção do resize cobre os tamanhos efetivamente capturados.
- ScrollHandle mantém a rota focada/selecionada visível.
- Espaçamento: 4, 8, 12, 16, 24 e 32 px.
- Tipografia: 9–12 px metadados; 13–14 px corpo; 15–18 px títulos de cartão; 29 px título principal.

## Semântica, foco e teclado
- Raiz: Role Application e nome Capri.
- Navegação: Role Navigation e rótulo “Navegação principal”.
- Conteúdo: Role Main e rótulo “Conteúdo principal”.
- Contexto: Role Complementary e rótulo “Contexto da tela”.
- Itens: Role Button, FocusHandle, tab stop, ID estável, rótulo acessível e atalho declarado.
- Rota ativa anunciada no nome acessível como “página atual”; não aplicar aria-selected a Role Button.
- Tab/Shift+Tab move foco sem ativar rota; Enter/Espaço e clique ativam a rota focada.
- Foco visual: contorno de 2 px no token FOCUS_RING.

## Estados
- **Empty:** informa ausência de conteúdo e contexto da rota.
- **Loading:** comunica operação em andamento quando um serviço real existir.
- **Error:** comunica falha e próximo passo seguro, sem retry fictício.
- Nesta missão, os três estados são padrões de apresentação; nenhum backend é simulado.

## Evidência gráfica Windows
O run #154 usa Windows 11 Enterprise ARM64 com build x64 emulado. O artefato `capri-windows11-desktop-49822717531` contém cinco capturas e métricas:
1. captura inicial;
2. resize menor;
3. resize maior;
4. foco após sete mensagens Tab;
5. rota ativa após Enter;
6. arquivo de métricas com bounds, DPI e dados da sessão.

Bounds medidos: 1040×759 inicial, 811×592 menor e 1019×744 maior. DPI inicial/final: 96/96. As cinco imagens foram inspecionadas. Diversidade de pixels é apenas um teste auxiliar; não substitui a inspeção visual.

## Limitações
Windows 11 ARM64 com binário x64 emulado não comprova hardware x64 nativo. Windows 10 22H2 não foi testado. O smoke usa mensagens Win32 direcionadas ao HWND; `ForegroundActivationGranted=False`; isso não equivale a teclado físico ou validação assistiva completa com leitor de tela.
