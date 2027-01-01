# M0013 — Computer Use — inspeção somente leitura

**Fase:** P04  
**Ordem:** 12  
**Estado inicial:** `BLOCKED`  
**Estado atual:** `IN_PROGRESS` — branch `mission/M0013-computer-use-observe`; HEAD documental `4563e421815a597e9dabc6a23aa599d6b31b1c42`; HEAD de código em validação `97ff32c36dcb4cd877bb9d21003e75afee8e64f4`; 0/6 AC PASS, todos NOT_VERIFIED. M0003, M0004 e M0009 estão `DONE` por evidência; esta missão não depende de M0012.  
**Dependências:** M0003, M0004, M0009  
**Peso inicial:** 1 unidade no roadmap documental.

## 1. Objetivo

Construir captura e inspeção do desktop em modo estritamente read-only.

## 2. Resultado esperado

Adapters de screen/window/accessibility com capability read-only e relatório sanitizado.

## 3. Por que esta missão existe

Esta missão transforma uma parte do roadmap em resultado verificável. Ela não autoriza executar trabalho de missões futuras. O foco é produzir a menor entrega completa que satisfaça os requisitos associados, mantenha a arquitetura e reduza os riscos descritos.

## 4. Entradas obrigatórias

- `AI_RULES.md` e `AGENTS.md`.
- `01_GOVERNANCE/OPERATING_CONTRACT.md`, `DEFINITION_OF_DONE.md`, `SECURITY_RULES.md`, `HUMAN_APPROVALS.md`.
- `02_PRODUCT/PRODUCT_VISION.md`, `V1_SCOPE.md`, `REQUIREMENTS.md`, `ACCEPTANCE_TRACEABILITY.md`.
- `03_ARCHITECTURE/ARCHITECTURE_PRINCIPLES.md` e documentos do domínio correspondente.
- `04_ROADMAP/ROADMAP.md` e `PHASE_GATES.md`.
- `07_STATE/PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md`.
- Entregáveis/evidências de todas as dependências: M0003, M0004, M0009.

## 5. Tarefas detalhadas

1. Definir contratos screen capture, window listing e árvore UI.
2. Implementar adapter Windows UI Automation de leitura em worker COM MTA dedicado.
3. Implementar captura WGC de uma frame por HWND já identificado e revalidado.
4. Resolver janela/processo e lidar com elemento stale/ambíguo; impor budgets de nós, profundidade, pixels, bytes e timeout.
5. Implementar fallback OCR estritamente local e condicionado: somente região explícita de janela já validada, quando UIA estiver ausente ou semanticamente insuficiente; incluir bounding boxes/confiança, sem egress, sem retenção e com bloqueio para ambiguidade/baixa confiança/UAC/secure desktop/password fields.
6. Minimizar captura e retenção; mascarar dados sensíveis quando possível.
7. Expor observações ao modelo como dados não confiáveis.
8. Adicionar capability read-only sem ações de mutação.
9. Criar testes que comprovem ausência de clique/tecla/side effect.

## 6. Limites e não objetivos

- Não implementar escopo pertencente a outra missão.
- O fallback OCR local é parte do escopo M0013, conforme `03_ARCHITECTURE/COMPUTER_USE_ARCHITECTURE.md`; não remover, substituir por N/A ou adiar para fora da missão sem CR. Deve ser implementado depois de UIA/WGC e somente para regiões explicitamente solicitadas.
- Não alterar baseline, arquitetura, permissões ou dependências críticas sem registrar decisão/CR.
- Não presumir que API, versão ou serviço funciona sem verificar fonte oficial e testar.
- Não descartar alteração preexistente do usuário.
- Não transformar protótipo, mock ou stub em alegação de funcionalidade pronta.
- Operações externas, destrutivas, privilegiadas, push, merge e publicação seguem `HUMAN_APPROVALS.md`.
- Se o estado real contradisser o plano, documentar a divergência e solicitar decisão apenas se irreversível/material.

## 7. Entregáveis

- Artefato funcional/documental correspondente ao resultado esperado.
- Testes e validações criados/ajustados dentro do escopo.
- Documentação técnica e de uso pertinente.
- Evidência por critério em `07_STATE/EVIDENCE/` ou local rastreável no repo.
- Relatório de execução atualizado neste arquivo.
- Atualização do estado, board, riscos, backlog e próximo prompt.

## 8. Critérios de aceitação

- [ ] **AC-M0013-01:** Modo read-only não envia input nem altera estado externo.
  - Evidência: `07_STATE/EVIDENCE/M0013/AC-M0013-01.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0013-02:** Alvos e janelas são identificados por evidência atual.
  - Evidência: `07_STATE/EVIDENCE/M0013/AC-M0013-02.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0013-03:** Falha de UIA/captura/OCR resulta em estado explícito, sem fallback permissivo.
  - Evidência: `07_STATE/EVIDENCE/M0013/AC-M0013-03.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0013-04:** Dados coletados (UIA, imagens e OCR) são minimizados, locais e não persistidos além da política.
  - Evidência: `07_STATE/EVIDENCE/M0013/AC-M0013-04.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0013-05:** Capability read-only não contém APIs de mutação.
  - Evidência: `07_STATE/EVIDENCE/M0013/AC-M0013-05.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0013-06:** Testes provam que ações mutáveis são inacessíveis neste modo.
  - Evidência: `07_STATE/EVIDENCE/M0013/AC-M0013-06.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.

## 9. Plano de validação

- Validar cada entregável contra critério associado.
- Executar testes pertinentes em ambiente identificado; não substituir teste real por afirmação.
- Cobrir fluxo positivo, negativo, limites, timeout/cancelamento e regressão quando aplicável.
- Registrar comandos exatos, exit code e resumo de saída; sanitizar dados.
- Se o recurso depender de serviço/credencial indisponível, registrar `NOT_VERIFIED` e impacto.

## 10. Riscos e bloqueios específicos

| ID | Risco | Impacto | Mitigação/evidência | Estado |
|---|---|---|---|---|
| M0013-R1 | Premissa ou dependência técnica divergente do estado real | Pode invalidar implementação | Confirmar em fonte oficial e ambiente real antes da decisão | OPEN |
| M0013-R2 | Evidência incompleta | Falsa conclusão | Manter AC como `NOT_VERIFIED` até validação | OPEN |

## 11. Relatório de execução

### Atualização de implementação — 2027-01-01

- **Ambiente:** alterações aplicadas por GitHub API diretamente na branch de missão; container atual sem `cargo`, `rustc` ou PowerShell local.
- **Repo/branch/HEAD:** `lmacrifilho-prog/Capri`, `mission/M0013-computer-use-observe`, `97ff32c36dcb4cd877bb9d21003e75afee8e64f4`.
- **Resumo:** o fallback OCR exige `OcrFallbackReason::NoAccessibleNameInRegion`; Application valida árvore não truncada, ausência de nós UIA nomeados não-raiz na região e revalida após OCR. É obrigatório um `OcrFallbackAuditPort`; auditoria SQLite schema v3 persiste apenas timestamp e código fixo. Falha de auditoria impede OCR. A razão é intencionalmente estreita: o snapshot atual consulta `Name`, não `TextPattern`/`ValuePattern`, portanto R3 continua aberto.
- **Arquivos alterados:** `crates/capri-domain/src/computer_use.rs`; `crates/capri-application/src/computer_use.rs`; `crates/capri-application/src/lib.rs`; `crates/capri-infrastructure/src/sqlite_tool_audit_sink.rs`; `apps/capri-desktop/src/main.rs`; workflow `.github/workflows/windows-ci.yml` (seletor exato pacote+versão).
- **Commits:** `9f5ec051` (cargo tree pacote+versão); `c3ad4b7` (reason/audit/schema v3/tests); `fce9b19` (audit no worker bounded); `9bfd807` (rustfmt); `97ff32c` (NoAccessibleName + checksum).
- **Testes adicionados, ainda não confirmados:** justificativa UIA existente bloqueia OCR; sink de auditoria indisponível bloqueia OCR; fluxo positivo exige registro; SQLite persiste apenas timestamp+reason code e verifica colunas da tabela.
- **Validação observada:** CI #1927 no commit intermediário `c3ad4b7` chegou a `cargo fmt --check` e falhou por formatação; não chegou a Clippy ou testes. #1928 foi cancelada; #1929 estava em execução no SHA anterior `9bfd807`, não valida o HEAD `97ff32c`. O novo run para HEAD atual precisa confirmar fmt/Clippy/testes/build/RustSec/SBOM. Não houve teste local.
- **Critérios:** 0/6 PASS; 0 reprovados; 6 NOT_VERIFIED.
- **Riscos residuais:** TextPattern/ValuePattern não cobertos; engine `ocr 0.1.6` ainda apresenta seis advisories RustSec; fontes/DPI sem benchmark; timeout WGC não hard-cancel; feature upstream UIA `input` ainda compilada; nenhum ensaio end-to-end Windows 11.
- **Decisões/CRs:** nenhuma nova decisão de produto/escopo; DEC-022 e limites read-only permanecem vinculantes.
- **Estado proposto:** `IN_PROGRESS`; não concluir nem promover ACs.


## 12. Encerramento

Aplicar DoD. Só alterar estado para `DONE` após todos os AC obrigatórios estarem `PASS` ou `N/A_APPROVED`, entregáveis revisados e riscos críticos resolvidos/aceitos. Se houver critério em aberto, estado permanece `IN_PROGRESS`, `IN_REVIEW` ou `BLOCKED`. Atualizar `07_STATE/PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md`, `BACKLOG.md` e `DECISION_LOG.md` quando aplicável.

## 13. Prompt de execução

> ## Prompt autocontido para executar M0013

Você é o agente de desenvolvimento da Capri. Antes de atuar, leia `README.md`, `AGENTS.md`, `AI_RULES.md`, `QUICK_REFERENCE.md`, `01_GOVERNANCE/OPERATING_CONTRACT.md`, `01_GOVERNANCE/DEFINITION_OF_DONE.md`, `01_GOVERNANCE/SECURITY_RULES.md`, `01_GOVERNANCE/HUMAN_APPROVALS.md`, `01_GOVERNANCE/DECISION_LOG.md`, `02_PRODUCT/PRODUCT_VISION.md`, `02_PRODUCT/V1_SCOPE.md`, `02_PRODUCT/REQUIREMENTS.md`, `03_ARCHITECTURE/ARCHITECTURE_PRINCIPLES.md`, `04_ROADMAP/ROADMAP.md`, `07_STATE/PROJECT_STATE.md`, `07_STATE/MISSION_BOARD.md` e esta missão integralmente.

Confirme repo/branch/commit/working tree e que dependências (M0003, M0004, M0009) estão `DONE` com evidências. Execute exclusivamente **M0013 — Computer Use — inspeção somente leitura**. Objetivo: Construir captura e inspeção do desktop em modo estritamente read-only. Resultado esperado: Adapters de screen/window/accessibility com capability read-only e relatório sanitizado. Siga tarefas, limites e ACs. Não invente estado, APIs, comandos ou resultados. Faça mudanças incrementais e preserve trabalho existente. Para tecnologias mutáveis, consulte a documentação oficial da revisão realmente usada. Não faça merge/publicação/ação sensível sem aprovação humana. Ao terminar, valide cada AC, atualize estado/board/risco/backlog/decisões, preencha este relatório e escreva o próximo prompt em `09_PROMPTS/NEXT_SESSION_PROMPT.md`. Apresente resumo, evidências, testes e limitações. Se bloqueado, pare no limite seguro e registre o próximo passo específico.


## 14. Início operacional — 2026-12-30

- Base de trabalho: branch `integration/M0012-browser-supply-chain`, HEAD-base `cdf242063e359c1d745dc6ba02bcae6c25c429ab`, contendo a governança DEC-022.
- Branch ativa: `mission/M0013-computer-use-observe`.
- Dependências M0003, M0004 e M0009 confirmadas como DONE no índice/board/evidências; M0012 não é dependência funcional ou de trabalho desta missão.
- Estado inicial de execução: IN_PROGRESS; seis ACs permanecem NOT_VERIFIED (0/6 PASS).
- Nenhuma implementação foi alterada no ato de criação da branch. Próxima atividade naquele momento: inspecionar arquitetura Windows/Computer Use e código existente antes de selecionar APIs/dependências.


## 15. Relatório de pesquisa técnica — 2026-12-30

Foi criada a evidência `07_STATE/EVIDENCE/M0013/TECH_RESEARCH_01_READONLY_APIS_2026-12-30.md`.

Resultados:
- UIA via `uiautomation 0.26.0`: candidato, mas com feature/import issue e construtor `new()` que não demonstra pareamento de COM. A pesquisa identificou uma abordagem de MTA (`windows_core::init_mta` uma vez + `new_direct`) e a necessidade de esconder toda a dependência atrás de DTOs read-only.
- WGC via `wgc 3.1.0`: candidato para frame único por HWND, cursor desativado e indicador de captura do Windows ativado. O iterador pode bloquear; timeout de chamador deve manter slot ocupado enquanto worker continuar ativo.
- A raiz UIA será a primeira opção para descobrir janelas top-level; não adicionar outra crate de enumeração sem lacuna comprovada.
- OCR local é fallback obrigatório de M0013, não incluído no primeiro incremento. Será implementado depois de UIA/WGC quando existir lacuna UIA reproduzível; somente em região explícita de target já validado, com boxes/confiança, local-only e sem retenção. Motor ainda não selecionado; benchmark RustO PP-OCRv6 Tiny priorizado. Nenhum motor/dependência OCR foi integrado.
- Ainda não há dependência nativa/OCR integrada. Os contratos Domain/Application read-only foram adicionados; CI Windows está em validação. Todos os seis ACs continuam NOT_VERIFIED.

**Próximo passo técnico:** confirmar APIs e contratos públicos com uma compilação Windows mínima, adicionar somente DTOs/ports read-only, depois adicionar os dois adaptadores candidatos com limites, sanitização, stale target e worker budget. Executar CI Windows x64 e Windows 11 ARM64 antes de promover qualquer AC.


## 16. Correção de escopo OCR — 2026-12-30

A leitura integral de `03_ARCHITECTURE/COMPUTER_USE_ARCHITECTURE.md` confirmou que o fallback OCR local em região explicitamente delimitada já pertence à missão M0013. A seção 15 foi corrigida: OCR não está fora de escopo, não pode ser removido/N/A e é gate obrigatório para DONE. Ordem: primeiro UIA/WGC; depois OCR quando existir lacuna UIA reproduzível. Requisitos: local-only, target já identificado/revalidado, região explícita, texto/boxes/confiança como dado não confiável, falhar em ambiguity/low-confidence/protected surfaces, sem envio remoto e sem retenção.

Pesquisa comparativa inicial:
- `Windows.Media.Ocr`: fornece lines/words e posição, mas só é suportada em desktop apps com package identity MSIX; M0018 ainda não decidiu o formato.
- `ocr 0.1.6`: código Apache-2.0 e puro Rust; o CRNN bundled é reconhecido pelo próprio upstream como necessitando de checkpoints mais treinados. Precisa benchmark de interface real e conferência da licença do modelo exato.
- `ocrs`: o repo de modelos agora publica LICENSE.md; código MIT/Apache, pesos CC BY-SA 4.0. Essa obrigação de licença dos pesos exige avaliação de distribuição; não é uma licença ausente.
Nenhum motor foi selecionado/adicionado. Os seis ACs seguem NOT_VERIFIED.

## 17. Orçamento do worker de observação — 2026-12-31

A camada Application passou a serializar as operações do DesktopObservationPort por um único worker in-flight compartilhado entre cópias de DesktopObservationService.

- list_windows, inspect_window e capture_window executam fora da thread chamadora, com timeout validado.
- Se a chamada exceder o timeout do chamador, o resultado é ObservationFailure::Timeout, mas o slot permanece ocupado até o worker realmente terminar. Chamadas concorrentes/repetidas recebem WorkerBusy; não há criação ilimitada de workers quando um provider nativo fica bloqueado.
- Um guard RAII libera o slot na saída do worker, inclusive em panic. Panic/desconexão retorna ProviderFailure; falha ao criar thread retorna Unavailable.
- Foi adicionado teste negativo com provider bloqueante para provar timeout, retenção do slot, WorkerBusy e recuperação após liberação.
- Foi corrigido o let-chain apontado pelo Clippy e aplicado Rustfmt no módulo.

Evidência de código: commits 81ab3de87afe53884603aaf831aa57e04622f766, a72f69d6946c9b56dc586818b71dd25ce7db4bd0, 58aed511ca10055eb4d1102e9e53cba5b868cae3 e 368fe4a678e24c471e1cb05aea42a8824d0b51c4 na branch mission/M0013-computer-use-observe.

Validação CI: workflow 53052437146 foi iniciado para o commit 368fe4a678e24c471e1cb05aea42a8824d0b51c4; no momento deste registro, os jobs Windows x64 e RustSec/SBOM permanecem em execução. O job de desktop Windows 11 não roda no evento push. Portanto, nenhum PASS funcional ou AC M0013 é inferido deste incremento.

Limite atual: a alteração protege a concorrência e o timeout na camada de aplicação; não implementa UIA, WGC nem OCR. Os seis ACs M0013 permanecem NOT_VERIFIED. Próximo incremento: adapter Windows UIA privado, com inicialização COM/MTA por worker, identificação/revalidação de target e traversal bounded sem converter erro de provider em árvore parcial válida. WGC e OCR local continuam gates obrigatórios posteriores.

## 18. Adapter Windows UI Automation — 2027-01-01

Foi implementado o primeiro adapter nativo read-only em `crates/capri-infrastructure/src/windows_uia_observation.rs`, exportado somente no target Windows e composto no runtime desktop por `with_desktop_observation_port`. A composição é inerte: não enumera nem lê a tela na inicialização.

**Operações:** `list_windows` enumera filhos imediatos da raiz UIA e filtra `ControlType::Window`; `inspect_window` revalida a identidade atual. Naquele commit, `capture_window` ainda retornava `CaptureUnavailable`; a implementação WGC foi adicionada posteriormente na seção 19.

**COM/threading:** `windows_core::init_mta()` via `OnceLock` + `UIAutomation::new_direct()`. Interfaces COM permanecem locais à chamada no worker de observação; apenas DTOs e fingerprints escalares saem da Infrastructure. A travessia usa `get_first_child`/`get_next_sibling`, testa interface nula para fim normal e propaga erros. Não usa o helper `get_children()` que suprime falhas de provider.

**Target:** cada listagem invalida os IDs anteriores. O identificador SHA-256 é efêmero e associado a geração, HWND, PID, Runtime ID e classe. `inspect_window` procura novamente a janela e exige fingerprint idêntico; target ausente/alterado/expirado falha sem fallback.

**Limites:** 128 elementos imediatos; árvore com até 1.024 nós e profundidade 16; labels com até 160 caracteres; password fields não recebem leitura de Name; sem ValuePattern/TextPattern, clipboard, input ou processo arbitrário; retângulos limitados a 32.768 px/dimensão e 16 MP; deadline entre chamadas. Sem persistência, screenshot ou OCR.

**Dependência:** `uiautomation 0.26.0` (Apache-2.0) e `windows-core 0.101.0`, fixados no Cargo.toml/Cargo.lock. O upstream 0.26.0 tem import incondicional de `MouseButton`, exigindo ativar o feature `input` mesmo com `default-features=false`. Capri não reexporta a dependência, não importa `uiautomation::inputs` e o port público permanece limitado às três operações read-only. Esse residual de supply surface não está aceito: exige review de arquitetura e prova de fronteira antes de promover AC-05/06.

**Testes adicionados no módulo:** sanitização/limite de label, conversão de retângulo com coordenadas negativas e opacidade dos IDs por geração. Eles são testes de auxiliares puros e não comprovam UIA real em desktop.

Evidência detalhada: `07_STATE/EVIDENCE/M0013/UIA-ADAPTER-IMPLEMENTATION-2027-01-01.md`.

**CI:** run [#53154811675](https://github.com/lmacrifilho-prog/Capri/actions/runs/53154811675), source commit `5817b86f9708c60992fd9cca0097b8639ccbdec7`. O run anterior #53154647865 falhou somente em Rustfmt e não chegou a compilar este adapter; as correções de formatação foram aplicadas. A nova execução ainda estava pendente/em fila no momento deste registro. O job Windows 11 desktop é skipped em evento push. Não inferir compile/test/GUI PASS.

**Estado:** os seis ACs M0013 permanecem `NOT_VERIFIED` (0/6 PASS). WGC ainda não está implementado; OCR local permanece gate obrigatório depois de UIA/WGC. A missão continua `IN_PROGRESS`.

## 19. Captura Windows Graphics Capture — 2027-01-01

Foi adicionada captura de uma única frame por HWND em crates/capri-infrastructure/src/windows_uia_observation.rs, usando windows-capture 2.1.0:

- Antes da sessão, o adapter resolve novamente o fingerprint UIA (HWND, PID, Runtime ID e classe) e verifica a elegibilidade do HWND com Window::is_valid().
- WGC é configurado para cursor OFF (WithoutCursor), borda ON (WithBorder), janelas secundárias excluídas e ColorFormat::Rgba8.
- OneFrameCapture copia apenas a primeira frame, envia um único resultado por sync_channel(1) e solicita parada na callback. O caller consome CaptureControl::stop(), que faz join do worker.
- Depois da captura, a identidade UIA é revalidada. Mudança, fechamento ou reutilização do HWND descarta a frame.
- Limites antes da cópia GPU→CPU: dimensão não nula, no máximo 32.768 px por eixo, 16 MP, 4 bytes por pixel e 64 MiB. O contrato CapturedWindowFrame contém rgba8 sem afirmar alpha straight ou premultiplicado.
- Não há captura do desktop inteiro, GDI fallback, gravação em arquivo nem retenção. Falhas WGC retornam erro explícito.

**Limite de timeout:** a espera por frame usa o timeout restante, mas CaptureControl::stop() é síncrono e faz join. Isso não interrompe à força uma chamada D3D/driver bloqueada e pode exceder o prazo solicitado. O worker bounded da camada Application impede fan-out de chamadas bloqueadas; não garante cancelamento nativo hard. Esse residual está aberto até ser ensaiado em desktop real.

**Testes adicionados:** cálculo de bytes para 1920×1080 e rejeição de dimensões/áreas acima dos limites. São testes puros; não comprovam captura real, exclusão do cursor, borda visível, close/stale ou encerramento do worker com o sistema gráfico.

Evidência detalhada: 07_STATE/EVIDENCE/M0013/WGC-ADAPTER-IMPLEMENTATION-2027-01-01.md.

**Dependências:** windows-capture 2.1.0 (MIT), windows 0.101.0 com Win32_UI_WindowsAndMessaging e uiautomation 0.26.0 com feature upstream input por import incondicional. Capri não expõe o módulo de input nem APIs de mutação. O lockfile foi regenerado por Cargo 1.100.1, incluindo correções RustSec zbus 6.12.0 e zgvariant 2.1.0.

**Validação CI:** run [#53158968564](https://github.com/lmacrifilho-prog/Capri/actions/runs/53158968564), commit dc9c4f3. A execução está em andamento na última consulta; nenhum PASS de compilação/testes Windows foi declarado. O job de desktop Windows 11 é pulado em eventos push.

**Estado:** os seis ACs M0013 continuam NOT_VERIFIED (0/6 PASS). WGC foi implementado no código, mas depende da CI e de prova nativa em janela real. OCR local condicionado permanece obrigatório e ainda não integrado. M0013 continua IN_PROGRESS.


## 20. OCR local template — 2027-01-01

A reconciliação do código da branch `mission/M0013-computer-use-observe` identificou que o OCR local já foi implementado e composto no runtime Windows; os snapshots anteriores que diziam “OCR ainda não integrado” ficaram obsoletos.

- Infrastructure: `crates/capri-infrastructure/src/local_template_ocr.rs` implementa `LocalTemplateOcrAdapter` para o port `LocalOcrPort`, usando `ocr::webocr::TemplateOcr`. O engine é lazy e utiliza pool Rayon privado limitado a 1–2 threads.
- A dependência `ocr = 0.1.6` está fixada com `default-features = false`. O caminho `webocr::TemplateOcr` é template matching local sem modelo ML e constrói templates a partir de fontes do sistema. Não há chamada de rede ou persistência no adapter.
- O adapter limita frame a 16 MP/64 MiB, região a 4.096 px por eixo/2 MP, saída a 128 linhas/4.096 caracteres e mantém boxes por linha/caractere. Só pixels do crop explícito são passados para grayscale/OCR.
- Desktop compõe UIA antes de OCR em `attach_desktop_observation`; composição não lê a tela no startup, e o motor é inicializado no primeiro reconhecimento.
- Application revalida target e geometria em três estágios, recusa árvore truncada, bloqueia intersectação com password fields, bloqueia password sem bounds, valida boxes/scores e rejeita similaridade por caractere abaixo de 0,50. Falha permanece explícita.
- Testes já adicionados no Application cobrem estabilidade das três verificações, password intersectando crop/sem bounds, árvore truncada, baixa similaridade, caixas fora do crop e alteração da geometria. Infrastructure tem teste de crop/offset com fonte sintética e teste de região fora do frame.
- Limite: esses testes não provam qualidade em janela real, fontes/DPI variados ou o fluxo combinado UIA+WGC+OCR em Windows. A evidência de implementação é `07_STATE/EVIDENCE/M0013/OCR-LOCAL-TEMPLATE-IMPLEMENTATION-2027-01-01.md`.
- CI #1896 (commit de código `c9cc2d3a2a0daca8b02a5ecbc07e654e05a38449`) estava em andamento na última consulta. O evento push pula o job Windows 11 GUI. Não inferir sucesso dos testes antes do resultado final.
- **Estado AC:** 0/6 PASS; todos os seis AC permanecem `NOT_VERIFIED`. OCR implementado não equivale a OCR validado. M0013 continua `IN_PROGRESS`.

Próximo gate: concluir CI #1896 e, depois, executar uma prova nativa Windows 11 com janela descartável e texto de fixture não sensível, usando região explícita, verificando texto/boxes/scores, falhas fail-closed e ausência de persistência. Registrar fontes e DPI; medir falsos positivos/negativos. Nenhuma frame/texto de usuário deve ser retida.


## 21. Revisão de conformidade do OCR local — 2027-01-01

A implementação OCR agora existe; a seção 15/19 histórica que a descrevia como ausente foi superada pelos commits da branch e pela evidência `07_STATE/EVIDENCE/M0013/OCR-LOCAL-TEMPLATE-IMPLEMENTATION-2027-01-01.md`. Não apagar o histórico; este addendum é o estado vigente.

**Gap de política encontrado na revisão estática:** `DesktopOcrObservationService::recognize_window_region` recebe `target`, `region` e `timeout`, sem um motivo tipado que demonstre por que UIA não existe ou é semanticamente insuficiente. Também não foi encontrado um port/callback que registre essa razão em metadados de auditoria. A arquitetura `COMPUTER_USE_ARCHITECTURE.md` exige esse gate e o registro mínimo do motivo. Antes de considerar o fallback conforme, impor a condição na fronteira Application/Policy e registrar apenas metadados, nunca texto reconhecido ou imagem.

**Reprodutibilidade:** `ocr::webocr::TemplateOcr` gera templates a partir das fontes presentes no SO, e não de assets de fonte fixados por hash. O score é similaridade de template, não probabilidade calibrada. A avaliação de qualidade deve incluir fontes, tamanhos, escala, DPI e falsos positivos/negativos em uma janela descartável.

**CI/validação observada:** run #1896 valida código `c9cc2d3a2a0daca8b02a5ecbc07e654e05a38449`; permanecia `IN_PROGRESS` na última consulta. O evento `push` pula o job de GUI Windows 11. Nenhum teste local foi executado nesta sessão; os testes citados na evidência estão presentes no código, mas sua execução no HEAD atual depende da CI.

**Estado:** M0013 `IN_PROGRESS`, 0/6 AC PASS, todos `NOT_VERIFIED`. UIA/WGC/OCR implementados não equivalem a prova end-to-end. M0001–M0012 permanecem encerradas conforme seu estado; não reabrir M0012.


## Atualização posterior — CI #1899 e #1900 — 2027-01-01 17:15 BRT

- CI #1899 (`53192862003`) terminou `CANCELLED` após o commit de correção entrar na branch. Antes do cancelamento, o job Windows x64 falhou na compilação de testes porque `OcrCharacterSnapshot` faltava no escopo de `ocr_observation_tests`; o job GUI foi `SKIPPED` por evento `push`; o job RustSec/SBOM foi cancelado durante a inspeção de grafo, antes de `cargo audit`.
- A correção test-only já foi aplicada no commit `3f0ccfae7d4c044570ce0af82001e3efba10ac9b`: `use capri_domain::computer_use::OcrCharacterSnapshot;` está dentro de `#[cfg(test)] mod ocr_observation_tests`, sem voltar ao import de produção que havia causado Clippy `unused_imports`.
- CI #1900 (`53193458237`) está `IN_PROGRESS` exatamente no SHA `3f0ccfae7d4c044570ce0af82001e3efba10ac9b`. Windows x64 e RustSec/SBOM estão ativos; GUI Windows 11 foi `SKIPPED` por evento `push`. Nenhum resultado final da #1900 está confirmado.
- O bloqueio RustSec permanece sem remediação: `ocr 0.1.6` continua trazendo seis advisories ao grafo normal/build. Não suprimir advisories. A avaliação de alternativas ainda é pesquisa preliminar; não houve troca de engine, alteração de Cargo.toml/Cargo.lock ou download de pesos.
- M0013 segue `IN_PROGRESS`, 0/6 AC PASS, todos `NOT_VERIFIED`. Nenhum teste local ou GUI foi executado nesta sessão. `main` permaneceu inalterada; M0001–M0012 não foram reabertas; PR #32 não foi mesclada.
