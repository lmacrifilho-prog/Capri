# Isolamento de plugins, Skills e processos externos

## Premissa

A Capri não deve assumir que código de terceiros é confiável porque foi instalado pelo usuário ou descrito como Skill.

## Níveis

1. Conteúdo declarativo inerte.
2. Tool interna com contrato e permissões limitadas.
3. Processo externo isolado com protocolo/versionamento.
4. Código executável em sandbox, somente se aprovado explicitamente.

Não elevar automaticamente uma Skill do nível 1 ao 4.

## Isolamento mínimo

Definir identidade do pacote, origem, hash, capacidades, diretórios acessíveis, rede, subprocessos, memória/CPU/time budget, output limit, timeout, cancelamento e canal de comunicação. Se o sistema operacional/ambiente não garantir isolamento suficiente, desabilitar execução de código e manter somente conteúdo inerte.

## Revogação

Desabilitar novas invocações, interromper processos quando seguro, invalidar capabilities e manter audit event. Atualização de pacote exige nova validação de integridade e revisão de permissões.
