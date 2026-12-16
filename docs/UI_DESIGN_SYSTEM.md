# Capri — UI Design System (M0006)

**Status:** tokens consolidados no código; consistência documental e inspeção gráfica ainda em validação.  
**Fonte de verdade:** módulo `design_tokens` em `apps/capri-desktop/src/lib.rs`.

## Princípios

- GPUI pertence à camada Desktop/Presentation.
- Domain, Application e Infrastructure não devem depender de GPUI.
- Estados comunicados por texto e semântica, não apenas por cor.
- Foco visível, previsível e distinto da rota atual.
- Rotas futuras identificadas como planejadas.
- Views não executam I/O, autorização ou policy.

## Layout

| Propriedade | Valor |
|---|---:|
| Largura da sidebar | 252 px |
| Janela inicial | 1200 × 800 px |
| Janela mínima | 760 × 520 px |
| Escala de espaçamento | 4 / 8 / 12 / 16 / 24 / 32 px |
| Largura mínima dos cartões Overview | 240 px |

A janela aplica `window_min_size` de 760×520 px. Sidebar e navegação usam flex/scroll; conteúdo principal tem rolagem independente. Os testes GPUI simulam janela mínima, grande e escala 1,5×. O resize físico e a resposta real de DPI ainda dependem do smoke no Windows.

## Tokens de cor

| Token | HEX | Aplicação |
|---|---|---|
| CANVAS | #0C1118 | Fundo geral |
| SIDEBAR | #121A24 | Sidebar |
| SURFACE | #182330 | Cartões/painéis |
| SURFACE_ACTIVE | #25394A | Item selecionado e foco |
| ACCENT / FOCUS_RING | #55C4B0 | Destaque e contorno de foco |
| TEXT_PRIMARY | #EDF2F7 | Texto principal |
| TEXT_SECONDARY | #9BA8B8 | Texto secundário |
| NAV_TEXT | #A9B5C3 | Texto de navegação |
| MUTED | #7F91A4 | Metadados |
| GROUP_LABEL | #738397 | Cabeçalho de grupo |
| CARD_META | #8191A2 | Metadados de cartões |
| BORDER | #263342 | Divisores/bordas |
| WARNING | #D9A85E | Atenção |
| ERROR | #D97777 | Erro |
| ERROR_SURFACE | #342326 | Fundo de erro |
| NAV_MARKER | #344252 | Marcador neutro |
| NAV_BADGE_TEXT | #C4CFDA | Texto de marcador |
| ENVIRONMENT_TITLE | #DCE5ED | Título Ambiente local |
| ENVIRONMENT_DESCRIPTION | #91A0B1 | Descrição Ambiente local |
| TOP_BAR_SURFACE | #0F151E | Fundo da barra contextual |
| TOP_BAR_EYEBROW | #74869A | Rótulo contextual |
| TOP_BAR_TEXT / FEEDBACK_TITLE | #E8EEF4 | Título contextual/feedback |
| STATUS_SURFACE | #182A2E | Fundo de status/aviso |
| STATUS_TEXT | #79D5C3 | Texto de status |
| PAGE_EYEBROW / LOADING_ACCENT | #70BEB3 | Rótulo de página/loading |
| PAGE_DESCRIPTION | #A0ADBB | Descrição de página |
| CARD_TITLE | #E6EDF4 | Título de cartão |
| EMPTY_ACCENT | #8EA5BC | Acento de estado vazio |
| LOADING_SURFACE | #1D2C36 | Fundo loading |
| FEEDBACK_DESCRIPTION | #A7B4C1 | Descrição de estado |
| OVERVIEW_SURFACE | #1A2B32 | Destaque Overview |
| OVERVIEW_ACCENT | #75CBBB | Acento Overview |
| OVERVIEW_TEXT | #A6B7C2 | Texto Overview |
| SECTION_TITLE | #D7E0E9 | Título de seção |
| SECTION_DESCRIPTION | #8F9EAD | Descrição de seção |
| PLANNED_DESCRIPTION | #B3C1CD | Descrição de rota planejada |
| NEUTRAL_ACCENT | #8FA5C1 | Acento neutro |

Não existe token SUCCESS nesta missão porque o shell não apresenta estado positivo de domínio.

## Tipografia e densidade

- 9–12 px: metadados, rótulos de grupo e estados.
- 13–14 px: corpo e descrições.
- 15–18 px: títulos de cartões e marca secundária.
- 29 px: título principal.
- Espaçamento base de 4 px, com escala 4/8/12/16/24/32 px.
- Fonte padrão GPUI; nenhuma dependência tipográfica adicional nesta missão.

## Estados e acessibilidade

- Empty, Loading e Error usam títulos, mensagens e tratamento visual distintos.
- Navegação tem Role Navigation; conteúdo, Role Main; contexto, Role Complementary.
- Itens de navegação são Role Button com FocusHandle, tab stop, rótulos e atalhos.
- Rota atual anunciada no nome como “página atual”; não aplicar aria-selected a Role Button.
- Tab/Shift+Tab altera foco; Enter/Espaço ativa; foco usa borda de 2 px e SURFACE_ACTIVE.

## Contraste WCAG 2.x

Cálculo por luminância relativa WCAG. A suíte de contraste no código testa pares de texto/estado com limiar de 4,5:1. Valores representativos recalculados a partir dos HEX desta versão:

| Par | Razão | Referência |
|---|---:|---:|
| TEXT_PRIMARY / CANVAS | 16,81:1 | 4,5:1 |
| TEXT_SECONDARY / CANVAS | 7,83:1 | 4,5:1 |
| NAV_TEXT / SIDEBAR | 8,41:1 | 4,5:1 |
| MUTED / SIDEBAR | 5,41:1 | 4,5:1 |
| GROUP_LABEL / SIDEBAR | 4,52:1 | 4,5:1 |
| NAV_BADGE_TEXT / NAV_MARKER | 6,49:1 | 4,5:1 |
| TEXT_PRIMARY / SURFACE_ACTIVE | 10,58:1 | 4,5:1 |
| FOCUS_RING / SIDEBAR | 8,26:1 | 4,5:1 |
| FOCUS_RING / SURFACE_ACTIVE | 5,62:1 | 4,5:1 |
| TOP_BAR_TEXT / TOP_BAR_SURFACE | 15,67:1 | 4,5:1 |
| STATUS_TEXT / STATUS_SURFACE | 8,60:1 | 4,5:1 |
| ERROR / ERROR_SURFACE | 4,85:1 | 4,5:1 |
| WARNING / SURFACE | 7,35:1 | 4,5:1 |

Os resultados são propriedades matemáticas dos pares HEX. Não comprovam que a interface final utiliza todos os pares conforme descrito e não substituem a inspeção das capturas de Windows.

## Evidências e limites

- Código: `apps/capri-desktop/src/lib.rs`.
- Navegação e layouts: `docs/M0006_SHELL_NAVIGATION.md`.
- AC-05: `07_STATE/EVIDENCE/M0006/AC-M0006-05.md`.
- Capturas inicial/resize/foco/seleção e métricas ainda precisam ser inspecionadas no artefato do job Windows 11.
- Windows 11 ARM64 com app x64 emulado não é teste em hardware x64 nativo. Windows 10 22H2 permanece fora da matriz executada.
