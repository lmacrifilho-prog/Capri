# Acessibilidade e usabilidade desktop

## Requisitos mínimos

- Navegação completa por teclado nos fluxos principais.
- Foco visível e ordem de tabulação lógica.
- Controles com rótulos semânticos e nomes acessíveis.
- Contraste suficiente e informação não dependente só de cor.
- Estados busy/error/success/disabled perceptíveis.
- Escala de texto e DPI testados.
- Diálogos de confirmação identificam ação, alvo e consequência.
- Atalhos de teclado documentados e sem conflito.
- Mensagens de erro dizem o que ocorreu e o próximo passo seguro.

## GPUI e Windows

Conferir suporte real da revisão GPUI e do backend Windows para foco, semântica, teclado, high DPI, IME e screen readers. Não assumir que layout visualmente correto garante acessibilidade. Quando API do framework não atender, registrar limitação e avaliar adaptação sem criar caminho paralelo inseguro.

## Testes manuais

Testar sem mouse, zoom/escala, navegação de modal, foco após erro/cancelamento, leitores de tela quando disponível e janela redimensionada. Registrar OS/build, framework/revisão e limitações.
