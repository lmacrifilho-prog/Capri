# Handoff — Capri M0013 UIA read-only — 2027-01-02

## Repositório e governança

Trabalhar exclusivamente em `lmacrifilho-prog/Capri`. A `main` permanece em `4940282a88f95b113654cf379df26d96cdd484f2`. Não mesclar, publicar, mudar acesso, alterar `main`, mover PR para Ready ou mudar base sem autorização explícita. PR #42 permanece aberta/Draft. Não consultar nem utilizar outro repositório como fonte de trabalho.

Produto: Rust + GPUI, camadas Domain/Application/Infrastructure/Desktop. Preservar deny-by-default, fail-closed, `#![forbid(unsafe_code)]` nos crates Capri e o princípio OBSERVE/read-only. Não adicionar input, foco, clique, teclado, Invoke, Select, SetValue, clipboard write ou execução arbitrária de scripts.

## Missão

M0013 — Computer Use — inspeção somente leitura. **IN_PROGRESS; 0/6 AC PASS; 6/6 NOT_VERIFIED.** M0003/M0004/M0009 concluídas; M0012 não é dependência; M0014 não pode iniciar até o encerramento formal de M0013.

## Estado remoto observado

- Branch: `mission/M0013-uia-read-only-inspection`.
- HEAD remoto: `7cd1782e22dd5d16f2b76fd8c8da742aeeed693f`.
- PR #42: aberta/Draft; base `mission/M0013-computer-use-read-only-isolated` em `246057218530243df0738c1962e5cb8cd51e60cf`.
- Os commits funcionais mais recentes são `5be095c` (domínio rejeita snapshot password com AutomationId ou Name) e `937aa42` (helper e testes para não invocar getters em password). `5c23224`, `f094af7` e `7cd1782` são atualizações documentais/evidências.
- A PR #42 não foi mesclada. PR #40 é a linha documental separada; PR #37 é legado e não deve ser usada como branch de trabalho.

## CI por SHA — não misturar snapshots

- #2033 (run `53227960587`) passou 2/2 em `bda2a7f`, com 311 testes em cada target e smoke UIA ao vivo 1/1 no Windows x64 e Windows 11. O smoke viu 19 elementos da janela Capri e não chamou APIs de input. Isso NÃO valida `5be095c` nem `937aa42`.
- #2036 push (run `53299144778`) no SHA `937aa42` ainda aparecia `in_progress`, com Windows x64 na validação integrada e GUI skipped por evento push.
- #2037 (PR no SHA `937aa42`) foi cancelado.
- #2038/#2039 foram cancelados após avanço da branch.
- #2040 (PR no SHA documental `7cd1782`) foi cancelado antes de executar validação de workspace e smoke GUI. Não classificar como sucesso nem falha funcional.
- Reconsultar primeiro a branch e todos os runs mais recentes. A validação PR 2/2 mais recente continua sendo a #2033 no SHA antigo.

## Cargo.lock

- O lock versionado não contém `uiautomation 0.25.2`: blob `83832c1fe15e560e3afb21d27687bde8863abc75`, 163682 bytes.
- Artefato gerado pelo Cargo em #2036: ID `18466132356`; arquivo extraído 165098 bytes, SHA-256 `1f8c8e44353e06ecd2c41a4c108aa96f520930acd9a82804be7a69e786635b6c`; contém UIA 0.25.2 / derive 0.7.10.
- Não editar Cargo.lock manualmente. Incorporar bytes autênticos do artefato gerado pelo Cargo, então executar CI com `--locked` sem bootstrap temporário. Remover somente passos antigos que referenciam registry `uiautomation-0.25.1` depois de validar o lock versionado.

## Implementação / lacunas

- Worker COM MTA isolado em Infrastructure; TreeWalker Control View bounded; revalidação HWND/PID; snapshots com IDs opacos e dados minimizados.
- Password-first: `is_password()` antes de AutomationId/nome; erro de consulta falha fechado. Validador Domain agora também rejeita AutomationId e Name em snapshot password.
- 32 métodos de input/mutação/foco/eventos permanecem sob `#[cfg(any())]`; nenhum módulo público de input/pattern/eventos no vendor. Vendor 0.25.2 contém unsafe COM herdado upstream, confinado à dependência; first-party segue `forbid(unsafe_code)`.
- `capture_window` é ainda `Unsupported`; OCR/GPUI composition não implementados.
- Teste unitário password não prova UIA runtime com controle password real.
- Testes Cargo locais: NÃO EXECUTADOS; workspace/toolchain não disponíveis nesta sessão.

## Próximo passo válido

1. Verificar HEAD e PR #42 atuais; esperar/consultar CI de PR no SHA estabilizado.
2. Versionar o Cargo.lock exato autêntico (sem editar checksums manualmente) e validar locked builds.
3. Atualizar o workflow: remover bootstrap e upload do lock apenas depois de locked CI verde; remover fetch/upload registry 0.25.1 obsoleto, sem remover o vendor 0.25.2.
4. Adicionar/validar fixture password real (ou documentar a falta e manter AC não verificado).
5. Continuar captura bounded, transient, cancelável, sem bloquear MTA; não introduzir input.
6. Analisar AC-M0013-01..06 individualmente e anexar evidência direta; não promover critério só com build/CI ou unit test.

## Fonte de continuidade

Evidência: `07_STATE/EVIDENCE/M0013/CI-RUN-2032-2040-AND-PASSWORD-PRIVACY-2027-01-02.md`.

## Atualização adicional — HEAD 353e4023 e CI #2046/#2047 — 2027-01-02

- A branch funcional avançou de `7cd1782e` para `353e4023b90e91f51be19c323484f67b7740d89a`.
- O commit `353e4023` altera somente `.github/workflows/windows-ci.yml`: adiciona exclusões explícitas para arquivos Markdown na raiz e em subdiretórios nos filtros `push` e `pull_request`. Não muda código do runtime, dependências ou segurança.
- O código da observação/password permanece no snapshot `937aa427`: commits `5be095c` e `937aa42` são as alterações funcionais mais recentes verificadas.
- Run #2045 (PR no SHA `a045e1d5`) foi cancelado quando a branch avançou.
- Run #2046 / `53300033045`, push, HEAD `353e4023`: `in_progress` na última consulta, job Windows x64. Push não tem job GUI.
- Run #2047 / `53300039468`, pull_request, mesmo HEAD: `queued` na última consulta; ainda sem conclusão de jobs.
- Portanto, a validação PR 2/2 do HEAD atual continua pendente. Não reutilizar #2033 ou qualquer run cancelado como PASS do HEAD atual.
- `Cargo.lock` no branch funcional permanece no blob `83832c1` e não contém UIA. O artifact #2036 continua sendo a saída autêntica identificada (165098 bytes; SHA-256 `1f8c8e44353e06ecd2c41a4c108aa96f520930acd9a82804be7a69e786635b6c`); não foi incorporado ao branch.
- M0013 continua `IN_PROGRESS`, 0/6 AC PASS e 6/6 NOT_VERIFIED; `capture_window` segue Unsupported. Nenhuma missão concluída foi reaberta.

## Nota de resolução do lockfile — análise comparativa dos artefatos #2033 e #2036 (2027-01-02)

- Os dois arquivos gerados pelo Cargo têm 165098 bytes e os dois incluem `uiautomation 0.25.2` e `uiautomation_derive 0.7.10`.
- A comparação textual dos lockfiles encontrou uma única diferença de pacote: `thiserror` e suas referências passaram de `2.0.31` para `2.0.32` (com atualização correspondente de `thiserror-impl` e checksums). Não há outra diferença no grafo.
- Interpretação: a branch sem `Cargo.lock` correto permite que a resolução transitiva de crates.io avance entre execuções. Não selecionar a versão por preferência nem alterar checksum manualmente.
- Próxima ação correta: manter o lockfile gerado mais recente da CI que validará o HEAD estável, incorporá-lo como saída autêntica do Cargo e exigir CI com `--locked`; só então retirar `cargo generate-lockfile` e o bootstrap temporário.
