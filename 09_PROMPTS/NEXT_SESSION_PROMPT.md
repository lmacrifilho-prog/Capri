# Prompt de continuidade — Capri — M0013 — 2027-01-02

Continue o projeto usando **exclusivamente** https://github.com/lmacrifilho-prog/Capri. Não use nem consulte `macrifilho13-netizen/Capri`.

## Estado remoto confirmado

- `main`: `4940282a88f95b113654cf379df26d96cdd484f2`, inalterada.
- Branch ativa: `mission/M0013-uia-read-only-inspection`.
- Código HEAD: `937aa427aaa58be6f7bf734490a22241911d36e8`.
- PR #42 aberta/Draft, não mesclada; base `mission/M0013-computer-use-read-only-isolated` no SHA `246057218530243df0738c1962e5cb8cd51e60cf`.
- Missão ativa única: M0013 — Computer Use — inspeção somente leitura, `IN_PROGRESS`, 0/6 AC PASS e 6/6 NOT_VERIFIED.
- M0003, M0004 e M0009 são dependências concluídas. Não reabrir M0012 nem outras missões concluídas.

## Código recente já entregue

- `5be095cfa928b995addd6b5b73d406d3b30cddd2`: domínio rejeita snapshot password se AutomationId ou nome acessível estiverem presentes; testes para ambas as condições.
- `937aa427aaa58be6f7bf734490a22241911d36e8`: helper de leitura de labels não chama os getters quando `is_password=true`; teste com contador exige zero chamadas para password e uma para elemento comum.
- A correção bounded queue/Busy da PR #39 já está contida na linha da PR #42. Não repetir esse trabalho.

## CI: reconsultar antes de editar

- PR CI #2033 / run `53227960587`: 2/2 SUCCESS em HEAD anterior `bda2a7f9cf29c9c26f67a8eb5aee690b00308aca`; Windows x64 e Windows 11 GUI com UIA read-only smoke passaram. Os dois commits de privacidade posteriores ainda não estavam nesse HEAD.
- Push CI #2036 / run `53299144778`: evento push, HEAD atual; job x64 estava `in_progress`, job GUI skipped (comportamento esperado para push).
- PR CI #2037 / run `53299149519`: attempt 1 cancelado durante compilação, sem erro de compilador observado; attempt 2 reiniciou o job Windows 11 GUI ID `165062815702`, enquanto o job x64 ID `165062817358` permaneceu cancelled. Verificar estado atual e logs antes de qualquer conclusão.
- Não declarar os testes novos PASS até haver validação do HEAD exato `937aa42` em x64 e Windows 11 GUI.

## Cargo.lock — bloqueio de reprodutibilidade

- Cargo.lock versionado não contém `uiautomation 0.25.2` e está desatualizado em relação ao manifesto/vendor.
- Artefato #2033: 165098 bytes, SHA-256 `2b0239f188a874ef5b76ddadf89bb19255db42bc3a2a9e3569ed8089213a8c35`.
- Artefato #2037 attempt 1 (ID `18466751159`): 165098 bytes, SHA-256 `1f8c8e44353e06ecd2c41a4c108aa96f520930acd9a82804be7a69e786635b6c`.
- Ambos incluem `uiautomation 0.25.2`, mas os hashes diferem. O workflow executa `cargo generate-lockfile` antes de `--locked`, o que mascara o lock versionado e permite deriva transitiva.
- Próximo trabalho é explicar a diferença de resolução, estabilizar versões/lock com saída autêntica do Cargo e só então versionar. Não editar checksums nem versões manualmente.

## Pendências funcionais e de aceitação

- `capture_window` permanece `Unsupported`; OCR e composição GPUI do observer não estão entregues.
- O worker UIA COM MTA é somente leitura e a captura/inspeção não devem bloquear nem contaminar o worker.
- Critérios AC-M0013-01..06 permanecem NOT_VERIFIED até evidência direta individual; não promover com base apenas em mocks, inspeção estática ou CI parcial.
- Elaborar evidência individual por AC cobrindo ausência de input/side effects, identificação/revalidação de target, falha explícita, minimização/não persistência, superfície read-only e inacessibilidade de mutações.
- Vendor UIA 0.25.2 contém unsafe COM herdado e permanece confinado em Infrastructure; crates Capri first-party mantêm `forbid(unsafe_code)`. Não descrever todas as dependências como livres de unsafe.

## Próxima sequência

1. Reconsultar PR #42, branch, `main`, #2036 e #2037 attempt 2; obter os jobs, logs e artefatos finais.
2. Completar validação x64 e Windows 11 GUI no SHA atual; se o job x64 da attempt 2 estiver cancelado e #2036 não terminar, rerun somente o job x64 quando o GitHub permitir.
3. Determinar por que os lockfiles gerados por Cargo diferem; estabilizar a resolução e versionar o Cargo.lock gerado; remover bootstrap temporário somente após validação `--locked`.
4. Projetar captura nativa read-only com isolamento, limites de buffer, timeout/cancelamento e sem bloquear worker COM MTA. Não introduzir unsafe; confirmar API safe e dependências antes de implementar.
5. Validar cada AC com evidência verificável e atualizar missão, quadro, projeto, riscos, evidências e handoff.

## Restrições imutáveis

Preservar Rust + GPUI e as fronteiras Domain/Application/Infrastructure/Desktop. Manter deny-by-default, fail-closed e Policy Engine. Não adicionar foco, click, teclado, mouse, Invoke, Select, SetValue ou operações mutáveis ao modo OBSERVE. Não habilitar execução arbitrária de scripts. Não enfraquecer guardas, testes, CI ou política para obter verde. Não usar `unsafe` first-party. Não alterar `main`, não mesclar, não publicar release, não mudar acesso/branch protection e não mover PR #42 de Draft para Ready sem autorização explícita. Não reabrir missões concluídas.

Use os documentos de continuidade atuais, mas trate SHA, PR e CI consultados agora como evidência mais recente que snapshots antigos. Não repita trabalho já entregue.
