# M0006 — Shell, navegação e sistema visual

**Estado:** implementação em validação na M0006; detalhes visuais e de acessibilidade devem permanecer alinhados ao código e às evidências versionadas.

## Estrutura do shell

- Janela GPUI com navegação lateral, barra de contexto e área de conteúdo flexível.
- Navegação agrupada por Workspace, Integrações, Capacidades e Sistema.
- Rotas de missões futuras aparecem explicitamente como planejadas/indisponíveis, com identificação da missão responsável.
- Esta entrega não cria providers, conversas, ferramentas, Skills, agentes, Computer Use ou painel operacional.
- A view mantém estado de rota e projeção de apresentação; não realiza I/O nem chama Infrastructure.

## Catálogo de rotas

| Grupo | Área | Missão responsável | Estado visual nesta etapa |
|---|---|---:|---|
| Workspace | Visão geral | M0006 | Página inicial disponível |
| Workspace | Conversas | M0008 | Planejada; sem serviço |
| Integrações | Provedores | M0007 | Planejada; sem serviço |
| Capacidades | Ferramentas | M0009 | Planejada; sem serviço |
| Capacidades | Skills | M0010 | Planejada; sem serviço |
| Capacidades | Agentes | M0011 | Planejada; sem serviço |
| Capacidades | Computer Use | M0013/M0014 | Planejada; sem serviço |
| Sistema | Painel operacional | M0015 | Planejada; sem serviço |

## Design tokens

Todos os valores visuais empregados pela shell são centralizados em `design_tokens` em `apps/capri-desktop/src/lib.rs`. As constantes derivadas mantêm um único valor-fonte, e o teste WCAG verifica os pares de texto/estado utilizados pela interface.

| Token | Valor | Aplicação |
|---|---|---|
| CANVAS | `#0C1118` | Fundo geral |
| SIDEBAR | `#121A24` | Fundo da navegação |
| SURFACE | `#182330` | Cartões e painéis |
| SURFACE_ACTIVE | `#25394A` | Rota selecionada e fundo de foco |
| BORDER | `#263342` | Divisores |
| ACCENT / FOCUS_RING | `#55C4B0` | Marca, ênfase e contorno de foco de 2 px |
| TEXT_PRIMARY | `#EDF2F7` | Texto principal |
| TEXT_SECONDARY | `#9BA8B8` | Descrições, metadados e rodapé da sidebar |
| NAV_TEXT | `#A9B5C3` | Rótulos de navegação |
| MUTED | `#7F91A4` | Metadados discretos |
| GROUP_LABEL | `#738397` | Cabeçalhos de grupos |
| CARD_META | `#8191A2` | Metadados de cartões |
| WARNING | `#D9A85E` | Estado de atenção |
| ERROR | `#D97777` | Estado de erro |
| ERROR_SURFACE | `#342326` | Fundo do estado de erro |
| NAV_MARKER | `#344252` | Marcador neutro de rota |
| NAV_BADGE_TEXT | `#C4CFDA` | Texto do marcador neutro |
| ENVIRONMENT_TITLE | `#DCE5ED` | Título do cartão Ambiente local |
| ENVIRONMENT_DESCRIPTION | `#91A0B1` | Descrição do cartão Ambiente local |
| TOP_BAR_SURFACE | `#0F151E` | Fundo da barra contextual |
| TOP_BAR_EYEBROW | `#74869A` | Identificação contextual |
| TOP_BAR_TEXT / FEEDBACK_TITLE | `#E8EEF4` | Título contextual e título de feedback |
| STATUS_SURFACE | `#182A2E` | Fundo do status local e aviso de rota planejada |
| STATUS_TEXT | `#79D5C3` | Texto do status local |
| PAGE_EYEBROW / LOADING_ACCENT | `#70BEB3` | Identificação da página e estado de carregamento |
| PAGE_DESCRIPTION | `#A0ADBB` | Descrição da página |
| CARD_TITLE | `#E6EDF4` | Título de cartão |
| EMPTY_ACCENT | `#8EA5BC` | Identificação do estado vazio |
| LOADING_SURFACE | `#1D2C36` | Fundo do estado de carregamento |
| FEEDBACK_DESCRIPTION | `#A7B4C1` | Descrição de estado |
| OVERVIEW_SURFACE | `#1A2B32` | Fundo do destaque da Visão geral |
| OVERVIEW_ACCENT | `#75CBBB` | Identificação do destaque e da missão da rota planejada |
| OVERVIEW_TEXT | `#A6B7C2` | Texto do destaque da Visão geral |
| SECTION_TITLE | `#D7E0E9` | Título de seção |
| SECTION_DESCRIPTION | `#8F9EAD` | Descrição de seção |
| PLANNED_DESCRIPTION | `#B3C1CD` | Descrição de rota planejada |
| NEUTRAL_ACCENT | `#8FA5C1` | Acento neutro do cartão Autorizações |

Não há token `SUCCESS` nesta missão porque a shell não apresenta um estado positivo de domínio. Ele deverá ser introduzido junto de um estado real que o utilize, e não como uma cor sem aplicação.

### Tipografia

- 9–12 px: metadados, rótulos de grupo e estados.
- 13–14 px: texto de interface e descrições.
- 15–18 px: títulos de cartões e marca.
- 29 px: título principal da página.
- Fonte padrão da GPUI; nenhuma dependência tipográfica adicionada.

### Espaçamento/densidade

- Unidade base: 4 px.
- Escala: 4, 8, 12, 16, 24 e 32 px.
- Sidebar inicial: 252 px; conteúdo ocupa o espaço restante.
- Layout em flex; a barra lateral mantém cabeçalho/rodapé fixos e a navegação tem rolagem própria.
- O conteúdo principal tem rolagem vertical independente.
- A Visão geral ocupa a largura disponível; cartões têm largura mínima de 240 px e quebram automaticamente em novas linhas conforme a janela é redimensionada.
- Os contêineres flexíveis usam largura mínima zero para evitar que conteúdo intrínseco force expansão horizontal.
- O item selecionado/focado é trazido para a área visível com um `ScrollHandle` persistente.

## Foco, teclado e semântica

- O contêiner de navegação tem ID estável e `Role::Navigation`; cada rota tem ID estável, `Role::Button` e rótulo acessível.
- O rótulo da rota ativa inclui a indicação “página atual”, sem aplicar `aria-selected` a um papel Button.
- Itens recebem FocusHandles e tab stop habilitado. Tab/Shift+Tab movem o foco; Enter/Espaço e clique ativam a rota.
- O foco usa fundo de superfície ativa e contorno de 2 px no token `FOCUS_RING`, sem reduzir o contraste do texto secundário.
- A área rolável usa um `ScrollHandle` mantido na view e `scroll_to_item` para manter a rota selecionada visível.
- Testes GPUI simulados cobrem o catálogo completo nos dois sentidos; a captura nativa confirma a visibilidade do último item após ativação por teclado.

## Estados de conteúdo

- Empty: informa que não há conteúdo e identifica a missão responsável; usado nas rotas futuras.
- Loading: padrão textual diferenciado preparado para uso quando houver uma consulta real.
- Error: padrão textual diferenciado com próximo passo seguro; sem retry fictício.
- Não são simuladas chamadas de serviço. Os três estados têm cópia distinta e teste unitário.

## Limites e validação pendente

- GPUI permanece restrita a `apps/capri-desktop`; Domain/Application não importam GPUI.
- Sem I/O de disco/rede ou chamadas Windows no render path.
- Resize, contraste, escala/DPI, tabulação e ativação por teclado precisam de evidência em Windows identificado.
- Não declarar Windows 10 22H2 nem hardware x64 nativo compatível sem teste real.


## Implementação M0006 — navegação, acessibilidade e contraste

O shell contém oito rotas, agrupadas em quatro seções. A barra lateral mantém cabeçalho e painel de ambiente fixos e usa uma coluna de navegação rolável. O conteúdo principal tem rolagem vertical independente. A Visão geral usa largura plena; seus três cartões têm largura mínima de 240 px e quebram em novas linhas conforme o espaço disponível. Os contêineres flexíveis permitem encolher abaixo da largura intrínseca do conteúdo, evitando corte horizontal. Os doze filhos diretos da coluna de navegação (quatro cabeçalhos e oito rotas) têm índices estáveis; cada mudança de rota chama `ScrollHandle::scroll_to_item` para revelar o item selecionado.

O contêiner declara `Role::Navigation`; cada rota declara `Role::Button`, ID estável, foco tabulável e rótulo acessível. A rota ativa anuncia “página atual”. O foco atual é mantido separado do estado de rota ativa; Tab/Shift+Tab atualizam o foco e deslocam a viewport sem ativar a rota. O foco visual usa um contorno de 2 px no token `FOCUS_RING` e fundo `SURFACE_ACTIVE`.

O teste de contraste verifica todos os pares de texto/estado documentados, incluindo item focado, texto secundário dentro do item focado, foco contra a sidebar e fundo selecionado. O limiar é 4,5:1 para todos os pares testados. O contorno de foco apresenta 8,26:1 contra a sidebar e 5,62:1 contra a superfície ativa.

O teste GPUI percorre o catálogo com Tab/Shift+Tab sem ativar rota, verifica foco versus seleção, e depois percorre as oito rotas usando Enter/Espaço. Os handlers de foco trazem o item focado para a viewport sem alterar a rota ativa. O smoke Windows captura duas imagens: estado apenas focado após sete Tabs (rota ativa ainda Visão geral) e estado selecionado após Enter (Painel operacional). O teste redimensiona a janela para 980×680, mede DPI, captura via PrintWindow e envia WM_CLOSE. Ambas as capturas devem ser inspecionadas.

**Limitações de plataforma:** o runner gráfico usado nesta etapa é Windows 11 Enterprise ARM64 com binário x64 emulado. Isso não comprova Windows 11 em hardware x64 nativo nem Windows 10 22H2. O script envia mensagens Win32 ao HWND verificado quando o runner não concede ativação em primeiro plano; isso não equivale a um teste manual com teclado físico. O leitor de tela nativo ainda requer verificação específica.
