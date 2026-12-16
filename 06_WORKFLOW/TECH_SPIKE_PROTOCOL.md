# Protocolo de spike técnica

Uma spike reduz uma incerteza técnica sem fingir que entregou feature pronta.

## Quando usar

GPUI API incerta, capacidade Windows não comprovada, provider API com lacuna, risco de IPC, integração MCP, storage ou performance sem baseline.

## Limites

- Pergunta técnica única e hipótese testável.
- Timebox explícito definido na própria missão, sem ampliar o produto.
- Branch/pasta claramente identificada; código exploratório não entra na release automaticamente.
- Sem credenciais reais no código/fixtures.
- Não executar ação externa ou privilegiada fora da autorização.

## Saída obrigatória

Pergunta, fontes consultadas, versão/commit, ambiente, experimento, resultado, limitações, riscos, decisão recomendada e se o código será descartado, isolado ou evoluído. A conclusão precisa atualizar ADR/CR quando mudar baseline.
