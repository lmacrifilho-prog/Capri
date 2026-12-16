# Modelo de ferramentas

## Pipeline obrigatório

Discovery → Registry → schema validation → policy evaluation → approval (quando necessário) → backend authorization recheck → dispatcher → timeout/cancel → output validation/sanitization → audit → response.

## Manifesto conceitual

Cada tool declara: `id`, `version`, `description`, `input_schema`, `output_schema`, `risk_class`, `capabilities`, `data_access`, `network_access`, `timeout`, `cancellation`, `idempotency`, `side_effects`, `approval_policy`, `origin` e `integrity`.

## Regras de invocação

- Nome desconhecido ou schema inválido: rejeitar.
- Parâmetro não declarado: rejeitar, salvo extensão explicitamente definida.
- Limitar tamanho e profundidade do JSON.
- Não encaminhar output arbitrário diretamente como instrução confiável.
- Aplicar timeout e limite de concorrência.
- Registrar quem/qual agente solicitou a tool e sob qual contexto.
- Approval vale para uma operação específica e expira.
- Tool que não informa efeito colateral deve ser tratada como risco desconhecido e bloqueada até análise.

## Testes obrigatórios

Entrada malformada, tipo incorreto, payload excessivo, ferramenta não registrada, permissão negada, aprovação ausente/expirada/replay, timeout, cancelamento, output inválido, erro de ferramenta e log sem secret.
