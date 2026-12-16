# Diretrizes de UI com GPUI

## Condição da tecnologia

GPUI está em evolução ativa e pré-1.0; breaking changes podem ocorrer. A arquitetura deve fixar revisão/tag, acompanhar upstream e isolar adaptação ao framework. Não usar versão wildcard em produção.

## Regras de UI

- View representa estado de apresentação; não contém política sensível.
- Atualizações de estado seguem o modelo oficial da revisão GPUI fixada.
- Não realizar blocking I/O no caminho de render/input.
- Estados carregando, vazio, erro, cancelado, parcial e offline devem ser distinguíveis.
- Foco por teclado, acessibilidade, escala/DPI, contraste, resize e múltiplas janelas precisam ser testados.
- Ações perigosas têm rótulo claro, alvo e efeito; confirmação não pode depender de cor isolada.
- Desabilitar ação durante operação não substitui backend lock/policy.

## Componentes visuais candidatos

App shell, sidebar/navigation, conversation list, message timeline, composer, provider/settings dialog, tool approval dialog, skill manager, task/agent inspector, computer-use preview, event/log viewer e dev panel.

## Tokens de design

Definir em M0006: spacing, typography, color roles, status tokens, component states, density, motion e responsive breakpoints. Evitar espalhar valores arbitrários. Não definir estética sem protótipo/validação com usuário.

## Testabilidade

Separar view-model/presentation state para testar transições sem simular mouse. Complementar testes de domínio com testes de interação e walkthrough em Windows real.
