# Definition of Done (DoD)

Uma missão ou mudança só está concluída quando todos os itens aplicáveis abaixo estão satisfeitos. O agente deve marcar cada item com evidência, não apenas copiar a lista.

## Requisitos e rastreabilidade

- [ ] O trabalho pertence à missão ativa e atende ao requisito identificado.
- [ ] O comportamento esperado e os limites estão descritos.
- [ ] Não há requisito ambíguo crítico sem decisão.
- [ ] Alterações de escopo foram registradas e aprovadas.

## Implementação

- [ ] Código incremental e coerente com arquitetura/padrões existentes.
- [ ] Tratamento de erro, timeout, cancelamento e shutdown aplicável.
- [ ] Estado, concorrência e permissões explicitamente definidos.
- [ ] Não existem stubs apresentados como implementação funcional.
- [ ] Logs não expõem segredos/dados sensíveis.

## Testes e qualidade

- [ ] Testes novos cobrem comportamento positivo, negativo e limites.
- [ ] Regressões relevantes executadas.
- [ ] Formatação, lint e compilação executados quando aplicáveis.
- [ ] Testes manuais possuem passos, ambiente e resultado.
- [ ] Testes falhos e não executados estão explícitos.
- [ ] Não foram introduzidas vulnerabilidades conhecidas sem decisão de risco.

## Revisão e entrega

- [ ] Diff revisado; mudanças não relacionadas removidas ou justificadas.
- [ ] Dependências, licenças e alterações de lockfile revisadas.
- [ ] Documentação e exemplos atualizados.
- [ ] Critérios de aceitação possuem evidência.
- [ ] Estado e board atualizados.
- [ ] Riscos e backlog atualizados.
- [ ] Próximo prompt preparado.
- [ ] PR descrita com escopo, validações, riscos e limitações, quando GitHub acessível.

## Condições que impedem DONE

- Critério obrigatório `FAIL` ou `NOT_VERIFIED`.
- Teste crítico não executado sem aceitação formal da limitação.
- Dependência não aprovada ou não fixada quando necessário.
- Recurso essencial depende de permissão irrestrita ou segredo exposto.
- Instalação/release não foi verificada para missão de distribuição.
- Risco alto sem mitigação/aceitação explícita.

## Missões documentais

Para missões de descoberta, requisitos e arquitetura, “Done” requer documentação completa, revisão de consistência, decisões com alternativas e evidências de inspeção. Não exige código que esteja fora do escopo.
