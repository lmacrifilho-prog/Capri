# M0016 — Voz e avatar — decisão de inclusão

**Fase:** P05  
**Ordem:** 15  
**Estado inicial:** BLOCKED  
**Dependências:** M0002, M0007, M0008  
**Peso inicial:** 1 unidade no roadmap documental.

## 1. Objetivo

Tomar decisão explícita sobre a inclusão de voz e avatar na Capri 1.0. A decisão sobre voz deve avaliar uma experiência de conversação natural com dois modos alternativos: aguardar uma palavra de ativação (“Capri”) ou conversar continuamente enquanto o usuário mantiver o microfone ativo.

## 2. Resultado esperado

ADR INCLUDE ou DEFER, contendo:
- requisitos verificáveis dos modos de voz;
- journeys e estados de UX;
- arquitetura candidata integralmente em Rust;
- avaliação de STT, wake-word detection, VAD/endpointing e TTS;
- análise de privacidade, segurança, licenças, custo e hardware;
- decisão sobre escopo 1.0 e plano incremental;
- impacto formal em critérios, DAG, missões M0017/M0018 e distribuição.

A decisão M0016 não representa implementação. Se INCLUDE, qualquer implementação além do escopo autorizado precisa de missão/CR própria e posição válida na DAG.

## 3. Por que esta missão existe

A voz precisa ser tratada como um subsistema com ciclo de vida, política de ativação, privacidade, desempenho e UX próprios. Não basta acrescentar um botão de microfone ou uma API de TTS. A pessoa precisa escolher claramente quando a Capri está ouvindo, quando uma fala pode abrir um turno e se as respostas serão faladas.

O estudo do CapriCore 1.5.0 Afterglow e da revisão 1.5.2 foi registrado em 06_RESEARCH/CAPRICORE_1_5_0_AFTERGLOW_REFERENCE_STUDY.md. Ele serve como referência de comportamento e organização, não como autorização para copiar código, assets ou dependências.

## 4. Entradas obrigatórias

- AI_RULES.md e AGENTS.md.
- 01_GOVERNANCE/OPERATING_CONTRACT.md, DEFINITION_OF_DONE.md, SECURITY_RULES.md e HUMAN_APPROVALS.md.
- 01_GOVERNANCE/DECISION_LOG.md.
- 02_PRODUCT/PRODUCT_VISION.md, V1_SCOPE.md, REQUIREMENTS.md e ACCEPTANCE_TRACEABILITY.md.
- 03_ARCHITECTURE/ARCHITECTURE_PRINCIPLES.md e documentos de provider/conversa/policy.
- 04_ROADMAP/ROADMAP.md e PHASE_GATES.md.
- 07_STATE/PROJECT_STATE.md, MISSION_BOARD.md, RISK_REGISTER.md e BACKLOG.md.
- Entregáveis/evidências das dependências M0002, M0007 e M0008.
- 06_RESEARCH/CAPRICORE_1_5_0_AFTERGLOW_REFERENCE_STUDY.md.
- Fontes oficiais e documentação atual das tecnologias candidatas efetivamente avaliadas.

## 5. Tarefas detalhadas

1. Mapear jornadas de voz: iniciar, ativar, falar, pausar, continuar, interromper, receber resposta, desligar e recuperar falha.
2. Comparar explicitamente três estados de produto:
   - OFF: microfone sem captura; interação por texto ou acionamento manual de voz.
   - WAKE_WORD: captura local limitada à detecção da palavra configurada; só após reconhecer “Capri” ou variante aprovada abre uma janela de comando.
   - CONTINUOUS_CONVERSATION: captura e reconhecimento enquanto o usuário mantiver o modo ativo; novos turnos não exigem repetir o nome.
3. Avaliar a follow-up window no modo WAKE_WORD: após uma interação endereçada, permitir continuação sem repetir o nome por intervalo configurável. Avaliar faixa de 5 a 30 segundos, encerramento por silêncio e retorno automático ao estado WAKE_WORD. Não fixar valor padrão sem decisão.
4. Separar os controles e estados de captura do microfone, modo de ativação, reconhecimento de fala e saída falada. TTS deve poder ser ligado/desligado sem alterar a entrada de voz.
5. Avaliar wake-word detection, VAD, endpointing, ASR, supressão/eco, interrupção (barge-in), cancelamento, idioma, latência, CPU, RAM, armazenamento e disponibilidade por hardware. Distinguir medição real, estimativa e hipótese.
6. Comparar processamento local e externo. Preferir wake detection local; qualquer envio remoto de áudio ou transcrição deve ser opt-in, visível e ligado ao provider explicitamente configurado. Não presumir que STT remoto está autorizado pelo provider de chat.
7. Especificar comportamento de privacidade: captura desligada por padrão; auto-start somente por opt-in explícito; indicação permanente de microfone ativo; parada imediata; áudio em buffer efêmero limitado; sem gravação persistente por padrão; retenção e logs minimizados.
8. Modelar ameaças: falsos positivos/negativos, ruído, eco da própria voz, replay de gravação, pessoa próxima, microfone desconectado, permissão revogada, reconhecimento tardio, concorrência e cancelamento. Palavra de ativação não é autenticação.
9. Definir estados visuais/acessíveis em GPUI: desligado, aguardando palavra, ouvindo, reconhecendo, pronto para falar, pensando, respondendo, interrompido, erro e permissão negada. Incluir indicador inequívoco, controle de parada e feedback que não dependa de áudio.
10. Avaliar avatar como camada visual opcional e independente do pipeline de voz; animação não pode bloquear captura, render nem conversação.
11. Desenhar a arquitetura candidata Rust + GPUI respeitando as quatro crates e seus limites. Domain mantém invariantes; Application orquestra sessão e portas; Infrastructure implementa captura/ASR/VAD/wake/TTS; Desktop apresenta estado e controles. Operações de áudio e modelos nunca executam no render thread.
12. Preservar DEC-013/018: provider/model continua sob seleção explícita e não há hot-swap durante uma geração. Voz não cria permissão implícita para tools, Computer Use ou Effect Dispatcher.
13. Auditar versões, licenças, avisos, proveniência e dependências de cada alternativa. CapriCore declara GPL-3.0: usar apenas como referência comportamental nesta missão; não copiar/adaptar código ou assets. Qualquer reutilização futura exige análise e CR específica.
14. Comparar INCLUDE completo, INCLUDE incremental e DEFER. Se INCLUDE, definir escopo mínimo, critérios, teste em hardware real e missão de implementação necessária; submeter mudança de missão/DAG por CR antes de implementá-la. A missão de implementação deve ser concluída e registrada como dependência formal de M0017 antes do início da auditoria. Se DEFER, explicitar o que fica fora da 1.0 e o destino pós-1.0, se desejado.
15. Registrar decisão humana e atualizar escopo, rastreabilidade, roadmap, riscos e handoff conforme governança.

## 6. Limites e não objetivos

- Esta missão é de decisão e especificação; não implementar captura, ASR, TTS, wake detector ou avatar.
- Não alterar baseline, arquitetura, permissões ou dependências críticas sem CR e aprovação.
- Rust é requisito do núcleo e dos adapters de produção da Capri. Não introduzir Electron, JavaScript ou Python como runtime central.
- Não copiar código, assets, modelos, textos proprietários ou dependências do CapriCore GPL-3.0.
- Microfone OFF por padrão; auto-start exige opt-in explícito, revogável e permissão do SO.
- No modo WAKE_WORD, fala ambiente anterior à ativação não pode virar rascunho, transcrição visível, mensagem, histórico ou envio ao provider.
- No modo CONTINUOUS_CONVERSATION, informar que a fala está sendo reconhecida e que transcrições finais poderão seguir para o modelo/provider selecionado.
- Áudio bruto não é persistido por padrão. Qualquer exceção exige finalidade, consentimento, retenção e exclusão definidos.
- Palavra de ativação não identifica o locutor nem autentica o usuário.
- Nenhuma fala, wake phrase ou transcrição contorna Policy Engine, Effect Dispatcher, budgets, preview, approval ou verificação.
- Não presumir API, hardware, latência, qualidade, custo ou licença sem fonte/teste.
- Não transformar protótipo, mock, demo ou documentação em evidência de funcionalidade pronta.
- Push, merge, publicação, downloads, transmissão a terceiros e efeitos externos seguem HUMAN_APPROVALS.md.
- Não alterar a DAG implicitamente. Mudanças de dependência, missão ou critérios exigem CR.

## 7. Entregáveis

- ADR INCLUDE/DEFER com decisão humana rastreável.
- Matriz comparativa OFF / WAKE_WORD / CONTINUOUS_CONVERSATION e follow-up window.
- Especificação de UX, estados e controles independentes de entrada/saída.
- Arquitetura candidata e avaliação de engines, hardware, custo e licenças.
- Análise de privacidade e threat model.
- Plano de testes e métricas, com limites entre medido/estimado/não verificado.
- Plano de implementação incremental e CR para qualquer alteração necessária na DAG.
- Evidência por critério em 07_STATE/EVIDENCE/M0016/.
- Atualização desta missão, state, board, risk register, backlog/decisions quando aplicável e próximo prompt.

## 8. Critérios de aceitação

- [ ] **AC-M0016-01:** Decisão INCLUDE ou DEFER foi registrada e aprovada formalmente pelo responsável.
  - Evidência: 07_STATE/EVIDENCE/M0016/AC-M0016-01.md.
  - Estado inicial: NOT_VERIFIED.
- [ ] **AC-M0016-02:** OFF, WAKE_WORD e CONTINUOUS_CONVERSATION foram especificados e comparados, incluindo a diferença entre captura do microfone, ativação de turno e resposta falada.
  - Evidência: AC-M0016-02.md e matriz de estados.
  - Estado inicial: NOT_VERIFIED.
- [ ] **AC-M0016-03:** Follow-up window foi avaliada com temporização, renovação, encerramento, retorno a WAKE_WORD e limites configuráveis.
  - Evidência: AC-M0016-03.md.
  - Estado inicial: NOT_VERIFIED.
- [ ] **AC-M0016-04:** Alternativas de wake detection, VAD/endpointing, ASR e TTS foram comparadas com idioma, latência, CPU/RAM, hardware, offline/cloud, custo e fallback.
  - Evidência: AC-M0016-04.md.
  - Estado inicial: NOT_VERIFIED.
- [ ] **AC-M0016-05:** Privacidade, consentimento, auto-start, indicador de captura, buffer, retenção, transmissão, replay e falso acionamento foram avaliados.
  - Evidência: AC-M0016-05.md e threat model.
  - Estado inicial: NOT_VERIFIED.
- [ ] **AC-M0016-06:** A arquitetura proposta respeita Rust + GPUI, quatro crates, cancelamento e separação de responsabilidades, preservando DEC-013/018.
  - Evidência: AC-M0016-06.md.
  - Estado inicial: NOT_VERIFIED.
- [ ] **AC-M0016-07:** Licenças, proveniência e dependências foram avaliadas; nenhuma implementação protegida do CapriCore foi copiada/adaptada.
  - Evidência: AC-M0016-07.md.
  - Estado inicial: NOT_VERIFIED.
- [ ] **AC-M0016-08:** UX, acessibilidade, feedback, interrupção e independência entre entrada de voz e TTS foram especificados.
  - Evidência: AC-M0016-08.md.
  - Estado inicial: NOT_VERIFIED.
- [ ] **AC-M0016-09:** A decisão inclui plano incremental, requisitos e testes; qualquer nova missão/dependência/DAG foi submetida à CR apropriada.
  - Evidência: AC-M0016-09.md e ADR/CR.
  - Estado inicial: NOT_VERIFIED.
- [ ] **AC-M0016-10:** Se DEFER, voz/avatar estão explicitamente fora da 1.0 e o gate M0017 trata os testes de voz como N/A_APPROVED somente com decisão formal; se INCLUDE, a implementação necessária tem missão, ordem, dependências e aceite humanos antes de começar; sua missão concluída é predecessora formal de M0017.
  - Evidência: AC-M0016-10.md.
  - Estado inicial: NOT_VERIFIED.

## 9. Plano de validação

- Validar entregáveis e fontes contra cada AC.
- Separar claramente afirmações da fonte de hipóteses e recomendações Capri.
- Para benchmarks, exigir hardware, SO/build, modelo/versão, configuração, repetição e comando; não extrapolar resultados de outro equipamento.
- Cobrir no plano de testes: fala sem wake word, wake word isolada, comando junto ao nome, falso positivo, falso negativo, ruído, eco, replay, pausa longa, follow-up expirado/renovado, interrupção, cancelamento, mic desconectado e permissão revogada.
- Não executar testes físicos nem transmitir áudio nesta missão.
- Se houver fonte, hardware ou credencial inacessível, registrar NOT_VERIFIED e impacto.

## 10. Riscos e bloqueios específicos

| ID | Risco | Impacto | Mitigação/evidência | Estado |
|---|---|---|---|---|
| M0016-R1 | Wake detector falso positivo ou replay | Ativação indevida | Threat model, limiar calibrável, confirmação e nenhuma confiança de autenticação | OPEN |
| M0016-R2 | Captura contínua sem indicação clara | Exposição de privacidade | OFF por padrão, indicador persistente, parada imediata, opt-in de auto-start | OPEN |
| M0016-R3 | ASR/TTS e GPU competirem por memória/CPU | Latência, travamento ou degradação | Perfil de recursos, limites e fallback explícito | OPEN |
| M0016-R4 | Licença/dependência incompatível | Risco de distribuição | Revisão de licença/proveniência antes de qualquer inclusão | OPEN |
| M0016-R5 | Escopo de implementação não cabe na DAG 1.0 | Gate inconsistente | CR para missão, critérios e DAG antes de implementação | OPEN |
| M0016-R6 | Áudio/transcrição seguir para provider sem disclosure | Exposição de dados | Política explícita de roteamento e consentimento | OPEN |

## 11. Relatório de execução

Preencher ao concluir:
- Data/ambiente:
- Repo/branch/commit:
- Resumo:
- Arquivos/artefatos:
- Fontes e versões consultadas:
- Validações executadas e resultados:
- Critérios PASS/FAIL/NOT_VERIFIED/N/A_APPROVED:
- Riscos residuais:
- Decisões/CRs:
- Estado final proposto: IN_REVIEW ou BLOCKED; DONE somente com DoD completo.

## 12. Encerramento

Aplicar DoD. Só alterar para DONE após decisão humana rastreável, todos os AC obrigatórios aprovados por evidência, entregáveis revisados e riscos críticos resolvidos/aceitos. Critérios não testados permanecem NOT_VERIFIED. Se houver critério aberto, manter IN_PROGRESS, IN_REVIEW ou BLOCKED. Atualizar project state, mission board, risk register, backlog, decision log e próximo handoff conforme aplicável.

## 13. Prompt de execução

> ## Prompt autocontido para executar M0016
>
> Você é o agente de desenvolvimento da Capri. Antes de atuar, leia integralmente README.md, AGENTS.md, AI_RULES.md, QUICK_REFERENCE.md, 01_GOVERNANCE/OPERATING_CONTRACT.md, DEFINITION_OF_DONE.md, SECURITY_RULES.md, HUMAN_APPROVALS.md, DECISION_LOG.md, 02_PRODUCT/PRODUCT_VISION.md, V1_SCOPE.md, REQUIREMENTS.md, ACCEPTANCE_TRACEABILITY.md, 03_ARCHITECTURE/ARCHITECTURE_PRINCIPLES.md, 04_ROADMAP/ROADMAP.md, PHASE_GATES.md, 07_STATE/PROJECT_STATE.md, MISSION_BOARD.md, RISK_REGISTER.md, BACKLOG.md, esta missão e 06_RESEARCH/CAPRICORE_1_5_0_AFTERGLOW_REFERENCE_STUDY.md.
>
> Confirme repo, branch, commit, working tree e evidências das dependências M0002, M0007 e M0008. Execute exclusivamente M0016 — Voz e avatar — decisão de inclusão. Compare OFF, WAKE_WORD e CONTINUOUS_CONVERSATION; avalie follow-up window, STT, wake detection, VAD, TTS, UX, hardware, custo, privacidade, segurança, licenças e arquitetura Rust. Preserve as fronteiras de quatro crates e DEC-013/018. O estudo CapriCore é referência comportamental; não copie seu código GPL-3.0, assets ou dependências. Não implemente voz/avatar nesta missão. Registre ADR INCLUDE/DEFER, critérios, threat model, plano incremental e CR para qualquer mudança de escopo/DAG. Não invente API, métrica, teste ou aprovação. Não faça merge/publicação/ação sensível. Ao encerrar, valide cada AC, atualize state/board/risks/backlog/decisions, preencha o relatório e escreva o próximo prompt em 09_PROMPTS/NEXT_SESSION_PROMPT.md. Se faltar evidência ou decisão, mantenha NOT_VERIFIED e pare no limite seguro.
