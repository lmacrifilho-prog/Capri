# Integração Windows

## Escopo

GPUI fornece a base de UI; recursos nativos do Windows (armazenamento seguro, janelas, acessibilidade, processos, instalador e integração de shell) devem ficar atrás de adaptadores explícitos.

## Regras

- Identificar APIs Win32/COM/WinRT e versão mínima exigida.
- Preferir APIs oficiais e documentação Microsoft.
- Tratar HRESULT/Win32 errors; nunca converter toda falha em sucesso genérico.
- Distinguir permissões do processo, nível de integridade, UAC e sessão do usuário.
- Não solicitar privilégio administrativo para recurso que pode funcionar sem ele.
- Não usar UI Automation para contornar controles de segurança do aplicativo alvo.
- Testar em ambiente limpo e build de SO registrados.
- Disponibilizar fallback/feature disabled quando API não existir.

## UI Automation

A API Microsoft UI Automation fornece acesso programático a elementos de interface e é usada por tecnologias assistivas e testes automatizados. A arquitetura deve usar interfaces documentadas e avaliar provider support, árvore de elementos, patterns, stale element, timeouts e risco de dados expostos.

## UAC e elevação

UAC é decisão do usuário/OS. Capri não deve automatizar prompts de elevação nem inserir credenciais. Operações que necessitam elevação devem explicar a finalidade e manter o fluxo privilegiado separado e limitado.

## Registro de compatibilidade

Para cada API: documentação, versão mínima, capability probe, alternativa, teste Windows 10 22H2, teste Windows 11, limitações e estado de suporte.
