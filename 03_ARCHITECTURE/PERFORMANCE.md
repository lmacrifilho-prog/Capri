# Estratégia de desempenho

## Princípio

Medir antes de otimizar. Não inventar alvo de RAM, startup, latência ou fps sem definir hardware, workload, ambiente, repetição e tolerância.

## Cenários

Startup frio/quente, abrir conversa, carregar histórico grande, streaming, cancelar geração, alternar tela, abrir painel, executar tool, carregar Skills, árvore de acessibilidade e shutdown.

## Instrumentação

Definir baseline, release/toolchain, CPU/RAM/OS, quantidade de dados, provider, rede e número de repetições. Separar latência local e remota. Usar percentis quando houver amostras suficientes. Evitar persistir conteúdo sensível durante benchmark.

## Proteção de UI

Nenhuma tarefa de I/O pesado, parsing grande, criptografia, rede ou processamento de árvore deve bloquear event/render thread. Usar tarefas/threads conforme padrão atual GPUI e contratos da aplicação.

## Gate

M0017 documenta regressões e perfis; otimização só entra se requisito/medição justificar e teste de correção continuar passando.
