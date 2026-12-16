# Arquitetura de Computer Use

## Estágios

1. Captura de tela e contexto de janelas.
2. Árvore de acessibilidade/UI Automation.
3. OCR somente quando fonte semântica não está disponível e houver justificativa.
4. Planejamento de ação sobre alvo identificado.
5. Policy e confirmação.
6. Ação controlada.
7. Verificação pós-ação.

## Modos separados

- `OBSERVE`: captura/inspeção sem alterar UI ou estado externo.
- `ASSISTED_ACTION`: ação individual, preview e confirmação.
- `AUTOMATION_SESSION`: somente se requisito e policy aprovarem sessão delimitada com escopo e kill switch. Não presumir inclusão na 1.0.

## Contratos

Screen capture, window enumeration, accessibility tree, element locator, action request, approval token, action result e postcondition. Cada contrato deve indicar processo/janela alvo, instante de validade, timeout e estado observado.

## Segurança

Resolver alvo ambíguo bloqueia. Não clicar por coordenada isolada quando existir elemento semântico. Não interagir com prompts UAC para contornar segurança. Não preencher credencial em página sem confirmação contextual. Não repetir ação após timeout se o primeiro resultado for incerto.

## Verificação

Ação só é sucesso quando pós-condição observada. Se o estado não puder ser confirmado, marcar `UNKNOWN/NOT_VERIFIED`, interromper sequência e devolver controle ao usuário.
