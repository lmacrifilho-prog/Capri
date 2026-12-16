# Padrão de evidências

## O que é evidência suficiente

Evidência é um artefato observável que outra pessoa consegue verificar sem confiar na afirmação de quem implementou. Exemplos: arquivo em commit identificado, diff, saída de comando, teste reproduzível, screenshot contextualizado, log sanitizado, configuração CI ou registro de aprovação.

## Qualidade exigida

Toda evidência deve ser:
- **Autêntica:** originada da execução/inspeção real.
- **Atual:** corresponde ao commit e ambiente avaliados.
- **Rastreável:** aponta para missão, critério, caminho e contexto.
- **Reproduzível:** descreve passos/comando sempre que possível.
- **Proporcional:** suficiente para risco e impacto do critério.
- **Sanitizada:** sem credenciais, conteúdo privado ou dados excessivos.

## Evidência por tipo

| Tipo de critério | Evidência mínima |
|---|---|
| Requisito documental | documento revisado + decisão/aprovação se necessária |
| Build | comando exato, toolchain, commit e exit code |
| Teste unitário | teste identificado e resultado da execução |
| UI | cenário, OS/build, passos e observação/captura sanitizada |
| Segurança | caso de ataque, resultado observado e controles envolvidos |
| GitHub | número/link de PR/commit/check apenas se realmente consultado |
| Compatibilidade | ambiente real, edição/build, hardware relevante e suite executada |
| Release | hash/assinatura, origem do artefato e instalação em ambiente limpo |

## Evidências insuficientes

Opinião do agente, TODO, screenshot sem contexto, teste não executado, saída de teste de outro commit, mock apresentado como integração real, status de CI presumido ou log sem identificação de ambiente.

## Integridade

Não fabricar timestamp, commit, saída ou aprovação. Não editar output para esconder falha. Se um artefato foi sanitizado, preservar o original somente quando houver necessidade legítima e local protegido; normalmente não reter conteúdo sensível.
