# Evidência de continuidade — M0013 — CI #2032–#2040 e privacidade password — 2027-01-02

## Identidade e fotografia remota

- Repositório oficial exclusivo: `lmacrifilho-prog/Capri`.
- `main`: `4940282a88f95b113654cf379df26d96cdd484f2`, sem alteração.
- Branch funcional: `mission/M0013-uia-read-only-inspection`.
- HEAD remoto observado: `7cd1782e22dd5d16f2b76fd8c8da742aeeed693f`.
- PR #42: aberta, Draft e não mesclada; base `mission/M0013-computer-use-read-only-isolated` em `246057218530243df0738c1962e5cb8cd51e60cf`.
- Commits de código relevantes: `5be095cfa928b995addd6b5b73d406d3b30cddd2` e `937aa427aaa58be6f7bf734490a22241911d36e8`. Os commits seguintes `5c23224`, `f094af7` e `7cd1782` são documentais.
- A PR #42 permanece Draft por governança. Não houve mudança de main, merge, acesso ou publicação.

## Alterações de privacidade password

1. Commit `5be095c` altera a validação de `AutomationElementSnapshot`: quando `is_password=true`, rejeita tanto `automation_id` quanto `accessible_name`; o teste cobre cada campo separadamente.
2. Commit `937aa42` introduz `read_element_labels`. Para password, devolve `(None, None)` sem executar a closure que consulta AutomationId/Name; o caminho normal continua consultando os labels. Dois testes verificam zero chamadas para password e uma chamada para elemento comum.
3. Nenhuma dependência nova, API de input, operação mutável ou `unsafe` first-party foi introduzida por esses commits.

Essa evidência é em nível de domínio/unidade. Ela ainda não equivale a uma fixture UIA ao vivo contendo um controle password positivo.

## Reconciliação de CI por SHA

- Run #2032 / `53227955598`, evento push, SHA `bda2a7f9cf29c9c26f67a8eb5aee690b00308aca`: SUCCESS no job Windows x64; job GUI skipped por evento push.
- Run #2033 / `53227960587`, evento pull_request, mesmo SHA `bda2a7f`: **2/2 SUCCESS**, Windows x64 e Windows 11 Enterprise (host ARM64 / target x64). Em ambos os ambientes, 311 testes de workspace passaram; o smoke UIA foi executado separadamente e passou 1/1, observando 19 elementos limitados sem chamadas de mouse/teclado/foco/Invoke/Select/SetValue. Esta validação cobre apenas o SHA `bda2a7f`, não os commits password subsequentes.
- Run #2036 / `53299144778`, evento push, SHA `937aa427...`: ainda `in_progress` na última consulta. Windows x64 estava no step de validação integrada; GUI skipped por evento push. Não declarar sucesso final.
- Run #2037 / `53299149519`, evento pull_request, SHA `937aa427...`: `cancelled`.
- Runs #2038 e #2039 foram cancelados após novos commits na branch.
- Run #2040 / `53299705472`, evento pull_request, SHA documental `7cd1782...`: `cancelled`. Os dois jobs foram cancelados antes da validação workspace/UIA; no x64 o bootstrap chegou a ser cancelado após o upload do artefato lock; no job Windows 11 build e captura foram skipped. Não é PASS/FAIL funcional.
- A mais recente validação PR 2/2 continua sendo #2033 no SHA anterior `bda2a7f`. O HEAD atual ainda não tem uma validação PR completa observada.

## Cargo.lock

- `Cargo.lock` versionado na branch de código ainda é o blob `83832c1fe15e560e3afb21d27687bde8863abc75`, 163682 bytes, e não contém o pacote `uiautomation`.
- Artefato de Cargo gerado pelo run #2036 (artifact ID `18466132356`) foi baixado e inspecionado. O arquivo tem 165098 bytes e SHA-256 `1f8c8e44353e06ecd2c41a4c108aa96f520930acd9a82804be7a69e786635b6c`; contém `uiautomation 0.25.2` e `uiautomation_derive 0.7.10`.
- Artefato de Cargo gerado pelo run #2040 (artifact ID `18465294961`) também existe, mas o run foi cancelado antes da etapa de validação.
- O workflow ainda regenera `Cargo.lock` temporariamente e contém passos antigos para copiar/subir fonte registry `uiautomation-0.25.1`, enquanto o adapter usa vendor 0.25.2.
- O lock gerado deve ser versionado somente como saída autêntica do Cargo e validado por execução `--locked`. Não editar manualmente checksums, versões ou grafo de dependências. Manter o bootstrap até a versão correta estar no branch.

## Arquitetura e limites de segurança

- Worker COM MTA dedicado; objetos UIA permanecem privados de Infrastructure.
- Árvore Control View limitada por profundidade/elementos; alvos revalidados por HWND/PID; snapshots e strings limitados e sanitizados.
- `is_password()` é consultado antes de qualquer leitura de AutomationId/nome; erro nessa consulta aborta fail-closed.
- Vendor local `uiautomation 0.25.2`, Apache-2.0, upstream commit `3571405ae996a2bfc3ec1d0b9ca4cb6a9a8c9ffd`; módulos públicos de input/pattern/events/clipboard/process/screenshot/control ausentes, 32 operações mutáveis/foco/eventos compiladas fora e guard PowerShell presente.
- Crates Capri first-party mantêm `#![forbid(unsafe_code)]`. O vendor contém `unsafe` interno herdado do upstream para interop COM e deve permanecer confinado, revisado e sem ampliação. Não afirmar que todo o repositório e suas dependências são globalmente livres de unsafe.
- `capture_window` permanece `Unsupported`; captura transitória pelo adapter, OCR e integração visual Computer Use na GPUI ainda não foram entregues.

## Estado da missão

M0013 permanece `IN_PROGRESS`, **0/6 AC PASS; 6/6 NOT_VERIFIED**. A CI verde no SHA antigo, os testes unitários password e o guard de arquitetura não substituem a evidência individual end-to-end de cada critério.

## Próximos gates

1. Reconsultar a branch e obter uma execução PR completa (Windows x64 e Windows 11 GUI) para o HEAD atual, sem reutilizar os resultados de #2033 como prova do HEAD atual.
2. Incorporar o Cargo.lock autêntico gerado para o HEAD atual e validar `--locked`; só então remover bootstrap temporário e os passos registry 0.25.1 obsoletos.
3. Criar fixture UIA positiva com controle password real ou manter explícito o limite do teste unitário.
4. Completar e validar captura somente leitura, transitória, bounded e cancelável fora do worker COM MTA.
5. Produzir evidência direta AC-M0013-01..06; manter todos NOT_VERIFIED até revisão por critério.

Nenhuma alteração de `main`, merge, publicação, permissão, promoção de PR Draft ou reabertura de missão concluída foi realizada.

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

## Reconciliação adicional — CI #2046–#2049 e HEAD documental 6a095f45 — 2027-01-02

- A branch funcional agora está em HEAD `6a095f4566dfdc67fb8714dbf3443d131378a7cf`; `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`; PR #42 continua aberta/Draft e sem merge.
- O código funcional mais recente permanece `937aa427aaa58be6f7bf734490a22241911d36e8`; o commit de workflow é `353e4023b90e91f51be19c323484f67b7740d89a`; o HEAD `6a095f45` é documental. Não houve mudança funcional de runtime após a correção password.
- #2047 (PR, SHA `353e4023`) terminou `cancelled` em ambos os jobs. Build/teste foi interrompido antes da validação completa; captura foi skipped e upload de screenshot falhou por ausência do artefato, como consequência do cancelamento. Não é falha funcional da Capri.
- #2048 (PR, SHA documental `5769bdcc`) também foi cancelada após avanço da branch.
- #2049 (PR, SHA documental atual `6a095f45`) está `in_progress` nos dois jobs: Windows x64 no bootstrap temporário do Cargo.lock; Windows 11 ARM64 no build/teste x64. Sem falha observada; sem resultado final ou artifacts na última consulta.
- #2046 (push, SHA `353e4023`) ainda aparecia `in_progress` no job x64, mas é um run de SHA anterior e não substitui a CI PR #2049.
- Embora `353e4023` tenha excluído Markdown dos paths, a PR #42 mantém `.github/workflows/windows-ci.yml` no diff agregado; por isso, cada atualização do HEAD da PR ainda satisfaz o filtro de paths e pode criar nova CI PR. O filtro evita disparos em PRs apenas documentais que não alterem o workflow, mas não suprime execuções da PR funcional que já contém a mudança do workflow. Evitar commits adicionais em #42 enquanto #2049 estiver ativa.
- O `Cargo.lock` versionado continua antigo (blob `83832c1`, 163682 bytes, sem UIA). Artefatos gerados do Cargo em #2036 e #2047 têm 165098 bytes, SHA-256 `1f8c8e44353e06ecd2c41a4c108aa96f520930acd9a82804be7a69e786635b6c`, com UIA 0.25.2 e derive 0.7.10. A execução #2049 ainda pode gerar o lock que será usado para reconciliar a resolução; não incorporar arquivo de execução cancelada enquanto a CI atual estiver ativa.
- Comparação de lockfiles anteriores: única diferença encontrada entre #2033 e #2036 foi thiserror/thiserror-impl 2.0.31 versus 2.0.32; isso decorre de resolução transitiva sem lock versionado, não de alteração de código.
- M0013 segue `IN_PROGRESS`, **0/6 AC PASS; 6/6 NOT_VERIFIED**. `capture_window` permanece `Unsupported`; OCR/GPUI e fixture positiva UIA password ainda faltam.
- Próximo passo: aguardar #2049; obter e conferir o artefato Cargo-lock do próprio #2049; versionar o lockfile autêntico depois da conclusão e validar `--locked` em nova execução; só então remover o bootstrap.

## Atualização CI e revisão após commit 2dc7b60b — 2027-01-02

- HEAD funcional observado: `2dc7b60b756d3dc6bf51b1850cb6928add66564f`; PR #42 continua aberta/Draft, sem merge. `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`.
- Commit funcional anterior `7691cce721ee0726c05b32f2ea2dfa86707fae79` introduziu `windows-capture 2.1.0` e a implementação de captura por HWND, worker free-threaded e teste live ignorado por padrão.
- CI #2050 push (run `53301380124`) e #2051 PR (run `53301386801`), ambos no SHA `7691cce`, terminaram FAILURE porque `cargo fmt --check` encontrou diferenças de import order, helper signature/call formatting e blank line final. Os logs também apontaram `unused import: PixelFormat`. Clippy/testes workspace/live UIA e WGC não foram alcançados; screenshot upload falhou secundariamente porque a captura foi skipped.
- Commit `2dc7b60b` corrigiu o formato Rust e moveu `PixelFormat` para import no módulo `#[cfg(test)]`. Não alterou a lógica da cópia de pixels, cancelamento, pitch ou shutdown WGC.
- CI #2052 push (run `53301798596`) e #2053 PR (run `53301804197`) estão em andamento no HEAD `2dc7b60b`. Na última consulta: #2053 Win11 no build/teste x64; #2053 x64 no bootstrap temporário do Cargo.lock. Sem conclusão ou falhas observadas no novo SHA.
- Achado estático BLOCKER ainda aberto em `copy_bgra_frame`: `FrameBuffer::as_nopadding_buffer` retorna o raw slice sem preencher o Vec se não há padding; o código passa o Vec ainda vazio para `CapturedFrame::new`, que exige `pixels.len() == stride * height`. Não afirmar que #2051 reproduziu esse defeito, pois os testes WGC não foram alcançados.
- HIGH: cancelamento externo não interrompe o wait do callback enquanto a thread aguarda o primeiro frame pelo remaining calculado uma única vez; precisa poll limitado e check cooperativo antes/depois readback/cópia.
- HIGH: `CaptureControl::stop()/wait()` fazem thread join sem timeout; provar teardown e declarar falha terminal sem bloquear o worker UIA.
- MEDIUM: validar `row_pitch * height` checked e comparar com `depth_pitch` antes de criar raw slice/acessar pixels, além de impor teto para staging bytes.
- A prova runtime depende de #2053 concluir o gate de build/tests e depois executar `live_window_capture_returns_bounded_bgra_frame_without_input` no job Windows 11. M0013 fica 0/6 PASS, 6/6 NOT_VERIFIED até os seis ACs terem evidência individual.

## Atualização lockfile #2053 e CI #2052/#2053 — 2027-01-02

- HEAD funcional permanece `2dc7b60b756d3dc6bf51b1850cb6928add66564f`; `main` continua `4940282a88f95b113654cf379df26d96cdd484f2`; PR #42 permanece aberta/Draft.
- #2052 push (run `53301798596`) e #2053 PR (run `53301804197`) continuam em andamento no SHA `2dc7b60b`. #2053: Windows 11 no build/test x64; Windows x64 na validação integrada. #2052: x64 na validação integrada; GUI skipped por push. Nenhuma falha observada na última consulta e nenhum resultado final ainda.
- Artifact Cargo-lock da #2053: ID `18467710810`, nome `capri-generated-cargo-lock-53301804197`. O ZIP foi extraído e comparado com o artefato #2051: ambos os arquivos `Cargo.lock` têm 169346 bytes e são idênticos byte a byte; SHA-256 `0a877e3117fa0c1281067745d756dd0fc3057b64feeb80ae45a033417829e267`.
- O lock contém 668 pacotes, incluindo `windows-capture 2.1.0`, `uiautomation 0.25.2`, `uiautomation_derive 0.7.10`, `windows 0.62.2` e `windows-core 0.62.2`. A comparação #2051/#2053 não encontrou drift de resolução.
- Cargo.lock ainda não foi incorporado ao branch funcional; o artefato confirma uma saída idêntica em duas execuções, mas os runs ainda estão ativos. Após conclusão das CI, versionar exatamente este lockfile (sem edição manual), remover bootstrap temporário e registry-fetch/UIA 0.25.1 obsoleto e validar build/test com `--locked`.
- Em #2051, #2050/#2051 falharam em `cargo fmt` no SHA anterior `7691cce`; commit `2dc7b60b` corrigiu os diffs de rustfmt e moveu o import `PixelFormat` para `#[cfg(test)]`. Só #2052/#2053 podem validar o commit corrigido.
- A implementação WGC continua não verificada. O defeito estático no-padding, cancelamento não cooperativo e join sem deadline permanecem gates de revisão; o teste live no Windows 11 deve ser executado após build/clippy/testes.
- M0013 permanece `IN_PROGRESS`, 0/6 AC PASS, 6/6 NOT_VERIFIED. Nenhum critério é promovido com artifact/lockfile ou build sozinho.

