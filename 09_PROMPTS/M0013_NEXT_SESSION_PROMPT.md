# Continuidade do Capri — M0013 — 2027-01-02

## Fonte de verdade e identidade remota

- Repositório exclusivo: https://github.com/lmacrifilho-prog/Capri
- Branch de trabalho: `mission/M0013-uia-read-only-inspection`
- HEAD documental observado: `ebc190314e58fa2b5d05981c1ec83b263809aca8` (`docs(M0013): record CI 2077 and CR-0001 pending approval`).
- Último SHA de código validado: `d9eb02b087f00cc87e6946ae8254b692e7a89b9b`.
- `main`: `4940282a88f95b113654cf379df26d96cdd484f2`, inalterada.
- PR #42: aberta, Draft, não mesclada; base `mission/M0013-computer-use-read-only-isolated` (`246057218530243df0738c1962e5cb8cd51e60cf`).
- O compare entre `d9eb02b` e `ebc1903` mostra somente alterações Markdown/evidências; nenhum código, manifest ou workflow mudou nesse intervalo.
- Não consultar nem usar `macrifilho13-netizen/Capri`.

## CI — estado atual, sem transferir evidência entre SHAs

- PR CI #2067 / run `53309162611`: **SUCCESS 2/2**, exatamente no SHA de código `d9eb02b`. Windows x64 e Windows 11 GUI passaram.
- Push CI #2066 / run `53309155496`: Windows x64 SUCCESS; GUI skipped por ser evento push.
- PR CI #2077 / run `53312682477`, SHA `948c539`: **CANCELLED** antes de concluir. O smoke WGC/UIA Windows 11 não foi executado; não usar como PASS.
- PR CI #2078 / run `53313570815`, HEAD documental `ebc1903`: **IN_PROGRESS** na última consulta (2027-01-02, 14:54 UTC). Reconsultar run, jobs e logs antes de qualquer conclusão. Não cancelar nem iniciar uma nova execução desnecessariamente.
- Os resultados #2066/#2067 continuam válidos apenas para o SHA `d9eb02b`; como as mudanças posteriores são Markdown-only, o código permanece idêntico, mas aguardar a execução atual para validar o HEAD de PR.

## Estado de missão e critérios

M0013 — Computer Use — inspeção estritamente somente leitura: **IN_PROGRESS, 4/6 AC PASS, 0 FAIL, 2 NOT_VERIFIED**.

- PASS: AC-M0013-02, AC-M0013-03, AC-M0013-05, AC-M0013-06.
- NOT_VERIFIED: AC-M0013-01 (falta fingerprint do estado da fixture antes/depois e event log independente demonstrando zero input/mutação) e AC-M0013-04 (falta prova end-to-end de retenção efêmera, ausência de persistência/egress/logging e contrato de handoff GPUI/model).
- Fichas: `07_STATE/EVIDENCE/M0013/AC-M0013-01.md` a `AC-M0013-06.md`.
- Dependências M0003, M0004 e M0009 continuam DONE. M0012 não é dependência de M0013. Não reabrir missões concluídas.

## Já entregue — não repetir

- Worker COM MTA isolado, fila bounded e distinção Busy/WorkerUnavailable.
- Inspeção UIA ao vivo limitada a 19 elementos; WGC ao vivo com um frame BGRA8 1026×752 / 3.086.208 bytes.
- Observer read-only separado de processos posteriores de screenshot/navegação; nenhuma API de input é invocada no observer.
- Guard arquitetural e superfície read-only sem módulos/métodos de mutação, foco ou eventos públicos.
- R10: cópia BGRA row-by-row com checked arithmetic e testes tight/padded/truncated.
- CI #2066/#2067 e evidências específicas já registradas.
- Não alegar foreground activation; o runner Windows 11 não a concedeu, e as capturas de screenshot usaram HWND validado/PrintWindow.

## Riscos e gates ainda abertos

- **R5 — fixture password:** os gates de código impedem a leitura de AutomationId/Name quando `is_password` é true e os testes unitários contam chamadas; falta fixture Windows ao vivo com controle password real.
- **R7 — Cargo.lock:** o lock versionado continua antigo (blob `83832c1fe15e560e3afb21d27687bde8863abc75`, 163.682 bytes). O Cargo gerou artefato autenticado em CI #2067 de 169.346 bytes, SHA-256 `0a877e3117fa0c1281067745d756dd0fc3057b64feeb80ae45a033417829e267`. Não editar versões/checksums manualmente. O workflow ainda gera lock temporário; para fechar R7, incorporar o arquivo exato gerado pelo Cargo e validar uma execução integral que use o lock versionado com `--locked`, sem bootstrap temporário.
- **R9 — supply chain:** auditoria completa da árvore transitiva, origem, licenças, manutenção, advisories e SBOM não concluída. A contagem de pacotes do lock é inventário, não uma auditoria.
- **R11 — WGC FramePool:** `windows-capture = 2.1.0` consulta `ContentSize` e chama `FramePool::Recreate` antes do callback Capri; a validação no callback não limita essa recriação interna. R11 permanece OPEN.
- **CR-0001:** proposta em branch separada `change/CR-0001-bounded-wgc-framepool`, commit `6f26c79c715b01c7a4b566d6ca6fcac97b1b8071`; status PROPOSED, aguardando aprovação humana explícita. A proposta prevê vendor local da versão 2.1.0 e guard antes de Create/Recreate. Não contém implementação e não autoriza alteração de dependência. Não implementar R11, vendor/fork ou substituição do backend antes da aprovação da CR e revisão R9.
- **AC-01:** fixture deve registrar fingerprint/estado externo e event log antes/depois; confirmar identidade do alvo e zero eventos de input/mutação durante enumeração, UIA e WGC.
- **AC-04:** demonstrar lifecycle efêmero e ausência de cópias em stores/logs, persistência ou egress; tratar observações como dados não confiáveis. Não presumir que ausência de repositório no serviço prova ausência de retenção no consumidor.

## Sequência recomendada para a próxima execução

1. Reconsultar HEAD de branch, PR #42, `main`, CI #2078 e jobs; conferir que nenhum commit concorrente avançou.
2. Resolver R7 com o Cargo.lock autêntico de #2067 e validar o fluxo `--locked` com o arquivo versionado. Manter a execução atual intacta; coordenar alteração posterior somente após #2078 terminar.
3. Concluir auditoria R9 com inventário completo, licenças, proveniência, manutenção, advisories e SBOM; registrar limitações em vez de declarar PASS sem ferramentas/evidência.
4. Trabalhar nas fixtures independentes para AC-01, AC-04 e R5, sem ampliar capability nem persistir/transportar conteúdo observado.
5. Retomar R11 somente após aprovação explícita de CR-0001. Se aprovada, seguir estritamente os limites e testes da CR; caso contrário, manter WGC em estado explícito sem alegar teto para a alocação interna.
6. Atualizar individualmente evidências/board/riscos e os prompts com SHAs e runs exatos. Não promover AC sem prova direta.

## Restrições obrigatórias

- Preservar Rust + GPUI, arquitetura em camadas e Policy Engine autoritativo.
- Manter deny-by-default, least privilege, fail-closed, limites de tamanho/tempo/concorrência e opções de captura obrigatórias.
- Não introduzir first-party `unsafe`; os crates Capri próprios mantêm `forbid(unsafe_code)`. O vendor UIA contém unsafe COM herdado do upstream, confinado a Infrastructure; não declarar o repositório inteiro livre de unsafe.
- Não habilitar scripts arbitrários nem expor mouse, teclado, foco, Invoke, Select, SetValue ou qualquer operação mutável no modo OBSERVE.
- Não enfraquecer guards, testes, privacidade de password ou opções WGC.
- Não reabrir missões concluídas.
- Não alterar `main`, fazer merge, publicar, mudar acesso/branch protection ou retirar PR #42 de Draft sem autorização explícita.
- Antes de cada escrita, reconsultar branch HEAD e blob SHA; preservar commits concorrentes e nunca trabalhar fora de `lmacrifilho-prog/Capri`.


## Errata — conclusão da CI #2078 (2027-01-02)

- A consulta final ao GitHub confirmou que PR CI #2078 / run `53313570815`, no HEAD `ebc190314e58fa2b5d05981c1ec83b263809aca8`, terminou **CANCELLED** em 14:56:46 UTC.
- Windows x64 foi cancelado durante o bootstrap temporário do Cargo.lock; a validação posterior de workspace/lifecycle foi pulada. Windows 11 foi cancelado durante build/test; o smoke UIA/WGC foi **skipped**. O erro de upload do screenshot é consequência de o artefato não ter sido produzido; não classificar o run como falha de código nem como sucesso.
- #2077 também permanece CANCELLED. A última CI completa 2/2 continua sendo #2067 / run `53309162611`, SHA de código `d9eb02b087f00cc87e6946ae8254b692e7a89b9b`.
- Estado remoto desta errata: branch M0013 em `93f7f6809ba8d738fab5dc06fe84d8ecda5da7c6`; `main` em `4940282a88f95b113654cf379df26d96cdd484f2`; PR #42 aberta/Draft, sem merge. Commits após `d9eb02b` são apenas Markdown/evidências; o código validado permanece idêntico, mas é necessária nova CI completa para confirmar o HEAD de PR depois da sequência de cancelamentos.
- M0013 continua `IN_PROGRESS`, 4/6 AC PASS, 0 FAIL, 2 NOT_VERIFIED. CR-0001 continua PROPOSED, sem aprovação; R5/R7/R9/R11 permanecem abertos.
- Nenhum código, dependência, workflow, acesso, branch protection, `main` ou estado Draft foi alterado por esta errata.


## Estado atual após integração GPUI — 2027-01-02

- HEAD de código/documentação: 59f85629f408e668f04b04831e92424cdc4737db; main permanece 4940282a88f95b113654cf379df26d96cdd484f2; PR #42 aberta/Draft, sem merge.
- Foi integrada uma rota GPUI OBSERVE com enumeração/inspeção UIA explícitas, background executor, timeout de 10 s, cancelamento por contexto, request ID para descartar resultados obsoletos e limpeza ao sair/limpar.
- A tela não chama capture_window, não apresenta preview e não envia observações ao modelo/provider. AC-04 continua NOT_VERIFIED; ficha atualizada em 07_STATE/EVIDENCE/M0013/AC-M0013-04.md.
- A revisão apontou que falta cancelamento explícito em Drop da view e testes GPUI de lifecycle/egress. Não presumir que timeout ou texto informativo na tela provem ausência de cópias em logs/stores.
- CI #2101 push / run 53315843647 e #2102 PR / run 53315849790 no SHA atual estavam IN_PROGRESS. #2099/#2100 falharam exclusivamente em Rustfmt; commit 59f8562 aplicou os diffs exatos em apps/capri-desktop/src/lib.rs e crates/capri-application/src/lib.rs. Reconsultar a CI e não assumir PASS.
- Placar permanece **4/6 AC PASS, 0 FAIL, 2 NOT_VERIFIED**. R5/R7/R9/R11 permanecem abertos; CR-0001 está PROPOSED e aguarda aprovação.
- Próximo incremento recomendado após CI verde: adicionar cancelamento no teardown da view e testes GPUI de clear/route exit/stale result. Só depois integrar captura visual ao GPUI e validar consumo efêmero; sem enviar pixels/labels ao provider por padrão.


## Errata — estado remoto em 2027-01-02, HEAD 5180eef

- Repositório exclusivo: `lmacrifilho-prog/Capri`. Branch `mission/M0013-uia-read-only-inspection` em `5180eefca0fcfab56f1a1bce0571f3cdd0715b31`; `main` inalterada em `4940282a88f95b113654cf379df26d96cdd484f2`. PR #42 está aberta/Draft, base `mission/M0013-computer-use-read-only-isolated`; não mesclar nem mudar status.
- Commit #5180eef acrescentou `Drop for CapriRootView` que cancela cooperativamente o contexto de observação pendente, desvinculou composição do observer read-only da disponibilidade do storage de perfis e incluiu zeroização best-effort dos buffers String próprios de `WindowSnapshot` e `AutomationElementSnapshot`. Não declarar limpeza forense nem cobertura de cópias em clones, GPUI, COM, WGC, logs ou provider.
- ACs continuam **4/6 PASS**: AC-02/03/05/06 PASS; AC-01/04 NOT_VERIFIED. AC-04 precisa de teste real de destruição da view com chamada pendente e instrumentação de ausência de retenção em logs/stores/provider. GPUI ainda não chama `capture_window`, não mostra preview e não transfere observação ao modelo.
- CI no SHA exato `5180eef`: #2107 push / run `53316483180` e #2108 PR / run `53316489068`. Na última consulta ambos IN_PROGRESS em Bootstrap `Cargo.lock` temporário no job Windows x64; o Windows 11 no #2108 estava em build/teste, com smoke UIA/WGC pendente. O job Windows 11 do push #2107 é skipped por desenho. Reconsultar runs/jobs/logs e só tratar como validado se o Windows x64 passar e o smoke UIA/WGC do #2108 realmente executar e passar.
- Runs #2104/#2105 no SHA `f47114c` foram CANCELLED; #2101 falhou na checagem arquitetural porque a view ainda referenciava `capri_domain::`; #2102/#2103 cancelados. O commit `f47114c` moveu os tipos para a fachada `capri_application::computer_use`; confirmar por CI atual.
- PR #43 continua Draft, HEAD observado `acedfceef5c44908871164395ff483657c87e80e`, base obsoleta `9846554e643945c2d8ae6787c4048920c69c5ad7`, dirty. PR #44 continua Draft, HEAD observado `d4797cfa38eeae809c2c497107ce1c546fb1f672`, base obsoleta `e004f188a6718003aa61ce51f0a1c61e23760c8c`. Não rebasear/retargetear/mesclar/fechar sem autorização.
- SBOM CycloneDX 1.5 do HEAD #5180eef: 33 componentes, 34 dependency nodes, 57 edges, sem refs não resolvidas ou duplicadas. Escopo limitado ao subgrafo `windows-capture 2.1.0`; licenças ausentes e `cargo-audit` não executado. R9 permanece OPEN.
- Riscos abertos: R5 fixture password, R7 atualizar o Cargo.lock com o artefato exato gerado pelo Cargo e retirar bootstrap temporário para usar lock versionado com `--locked`, R9 auditoria completa e SBOM de workspace, R11 `FramePool::Recreate` antes do callback. CR-0001 continua PROPOSED, sem aprovação para vendor/fork ou alteração de backend WGC.
- Próximos passos: concluir e inspecionar #2107/#2108; obter o artefato Cargo.lock somente após conclusão; depois tratar R7; construir testes GPUI de teardown e provas AC-01/AC-04 sem ampliar capability; completar R5/R9; só retomar R11 após aprovação explícita da CR-0001.


---

## Correção de continuidade — resultado CI #2121 (2027-01-02)

Este bloco substitui qualquer snapshot anterior que indique HEAD de código `5180eef` ou CI #2107/#2108 em andamento.
- HEAD de código validado: `23eeb3d99b6cb2f47d4d1cb0bb0f19d53df6ede8`.
- Runs: #2120 / `53319410787` push SUCCESS; #2121 / `53319415178` PR 2/2 SUCCESS.
- PR #42 aberta/Draft, base `mission/M0013-computer-use-read-only-isolated`; `main` inalterada `4940282a88f95b113654cf379df26d96cdd484f2`.
- Desktop GPUI 32/32; clear, route exit e root-view destruction cancellation passaram. UIA live 19 elementos; WGC live frame 1026×752 BGRA8; observador separado de screenshots/navegação e sem input.
- M0013 permanece 4/6 PASS, 2/6 NOT_VERIFIED. AC-01 precisa fingerprint/event log independente; AC-04 precisa instrumentação de ausência de persistência/log/store/egress.
- R5 (password fixture), R7 (lockfile versionado), R9 (auditoria transitiva) e R11 (WGC FramePool) continuam OPEN. CR-0001 PROPOSED e sem aprovação; não alterar backend WGC.
- Próximo passo: baixar/localizar o artefato Cargo.lock gerado pela CI #2121 (ou #2120), conferir byte count/SHA-256 e então validar lock versionado com `--locked`. Não editar checksum/versões manualmente.
- Relatório e handoff: `07_STATE/EVIDENCE/M0013/CI-RUN-2120-2121-2027-01-02.md`, `07_STATE/HANDOFFS/HANDOFF_M0013_CI_2121_2027-01-02.md`.
