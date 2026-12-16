# Regras formais de progresso

## 1. Estado de critério

- `PASS`: critério totalmente atendido com evidência atual e revisada.
- `FAIL`: teste/inspeção mostrou que não atende.
- `NOT_VERIFIED`: não testado, evidência insuficiente ou execução bloqueada.
- `N/A_APPROVED`: não se aplica e existe justificativa + aprovador registrado.

Não usar `IN_PROGRESS` no critério. Progresso parcial é representado pelos demais critérios.

## 2. Progresso local da missão

Para cada missão, contar apenas critérios obrigatórios ativos. Critérios N/A aprovados saem do denominador; nenhum outro estado sai.

`local% = PASS / (Total - N/A_APPROVED) * 100`

Se denominador for zero, a missão exige revisão de escopo; não assumir 100% sem decisão formal.

## 3. Progresso global do roadmap

Cada uma das 19 missões tem peso inicial 1. `BLOCKED`/não iniciada = 0. `DONE` exige 100% dos critérios ativos. Missão em progresso calcula fração baseada em AC. O global é média ponderada dos percentuais locais das missões obrigatórias. Se houver mudança de peso, registrar CR e fórmula atualizada.

## 4. Progresso funcional da Capri

É uma métrica separada, calculada apenas sobre requisitos Must de produto implementados e verificados. Documentos de planejamento, arquitetura e governança não contam como funcionalidade. Uma forma inicial:

`funcionalidade% = requisitos Must implementados e aprovados / requisitos Must ativos * 100`

M0002 define a lista final e o peso; até lá reportar `NÃO BASELINEADO` e `0,0% confirmado`, sem inventar denominador.

## 5. Progresso por fase

Média das missões da fase. Exibir percentual e fração equivalente; missões DEFERRED continuam no denominador até aprovação de mudança de baseline.

## 6. Integridade

- Nunca arredondar para sugerir conclusão.
- Nunca marcar missão DONE com AC FAIL/NOT_VERIFIED.
- Reabertura recalcula percentual.
- Progresso não mede qualidade, segurança nem prontidão de release; gates continuam independentes.
- Não converter número de arquivos/commits em percentual.
