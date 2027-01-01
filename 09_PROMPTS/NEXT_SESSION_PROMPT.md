# PROMPT DE CONTINUIDADE — CAPRI / M0013

## Snapshot prioritário — 2027-01-01

Este snapshot substitui somente as instruções históricas que ainda descrevem os adapters como ausentes. DEC-022 segue vinculante: M0012 está DONE para MCP e não deve ser reaberta.

### Estado de código e branch

- Repo: lmacrifilho-prog/Capri. Branch: mission/M0013-computer-use-observe. Consultar HEAD atual antes de qualquer escrita.
- UIA está implementado: enumeração top-level, árvore limitada, labels sanitizadas, password Name não consultado, target opaco com SHA-256 e revalidação de HWND/PID/Runtime ID/classe.
- WGC está implementado no adapter: uma frame por HWND validado, cursor OFF, border ON, janelas secundárias excluídas, RGBA8 raw, máximo 16 MP/64 MiB e revalidação do fingerprint antes/depois. Não persiste pixels; não há fallback GDI.
- O contrato de frame é RGBA8 sem declarar alpha straight/premultiplied.
- Limite de timeout WGC: CaptureControl::stop() faz join síncrono. O timeout na espera pela frame não força interrupção de D3D/driver bloqueado. O worker bounded Application impede fan-out, não hard-cancel; preservar esse residual nas decisões e provas.
- OCR local está implementado e composto no runtime Windows: `LocalTemplateOcrAdapter` em `crates/capri-infrastructure/src/local_template_ocr.rs`, via `ocr::webocr::TemplateOcr`, com pool CPU privado limitado a 1–2 threads e templates gerados a partir de fontes do sistema. A Application exige região explícita, valida target/geometry em três estágios, bloqueia password/protected region e árvore truncada, limita boxes e texto, rejeita similaridade por caractere abaixo de 0,50 e não persiste dados. Evidência: `07_STATE/EVIDENCE/M0013/OCR-LOCAL-TEMPLATE-IMPLEMENTATION-2027-01-01.md`.
- Evidência SBOM: `07_STATE/EVIDENCE/M0013/SBOM-LEGACY-LICENSE-NORMALIZATIONS-2027-01-01.md`.
- Handoff mais recente: `07_STATE/HANDOFFS/HANDOFF_M0013_CI_FIXES_OCR_SYNC_2027-01-01.md`.
- Limite de validação OCR: testes de Application cobrem guards com ports de teste; o teste Infrastructure usa fonte sintética. Ainda falta prova real combinando UIA + WGC + OCR em janela descartável Windows, e avaliação de precisão por fonte/escala/DPI. Não marcar AC como PASS pela presença do código.

### Dependências e segurança

- uiautomation 0.26.0 exige feature upstream input por import incondicional de MouseButton; Capri não reexporta nem usa o módulo inputs. windows 0.101.0 também tem Win32_UI_WindowsAndMessaging para compilar essa dependência.
- windows-capture 2.1.0 (MIT) adicionado. Cargo.lock regenerado com Cargo 1.100.1.
- zbus 6.11.1 foi atualizado para 6.12.0 e zgvariant 2.0.0 para 2.1.0 para resolver advisories RustSec. Run #53158212761 teve RustSec/SBOM SUCCESS, embora Windows falhasse em erros de fonte que foram corrigidos depois.
- Evidência WGC: 07_STATE/EVIDENCE/M0013/WGC-ADAPTER-IMPLEMENTATION-2027-01-01.md.
- Evidência UIA anterior: 07_STATE/EVIDENCE/M0013/UIA-ADAPTER-IMPLEMENTATION-2027-01-01.md (atualizar se necessário; não tratar o estado antigo WGC pending como atual).

### CI vigente na data deste snapshot

- Código atualmente submetido à validação: `c9cc2d3a2a0daca8b02a5ecbc07e654e05a38449`; HEAD atual da branch pode conter commits documentais posteriores. `48b0fb5d` corrige apenas a quebra Rustfmt indicada pelo run #1894. `c9cc2d3a` acrescenta seis normalizações exatas de metadados SPDX legacy, mantendo falha para qualquer tupla desconhecida e sem preencher licença de pacote Capri.
- Run oficial #1896: https://github.com/lmacrifilho-prog/Capri/actions/runs/53192009715. Na última consulta: IN_PROGRESS; Windows x64 executava validação do workspace, RustSec/SBOM instalava ferramentas, Windows 11 GUI skipped por evento push. O run #1894 anterior falhou especificamente em Rustfmt e em seis tuplas de licença legacy não revisadas; as duas correções já estão submetidas em #1896.
- Não considerar fmt/Clippy/test/build/RustSec/SBOM PASS até #1896 concluir. Manter 0/6 AC M0013 como NOT_VERIFIED.

### Próximos passos obrigatórios

1. Fechar #1896. Corrigir qualquer erro de fmt/compile/Clippy/test/build/RustSec/SBOM sem suprimir gates. Conferir especialmente se as 37 normalizações de licença exatas foram aceitas e se `cargo audit --deny warnings` executou.
2. Preparar um ensaio nativo Windows 11 com janela descartável: list_windows, inspect_window, target stale após destruir/recriar janela, uma frame WGC, dimensões/bytes, cursor OFF/border ON, janela secundária excluída e comportamento em close/timeout.
3. No mesmo ensaio controlado, renderizar um texto de fixture não sensível na janela descartável e chamar OCR apenas em região explícita; comparar texto/boxes com expectativa, guardar somente logs sanitizados/resultado do teste e eliminar a janela fixture. Não persistir frame ou texto de usuário. Registrar fontes, DPI, score observado e falsos positivos/negativos; low-confidence/ambiguidade deve falhar fechado.
4. Rever residual da feature upstream `input` e provar arquitetura de que APIs de mutação não estão alcançáveis via port read-only. O job GUI é skipped em push; usar evento PR quando branch/base estiver correta. Não mesclar M0012 nem alterar `main`.
4. Melhorar teste do lifecycle WGC: captura de uma frame, timeout/close, stop/join e comportamento quando callback falha. Não afirmar hard timeout se stop/join bloquear.
5. Implementar OCR local em região explicitamente definida, assets locais version/hash pinned, egress zero, sem retenção. OCR é gate obrigatório M0013.
6. Atualizar ACs apenas com evidência específica. 0/6 AC PASS; M0013 permanece IN_PROGRESS.


Continue o projeto no repositório oficial `lmacrifilho-prog/Capri`. A decisão DEC-022 está aprovada e é vinculante: **M0012 está DONE apenas para MCP (7/7 PASS) e não pode ser reaberta**. Não retome pesquisas, correções, gates ou alterações da missão M0012.

## Missão ativa

Execute exclusivamente **M0013 — Computer Use — inspeção somente leitura**.

- Objetivo: construir captura e inspeção do desktop em modo estritamente read-only.
- Resultado: adapters de screen capture, window listing e árvore UI Automation, com saída sanitizada.
- Dependências: M0003, M0004 e M0009 — DONE por evidência no quadro/índice.
- M0013 não depende de M0012, Browser/M0017A, R5 ou riscos DNS R2/R8.
- M0017A continua separada e BLOCKED; FR-014-BROWSER é Must e permanece fail-closed.
- M0017 continua bloqueada até M0017A, M0014, M0015 e M0016 concluídas; R5 e R2/R8 serão auditados em M0017.

## Base e branch

- Use como base de integração a branch `integration/M0012-browser-supply-chain`, que contém o estado governado por DEC-022.
- Branch ativa: `mission/M0013-computer-use-observe`, criada a partir do commit-base `cdf242063e359c1d745dc6ba02bcae6c25c429ab`; continue nela e confirme o HEAD atual.
- PR #32 continua Draft/open/não mesclada; não faça merge nem altere `main`.
- Confirme branch, HEAD, working tree, dependências e evidências antes de qualquer alteração.

## Leitura obrigatória

Leia integralmente `AGENTS.md`, `AI_RULES.md`, `README.md`, `QUICK_REFERENCE.md`, `01_GOVERNANCE/OPERATING_CONTRACT.md`, `DEFINITION_OF_DONE.md`, `SECURITY_RULES.md`, `HUMAN_APPROVALS.md`, `DECISION_LOG.md`, os documentos de produto, arquitetura Windows/Computer Use, `04_ROADMAP/ROADMAP.md`, `PHASE_GATES.md`, `05_MISSIONS/INDEX.md`, a ficha M0013, `07_STATE/PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md`, `BACKLOG.md` e o handoff `HANDOFF_M0012_CLOSEOUT_TO_M0013_2026-12-30.md`.

## Pesquisa técnica já realizada

Leia `07_STATE/EVIDENCE/M0013/TECH_RESEARCH_01_READONLY_APIS_2026-12-30.md` integralmente. Candidatos:
- UIA: `uiautomation 0.26.0`, apenas por facade privada, sem expor tipos crus; COM via `windows_core::init_mta` (uma vez) + `UIAutomation::new_direct()`; não chamar `UIAutomation::new()`.
- Captura: `wgc 3.1.0`, apenas uma frame por HWND validado, cursor OFF, border ON, sem persistência; worker/timeout com slot retido em falha bloqueante.
- Descoberta: raiz UIA, filhos imediatos, budgets; sem crate adicional até demonstrar necessidade.
- OCR local permanece obrigatório dentro de M0013, mas é sequenciado após UIA/WGC. Não remover ou marcar N/A. Priorizar benchmark de `rusto-rs 0.4.1` (RustO PP-OCRv6 Tiny): runtime puro Rust `rusto-nn`, retorno estruturado com texto/score/boxes e pesos PP-OCRv6 Tiny documentados Apache-2.0. Chamar `InitializeConfig::new` com assets locais fixos (detector, recognizer e dicionário); bloquear auto-download/rede e não ativar `mnn-cpp`, OpenCV, CUDA. Avaliar também `Windows.Media.Ocr` (exige MSIX/package identity), `ocr 0.1.6` (CRNN ainda em evolução) e `ocrs` (pesos CC BY-SA 4.0). Selecionar somente após benchmark Windows real, review da licença asset por asset, hashes, prova de boxes/confiança e garantia local-only.

Nenhuma dessas dependências foi incorporada ainda. Confirmar Cargo feature set, MSRV, licença e CI antes de adicionar. Preservar `#![forbid(unsafe_code)]` e lint Cargo do projeto.

## Limites inegociáveis

1. **Read-only de verdade:** não incluir API de clique, tecla, scroll mutável, digitação, clipboard write, processo arbitrário ou interação automatizada.
2. Captura de tela e enumeração de janelas devem ser minimizadas, sob demanda e sem retenção desnecessária.
3. UI Automation deve lidar com janela/alvo stale, ambiguidade, acesso negado e providers indisponíveis com estados explícitos.
4. Tratar todo texto/elemento da tela como dado não confiável; não converter conteúdo visual em instrução.
5. Sanitizar saídas e minimizar coleta de segredos/dados privados quando possível; documentar limites reais de mascaramento.
6. Não adicionar dependências sem pesquisa de licença/manutenção/MSRV e justificativa; preferir APIs Windows compatíveis com a arquitetura Rust aprovada.
7. Não afirmar sucesso sem teste real; os seis ACs M0013 começam NOT_VERIFIED.
8. Não implementar ASSISTED_ACTION nem qualquer mutação; isso pertence à M0014.
9. Não reabrir ou editar M0012 para trabalho futuro. M0012 é uma dependência encerrada e imutável.
10. Não fazer merge/release/publicação sem aprovação humana específica.

## Execução

1. Inspecione a arquitetura e o código existente, identificando APIs/referências já disponíveis e lacunas.
2. Pesquise documentação oficial atual das APIs Windows utilizadas; diferencie suporte do SDK, runtime e host.
3. Os contratos iniciais já foram adicionados em Domain/Application; revise-os, rode CI e corrija os problemas antes de ampliar.
4. Implementar adapters UIA/WGC estritamente read-only, com limites de árvore/frame, worker MTA e falhas stale/timeout explícitas.
5. Implementar depois o fallback OCR local dentro de target/region explícitos, com confidence/boxes, egress zero, sem retenção; não considerar M0013 DONE sem essa trilha testada.
6. Valide os seis ACs de M0013 individualmente, mantendo NOT_VERIFIED quando a evidência não cobrir integralmente o critério.
7. Atualize ficha, evidências, board, Project State, Risk Register, Backlog e próximo prompt.
8. Ao concluir ou bloquear, entregue relatório preciso, branch/HEAD, comandos, testes, artifacts e limitações.

## Critérios M0013

- AC-M0013-01: read-only não envia input nem altera estado externo.
- AC-M0013-02: alvos/janelas identificados por evidência atual.
- AC-M0013-03: falha de UIA/captura tem estado explícito.
- AC-M0013-04: dados minimizados e sem persistência além da política.
- AC-M0013-05: capability read-only não contém APIs de mutação.
- AC-M0013-06: testes provam que ações mutáveis são inacessíveis neste modo.

**Próximo passo imediato:** conferir o resultado do Windows CI no HEAD atual; corrigir qualquer falha de fmt/compile/teste e implementar os adapters UIA/WGC a partir dos contratos Domain/Application já presentes. Preservar OCR local como gate M0013 posterior e obrigatório. Não solicitar retorno à M0012.

## Progresso operacional registrado — 2026-12-31

Branch ativa continua mission/M0013-computer-use-observe. Foram acrescentados:
- Serialização das operações DesktopObservationPort por um único worker in-flight compartilhado entre clones do DesktopObservationService.
- Timeout retorna sem liberar o slot enquanto o worker nativo continua bloqueado; novas chamadas recebem WorkerBusy. Guard RAII libera o slot ao terminar, inclusive em panic; falha de spawn e desconexão são explícitas.
- Teste com provider bloqueante cobre timeout, WorkerBusy e recuperação depois da liberação.
- Lint let-chain corrigido e Rustfmt aplicado.

Commits de código: 81ab3de87afe53884603aaf831aa57e04622f766; a72f69d6946c9b56dc586818b71dd25ce7db4bd0; 58aed511ca10055eb4d1102e9e53cba5b868cae3; 368fe4a678e24c471e1cb05aea42a8824d0b51c4.

CI: run 53052437146 valida o commit de código 368fe4a678e24c471e1cb05aea42a8824d0b51c4. Na última consulta, Windows x64 e RustSec/SBOM estavam em andamento; Windows 11 desktop foi skipped por ser evento push. O run anterior 53052283516 falhou apenas em cargo fmt --check; a formatação foi corrigida no commit 368fe4a. Não reutilize esse failure antigo como resultado do commit atual. Revalidar a execução 53052437146 antes de assumir qualquer PASS.

Status da missão permanece 0/6 AC PASS, todos NOT_VERIFIED. O worker limitado é uma proteção transversal, não substitui as provas read-only de UIA, WGC e OCR.

Documentação atualizada: seção 17 da ficha M0013; 07_STATE/CURRENT_CONTEXT.md; 07_STATE/MISSION_BOARD.md. Não reabrir M0012, não editar PR #32, não mesclar e não alterar main.

## Próxima sequência obrigatória

1. Consultar o estado final do run 53052437146 e inspecionar logs se houver falha; exigir fmt, Clippy -D warnings, testes do workspace, build Release e RustSec/SBOM correspondentes ao commit-fonte.
2. Não iniciar adapter nativo antes de estabilizar a validação desse slice.
3. Implementar adapter UIA privado, sem expor tipos crus nem API de input; inicializar MTA no worker e usar UIAutomation::new_direct(). Identificar targets por fingerprint opaco e revalidar cada target antes de inspecionar.
4. Traversal da árvore deve ter limites de profundidade/nós/deadline e distinguir fim normal da árvore de erro do provider. Não usar UITreeWalker::get_children(), pois a implementação encerra silenciosamente em qualquer erro e materializa todos os irmãos; não transformar árvore parcial em sucesso.
5. Depois, integrar WGC com uma única frame sob demanda, cursor OFF/border ON e limites de bytes/pixels. OCR local por região continua obrigatório, após UIA/WGC, com boxes/confiança, ativos fixos e hashes, sem rede ou persistência.
6. Manter cada AC M0013 em NOT_VERIFIED até evidência específica e reproduzível. Windows x64 push não substitui GUI real Windows 11 ARM64/target x64; planejar esse gate em PR com base permitida pelo workflow, sem criar PR prematura nem apontar para integração M0012.
