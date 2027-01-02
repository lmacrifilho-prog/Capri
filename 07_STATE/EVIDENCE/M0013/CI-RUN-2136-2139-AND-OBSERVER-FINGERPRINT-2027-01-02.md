# M0013 — CI #2136–#2139 e evidência de observação independente — 2027-01-02

## Revisão de estado e escopo

Repositório oficial: lmacrifilho-prog/Capri. Esta nota atualiza evidências do HEAD de código 895fc1a14d29e31bee701795b117f96b78de29bf; não altera código, política, permissões ou branches protegidas.

### Run #2139 — PR #42 — HEAD 895fc1a14d29e31bee701795b117f96b78de29bf

- Windows 11 Enterprise desktop / native GUI smoke: SUCCESS.
- Windows x64 MSVC / Rust 1.100.1: IN_PROGRESS no momento desta nota.
- Workspace: 135 testes do crate principal, 32 do desktop, 2 de binário e 48 de outro crate concluíram sem falha nos logs observados; build release e smoke nativo Windows 11 também avançaram.
- UIA no processo Capri: 19 elementos bounded, sem invocar APIs de input.
- Fixture nativa Win32 independente com EDIT ES_PASSWORD: 1 janela/1 controle password inspecionado; AutomationId e nome acessível redigidos.
- O monitor da fixture registrou zero mensagens de input/mutação pertencentes à lista observada; fingerprint da fixture permaneceu igual: 15d08ea167de7b4c8c5c07b436a79dd2800b5f6cb97f03c5bd2a422895c0fcf8.
- WGC opcional na mesma fixture password: um frame BGRA bounded de 446×173 (308.632 bytes), sem input APIs.
- WGC na janela Capri: um frame BGRA bounded de 1026×752 (3.086.208 bytes).
- O script separa o processo de observação UIA/WGC dos processos posteriores de screenshot, resize/DPI e navegação. O smoke de navegação não clica aprovação, rejeição, retomada ou ações de ferramentas.

Limites: o monitor subclassifica apenas as mensagens Win32 declaradas e observa a janela fixture e o EDIT; não é um contador universal de eventos do Windows. Não existe ainda um teste de calibração positivo que injete uma mutação conhecida antes de zerar o contador. O fingerprint da fixture exclui deliberadamente o conteúdo do campo EDIT e registra apenas metadados/comprimento. Não inferir prova absoluta de ausência de todas as mutações transitórias.

### Runs relacionados

- #2138, push do mesmo HEAD 895fc1a14d29e31bee701795b117f96b78de29bf: Windows x64 IN_PROGRESS; job Windows 11 ignorado pelo desenho do workflow.
- #2136, PR #43, HEAD 37518802c560b861fd170606b363a80c8ca4ef17: Windows 11 SUCCESS, Windows x64 IN_PROGRESS na última consulta.
- #2135, push do HEAD #43: Windows x64 SUCCESS; Windows 11 ignorado por desenho.
- #2137, PR #44, HEAD 7fb4928b4019f3d3e252d113f8ab6684c1e55bad: Windows x64 e Windows 11 SUCCESS.
- #2134, PR #42 em HEAD anterior 5c94b6de0fc92e2238c76265e0d66328f423039e: Windows x64 e Windows 11 SUCCESS.
- #2124, PR #45 em HEAD anterior 591a2dd80d477724057f2ab6165868a705effcea: Windows x64 e Windows 11 SUCCESS. Artefato 18474748761 (capri-readonly-observer-state-53319686638) continha fingerprint before/after idêntico e sem alteração do tick global de última entrada durante 45.547 ms de UIA + WGC. Esse artefato é de uma revisão anterior e não deve ser confundido com validação da integração combinada.

## Decisões dos critérios e riscos

- AC-01: NOT_VERIFIED. O fingerprint externo do processo Capri do run #2124 é corroborativo e de revisão anterior; o HEAD atual acrescenta uma fixture Win32 com estado e mensagens monitoradas, mas o escopo do monitor é finito e não tem calibração positiva. Reconciliar as duas camadas em uma única revisão e reforçar a instrumentação antes de promover.
- AC-04: NOT_VERIFIED. Testes GPUI de clear, saída da rota e Drop da raiz passaram no run #2136 Windows 11; o teste complementar de saída da rota também verifica cancelamento e incremento do request id. Ele não injeta uma conclusão assíncrona atrasada. Ausência instrumentada de logs/stores/provider e cópias internas GPUI ainda não foi demonstrada.
- R5: MITIGATED (fixture real Windows 11). O controle nativo ES_PASSWORD foi classificado como password, labels suprimidos, UIA/WGC exercitados na fixture e log de mensagens monitoradas vazio no run #2139. Isso não comprova ausência de todos os canais de retenção/vazamento.
- R7: OPEN. Cargo gerou lock de 169.346 bytes, 668 entradas [[package]], SHA-256 b2beb757ebcde383dbd0c20362083458217e9b3bf53b3ddc7c970ba72fd1bad5. O Cargo.lock versionado continua antigo (blob 83832c1fe15e560e3afb21d27687bde8863abc75, 163.682 bytes) e o workflow ainda faz cargo generate-lockfile temporário antes de checar --locked; CI verde não valida o lock comprometido.
- R9: OPEN. O SBOM #44 permanece limitado à subárvore windows-capture 2.1.0; auditoria completa de licenças, advisories, manutenção/proveniência e SBOM do workspace ainda pendente.
- R11: OPEN. O teto no callback não controla a recriação interna do WGC FramePool antes do callback. CR-0001 continua proposta sem aprovação; nenhuma alteração de dependência/vendor é autorizada por esta nota.

M0013 continua IN_PROGRESS, 4/6 AC PASS, 0 FAIL, 2 NOT_VERIFIED. Todos os PRs relacionados permanecem Draft e sem merge. A CI x64 de #42/#43 ainda não tinha conclusão na hora da atualização.
