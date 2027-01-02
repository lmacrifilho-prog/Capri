# AC-M0013-02 — Identidade atual e revalidação de alvos/janelas

**Estado:** NOT_VERIFIED  
**HEAD funcional inspecionado:** d447cdb3913dedd0d87ebe8a7ccb718f1add24d0

## Evidências

- `WindowTargetId` é um identificador opaco com validação de formato. O contrato declara que não pode conter HWND, caminho ou título de janela.
- A enumeração associa cada alvo internamente a HWND, PID, thread ID e horário de criação do processo.
- Antes de inspecionar ou capturar, `validate_target` verifica:
  1. o HWND continua sendo uma janela válida;
  2. o par thread ID/PID continua igual;
  3. o processo ainda pode ser aberto com `QUERY_LIMITED_INFORMATION`;
  4. o horário de criação do processo continua idêntico ao registrado na enumeração.
- O teste live `live_uia_inspection_reads_target_pid_without_side_effects` seleciona a janela pelo PID da instância visível do Capri e exige que a inspeção retorne o mesmo PID, pelo menos um elemento e uma única raiz de árvore.
- Os logs dos runs #2059 e #2060 confirmaram enumeração/inspeção da janela viva e 19 elementos limitados nos dois runners x64; o Windows 11 ARM64 também passou o teste live no #2060.

## Pendências

- Ainda falta teste negativo controlado para HWND reciclado, PID/thread alterado e processo reiniciado mantendo janela semelhante.
- O run #2065, no HEAD d447cdb, ainda estava em execução na última consulta.
- O target ID é opaco, mas a prova de frescor precisa cobrir explicitamente o conjunto de casos de reuso/alteração.

**Conclusão:** o adapter revalida a identidade por evidências de processo e janela, mas AC-M0013-02 permanece NOT_VERIFIED até incluir os testes negativos e concluir o CI do HEAD atual.
