# Acessibilidade e usabilidade desktop — arquitetura M0003

## Requisitos mínimos

- Navegação completa por teclado nos fluxos principais.
- Foco visível e ordem de tabulação lógica.
- Controles com rótulos semânticos e nomes acessíveis.
- Contraste suficiente e informação não dependente só de cor.
- Estados busy/error/success/disabled/cancelled/unknown perceptíveis.
- Escala de texto e DPI testados.
- Diálogos de confirmação identificam ação, alvo, dados compartilhados e consequência.
- Atalhos de teclado documentados e sem conflito.
- Mensagens de erro dizem o que ocorreu e o próximo passo seguro.

## GPUI e Windows

GPUI permanece isolada na Presentation. Conferir suporte real da revisão fixada e do backend Windows para foco, semântica, teclado, high DPI, IME e screen readers. Não assumir que layout visualmente correto garante acessibilidade. Quando API do framework não atender, registrar limitação e avaliar adaptação sem criar caminho paralelo inseguro.

UI Automation usada pelo Computer Use não substitui acessibilidade da própria Capri e deve ficar em worker COM MTA, fora do UI thread.

## Testes manuais M0006/M0017

Testar sem mouse, zoom/escala, navegação de modal, foco após erro/cancelamento, leitores de tela quando disponível e janela redimensionada. Registrar OS/build, framework/revisão e limitações.
