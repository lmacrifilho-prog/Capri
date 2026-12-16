# Troubleshooting operacional

## Não há acesso ao GitHub

Confirmar conexão e permissões disponíveis. Não tentar descobrir token em arquivos nem assumir URL. Registrar bloqueio, trabalhar apenas com conteúdo local autorizado e pedir o acesso mínimo necessário.

## Build falha após atualização GPUI

Confirmar versão pinada, toolchain, lockfile e breaking changes; reduzir a falha a um exemplo mínimo; comparar APIs da revisão real; reverter apenas a atualização sob controle de branch se necessário; registrar ADR/CR quando alterar baseline.

## Teste falha somente no Windows 10

Registrar edição/build/patch level, runtime e logs; verificar API mínima, recursos de UI/DirectWrite/Win32, permissões e comportamento de suporte; reproduzir em ambiente limpo; não mascarar incompatibilidade como flaky.

## Provider indisponível

Separar auth, quota, rate limit, DNS/TLS, endpoint e erro de serviço. Não reexecutar operação externa não idempotente. Disponibilizar estado claro ao usuário e manter integridade de histórico.

## Computer Use com alvo ambíguo

Parar. Não usar coordenada aproximada como fallback silencioso. Atualizar observação, resolver janela/elemento e pedir confirmação quando necessário.

## Estado documental diverge do repo

Tratar repo como verdade sobre código; playbook como verdade sobre processo/decisões. Criar relatório de divergência e reconciliar sem descartar alteração de nenhum dos lados.
