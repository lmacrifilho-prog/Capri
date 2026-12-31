# Registro de decisões — Capri

Este documento preserva decisões do usuário e decisões técnicas futuras. Não sobrescrever decisão histórica: marcar SUPERSEDED e referenciar a nova.

| ID | Tema | Decisão vigente | Estado |
|---|---|---|---|
| DEC-001 | Produto | Capri será uma aplicação desktop própria | APPROVED |
| DEC-002 | Stack | Rust como linguagem principal e GPUI como framework de UI | APPROVED |
| DEC-003 | IA de desenvolvimento | ChatGPT no navegador conduz o trabalho com arquivos persistentes | APPROVED |
| DEC-004 | Repositório | Repositório do produto privado no GitHub | APPROVED |
| DEC-005 | Git | Branch por missão, Pull Request e merge com aprovação humana | APPROVED |
| DEC-006 | Plataforma | Windows 10 22H2 é a matriz-base solicitada; Windows 11 secundário | APPROVED WITH RISK |
| DEC-007 | Painel | Capri terá painel próprio de desenvolvimento/operação integrado | APPROVED |
| DEC-008 | Playbook | Guia exclusivo em Markdown, sem software gerenciador | APPROVED |
| DEC-009 | Escopo | Conduzir desenvolvimento até Capri 1.0 | APPROVED |
| DEC-010 | Acesso GitHub | Integração direta com GitHub, quando conectada/autorizada, em vez de fluxo manual como padrão | APPROVED WITH ACCESS CHECK |

## Contexto especial: DEC-006

A decisão de testar compatibilidade com Windows 10 22H2 é preservada. A decisão não declara que o sistema mantém suporte de segurança regular. A Microsoft indica fim do suporte geral em 14/10/2025 para as edições listadas; políticas LTSC/ESU são separadas. M0002/M0004/M0017 devem decidir posicionamento de release e registrar risco residual. Qualquer mudança para Windows 11 como plataforma mínima requer Change Request e aprovação.

## Contexto GPUI

Rust + GPUI é decisão aprovada. M0004 selecionou `gpui = "=0.3.0"` e `gpui_platform = "=0.3.0"` pareados; Rust 1.100.1/MSVC x64 foi validado em smoke CI. GPUI permanece pré-1.0 e sem garantia de MSRV; o build real do par no workspace da aplicação é gate M0005. Não usar wildcard nem presumir estabilidade.

## Template para decisão futura

Registrar: ID, data, solicitante, contexto, opções, trade-offs, decisão, consequências, segurança, privacidade, compatibilidade, evidências, aprovador e gatilho de revisão. Use `08_TEMPLATES/ADR_TEMPLATE.md`.


## DEC-011 — Revisão formal do AC-M0001-02

- **Data:** 2026-12-14.
- **Solicitante/aprovação:** usuário; autorização explícita recebida: “AUTORIZO A REVISÃO FORMAL DO AC-M0001-02”.
- **Contexto:** a API GitHub e as ferramentas conectadas permitiram inspecionar refs e objetos remotos, mas não disponibilizaram o workspace original nem uma fotografia local anterior de `git status`. Não há evidência para declarar a working tree local limpa ou inventariar alterações locais não publicadas.
- **Alternativas consideradas:**
  1. Manter o texto original e deixar M0001 bloqueada por um estado local inacessível.
  2. Redefinir o critério para o estado remoto Git, mantendo o estado local como limitação explícita e não verificada.
- **Decisão aprovada:** adotar a alternativa 2. AC-M0001-02 passa a exigir a identificação do branch principal e commit-base, referências/branches remotas preexistentes, histórico remoto e PRs existentes, além de evidência de que referências remotas preexistentes não foram perdidas, sobrescritas ou reescritas durante M0001.
- **Limite explícito:** working tree local, arquivos não commitados e alterações não publicadas ficam fora do escopo deste critério quando o workspace original não estiver acessível. Permanecem `NOT_VERIFIED`; não se afirma que estejam limpos.
- **Evidência observada:** `main` permaneceu em `87746ec1822ac9d6ae9d87d529ceab2cfd3a5710`; `docs/import-playbook-2.1.0` permaneceu em `56d31f350ba9161059c60a101303184768c3b167`; PR #1 permaneceu fechada sem merge. A branch documental M0001 foi criada a partir do HEAD original, sem reescrever as referências anteriores.
- **Consequência:** AC-M0001-02 pode ser avaliado como `PASS` dentro do escopo revisado, pois o estado remoto publicado foi preservado. A limitação local é aceita apenas como exclusão de escopo da inspeção M0001; qualquer trabalho futuro que interaja com um workspace local deve obter uma nova fotografia explícita antes de modificá-lo.
- **Estado:** APPROVED. Esta decisão não autoriza merge, alteração de `main`, implementação de código, criação de workflow ou início de M0002.

## DEC-012 — Aprovação da baseline de requisitos Capri 1.0

- **Data:** 2026-12-14 (America/Sao_Paulo).
- **Solicitante/aprovação:** usuário/responsável de produto; aprovação explícita recebida: “Aprovei AC-M0002-07”.
- **Contexto:** a versão `CAPRI-1.0-RB-0.1` foi submetida para revisão na PR #4. O usuário aprovou expressamente o critério AC-M0002-07, que exige revisão, aprovação e versionamento da baseline.
- **Decisão aprovada:** ratificar `CAPRI-1.0-RB-0.1` como baseline de requisitos aprovada da Capri 1.0. O estado da baseline passa a `APPROVED`; o AC-M0002-07 passa a `PASS`.
- **Limite da aprovação:** a aprovação ratifica o conteúdo e os limites de produto descritos na baseline. Não transforma decisões de implementação ainda abertas (provider/model nominal, mecanismo de storage, catálogo inicial de tools, formato de pacote, etc.) em escolhas concluídas. Restrições já expressas na baseline — por exemplo, ausência de execução arbitrária de scripts por padrão, integração externa desabilitada por padrão, Computer Use em modos delimitados e telemetria de conteúdo desativada por padrão — passam a ser requisitos aprovados. Qualquer exceção ou alteração de Must/escopo continua sujeita a Change Request e aprovação específica.
- **Consequência:** documentos de requisitos, matriz, evidência e estado devem identificar a baseline como aprovada. M0002 permanece em `IN_REVIEW` enquanto a PR #4 não for integrada; merge exige autorização humana separada.
- **Estado:** APPROVED.


## DEC-013 — Ollama local como provider inicial da Capri 1.0

- **Data:** 2026-12-17 (America/Sao_Paulo).
- **Solicitante/aprovação:** responsável de produto; aprovação explícita recebida: “Aprovo.”, em resposta à proposta de aprovar Ollama local como provider inicial, com modelos descobertos dinamicamente e possibilidade de trocar o modelo carregado, sem fixar um modelo único.
- **Contexto:** PD-M0002-01 precisava definir o provider inicial da versão 1.0 e como enumerar modelos sem presumir capabilities.
- **Decisão aprovada:** Ollama local é o provider inicial. A Capri descobre dinamicamente os modelos instalados na instância local, não fixa um modelo global e permite ao usuário escolher/alterar o modelo associado ao perfil.
- **Contrato de acesso:** permanece restrito ao escopo local já implementado: loopback explícito, sem provider remoto, sem redirects, sem credenciais para Ollama e sem envio de mensagens de conversa durante descoberta ou teste de conexão. A inferência é local; esta decisão não autoriza envio de conteúdo a serviços de nuvem.
- **Identidade e compatibilidade:** cada candidato deve ser ligado à revisão da API/server e à identidade do modelo informadas pelo Ollama. A descoberta não transforma todo modelo instalado em modelo universalmente certificado; compatibilidade e capabilities devem ser verificadas individualmente.
- **Capabilities:** somente aquelas retornadas e comprovadas pelo contrato/documentação podem ser marcadas como suportadas. As demais continuam `Unknown`.
- **Limites da decisão:** não inclui providers remotos, APIs autenticadas, persistência de credenciais (decidida posteriormente na DEC-014), inferência na nuvem ou hot-swap implícito durante uma requisição ativa. A alteração do modelo selecionado deve ser explícita e respeitar um ponto seguro do ciclo de requisição, definido pelo contrato de runtime.
- **Consequência:** PD-M0002-01 deixa de ser bloqueio de decisão de produto. M0007 deve concluir contrato/versionamento, seleção/troca, testes de contrato, capabilities e validação no Windows. AC-M0007-01/05 permanecem `NOT_VERIFIED` até que a evidência técnica seja aprovada.
- **Estado:** APPROVED.


## DEC-014 — Persistência LocalMachine para credenciais de providers autenticados

- **Data:** 2026-12-18 (America/Sao_Paulo).
- **Solicitante/aprovação:** usuário; aprovação explícita recebida: “Aprovo.”
- **Contexto:** ADR-CAPRI-013 escolhia Windows Credential Manager, mas mantinha o campo `CREDENTIALW.Persist` aberto. O desktop precisa conservar credenciais após logoff/login do mesmo usuário neste computador, sem introduzir roaming.
- **Opções:** Session (descartada por desaparecer no logoff); LocalMachine (aprovada; sessões futuras do mesmo usuário neste computador); Enterprise (descartada por introduzir roaming conforme o perfil/ambiente).
- **Decisão:** `CRED_PERSIST_LOCAL_MACHINE`, representado no wrapper `windows-native-keyring-store 1.1.0` pelo modificador `persistence = "Local"`. A fábrica `WindowsSecretStore::for_provider_credentials()` codifica a escolha.
- **Limites:** esta decisão não habilita providers remotos/autenticados por si só. Ollama local continua sem credenciais e o runtime atual não compõe o cofre. Provider autenticado futuro requer integração e validação específicas.
- **Falha fechada:** se LocalMachine não estiver disponível, retornar erro. Não tentar Session, Enterprise, arquivo ou plaintext como fallback.
- **Evidência:** teste Windows verifica fábrica LocalMachine e leitura do segredo sintético por uma segunda instância do cofre. A CI não substitui o teste de logoff/login ou reinício físico antes do release.
- **Fontes:** Microsoft Learn CREDENTIALW/CredGetSessionTypes; docs.rs windows-native-keyring-store 1.1.0.
- **Estado:** APPROVED.

## DEC-015 — Aceitação do risco residual de cancelamento do transporte Ollama em M0007

- **Data:** 2026-12-18 (America/Sao_Paulo).
- **Solicitante/aprovação:** responsável do projeto; decisão registrada para fechamento técnico de M0007 nesta branch.
- **Contexto:** M0007-R5 identificou que o teste de conexão é executado no background_executor, evitando bloquear a renderização GPUI; o token cooperativo é respeitado antes do I/O e durante leitura. As chamadas síncronas de connect e write não são interrompidas no meio e ficam limitadas por deadline.
- **Decisão de escopo:** aceitar esse limite como risco residual conhecido para a entrega M0007/Capri 1.0, sem declarar que cancelamento interrompe connect/write em andamento. Preservar OutcomeUnknown para cancelamento tardio e impedir promoção de evidência obsoleta.
- **Mitigações atuais:** execução fora do thread de renderização, deadline para as fases síncronas, cancelamento cooperativo onde suportado e testes para cancelamento pré-I/O/durante leitura/resultado tardio.
- **Risco remanescente:** o worker pode permanecer ocupado até a chamada síncrona retornar ou atingir deadline; portanto, o cancelamento não é imediato nessas fases.
- **Trabalho futuro:** transporte assíncrono ou cancelável de ponta a ponta, incluindo connect/write, exigirá missão própria, testes de regressão, validação Windows e atualização desta decisão. Não integra o DoD de M0007.
- **Limitações de validação mantidas:** a CI comprovou Windows x64/MSVC e Windows 11 ARM64 com binário x64; não comprovou Windows 10 22H2 nem Windows x64 gráfico nativo. Não houve smoke opt-in contra Ollama real do usuário. A auditoria de dependências automatizada ampla permanece no gate M0017.
- **Consequência:** M0007-R5 deixa de bloquear o encerramento, desde que a limitação permaneça documentada e não seja descrita como cancelamento total. AC-M0007-01..06 continuam PASS; a missão pode ser marcada DONE na branch da missão. PR #6 continua Draft e não é mesclada por esta decisão.
- **Estado:** ACCEPTED WITH RESIDUAL RISK.


## DEC-016 — Contrato de geração Ollama local para M0008

- **Data:** 2026-12-18 (America/Sao_Paulo).
- **Escopo:** decisão técnica de integração M0008, sem alteração da baseline de produto nem ampliação de destinos de rede.
- **Contrato:** a Capri envia `POST /api/chat` para o endpoint Ollama local aprovado, com `stream: true`, modelo ligado ao perfil explicitamente selecionado e somente mensagens concluídas da conversa selecionada.
- **Streaming:** eventos NDJSON são processados incrementalmente; `message.content` produz deltas; apenas evento terminal `done: true` autoriza o resultado de geração a retornar sucesso e o serviço a persistir `Completed`.
- **Falhas:** evento de erro do provider, erro HTTP, resposta truncada, EOF sem evento terminal, timeout ou falha de parsing não são sucesso. Conteúdo parcial já recebido é preservado com estado `Failed`, salvo cancelamento confirmado que resulte em `Cancelled`.
- **Cancelamento:** o token cancela o consumo local de forma cooperativa. Encerrar leitura local não constitui prova de que o servidor interrompeu imediatamente a inferência. Não realizar retry automático.
- **Identidade:** revalidar digest SHA-256 do modelo antes de enviar conteúdo de conversa; mismatch aborta antes do POST.
- **Evidência:** testes loopback em `crates/capri-infrastructure/src/ollama_chat_generation_adapter.rs`; CI #472 passou 2/2 jobs no Windows x64 e Windows 11 ARM64 com aplicação x64.
- **Fontes oficiais:** https://docs.ollama.com/api/chat ; https://docs.ollama.com/api/streaming ; https://docs.ollama.com/api/errors.
- **Estado:** APPROVED (decisão técnica restrita ao provider Ollama local e aos limites acima).


## DEC-017 — Política de privacidade, retenção, backup e exclusão do histórico local

- **Data:** 2026-12-18 (America/Sao_Paulo).
- **Solicitante/aprovador:** responsável de produto; aprovação explícita recebida: “Eu aprovo essa política para a Capri”.
- **Escopo:** PD-M0002-02 / B-002, para a Capri 1.0.
- **Storage:** manter SQLite local no diretório protegido por ACL do Windows já implementado. Esta ACL restringe o acesso ao usuário, SYSTEM e administradores conforme a política da instalação; **não é criptografia independente do banco**. Capri 1.0 não adicionará SQLCipher ou outra camada própria de criptografia. A opção por criptografia adicional fica adiada para Change Request/decisão futura. O usuário pode usar BitLocker por conta própria; a Capri não presume, exige ou afirma detectar seu estado.
- **Retenção:** manter o histórico local indefinidamente até que o usuário solicite explicitamente a exclusão de uma conversa. Não executar purge nem retenção temporal automática.
- **Backup e sincronização:** Capri 1.0 não criará backup recorrente gerenciado pelo aplicativo nem sincronização de histórico. Backups, snapshots, pontos de restauração e cópias criadas pelo Windows ou ferramentas externas podem reter dados; a exclusão da Capri não os remove nem garante sua expurgação.
- **Exclusão:** oferecer ação por conversa, com confirmação explícita, informando que a ação é permanente. A operação remove a linha da conversa e todas as mensagens em uma transação SQLite, usando ON DELETE CASCADE e PRAGMA secure_delete=ON como melhor esforço para sobrescrever conteúdo comum de páginas SQLite. A garantia não é de apagamento forense absoluto: SSD wear-levelling, journals/arquivos temporários, snapshots e backups externos podem manter cópias. A interface não pode prometer remoção desses derivados.
- **Concorrência:** bloquear exclusão enquanto houver mensagem em estado Streaming; o usuário deve aguardar ou cancelar a geração.
- **Anexos:** anexos e envio de arquivos não são suportados na Capri 1.0. O modelo atual armazena somente texto; a aplicação não aceita, armazena, indexa ou envia anexos/arquivos. Qualquer suporte futuro exige decisão e política próprias.
- **Consequências:** AC-M0008-07 deve comprovar exclusão confirmada, cascata, reabertura do banco, bloqueio durante streaming e confirmação acessível; AC-07 só passa após os testes e a CI.
- **Risco residual aceito:** histórico em SQLite não tem criptografia adicional própria e cópias externas ficam fora do escopo de exclusão. Reavaliar por CR antes de alterar essa política.
- **Estado:** APPROVED.


## DEC-018 — Contrato de troca explícita de perfil/modelo em runtime

- **Data:** 2026-12-18 (America/Sao_Paulo).
- **Escopo:** B-007 / M0008, como detalhamento operacional da seleção dinâmica aprovada na DEC-013.
- **Decisão:** a Capri permite selecionar, depois da inicialização do aplicativo, qualquer perfil Ollama em estado Ready no seletor da tela Conversas. A seleção é explícita e não exige reiniciar a Capri.
- **Fronteira de requisição:** o perfil selecionado é capturado no início de cada envio. O perfil/modelo usado por uma geração permanece fixo até o estado terminal; a UI rejeita nova seleção enquanto uma geração está ativa. Depois de conclusão, falha ou cancelamento, o usuário pode selecionar outro perfil, que será usado na próxima mensagem.
- **Identidade:** o adapter continua sujeito à revalidação da identidade/digest do modelo antes do POST conforme DEC-016. Perfil ausente, não Ready ou com identidade incompatível não inicia geração.
- **Limite:** a Capri não implementa hot-swap durante stream, não reinicia o processo Ollama e não promete descarregamento imediato/liberação de memória do modelo anterior. A residência e o ciclo de vida interno do modelo são gerenciados pelo Ollama; a Capri escolhe o perfil/modelo da próxima requisição.
- **Evidência:** seletor acessível na rota Conversas; teste profile_selection_is_rejected_during_generation_and_applied_afterward; CI Windows x64 e Windows 11 ARM64, após conclusão.
- **Estado:** RESOLVED FOR CAPRI 1.0. B-007 encerrado dentro do escopo acima; mudanças para unload/hot-swap ou controle de memória exigem CR futura.


## DEC-019 — Visibilidade pública do repositório aceita

- **Data:** 2026-12-23 (America/Sao_Paulo).
- **Solicitante/aprovador:** responsável de produto; instrução expressa: “Ignore que o repositório está publico. Isso não importa de nenhuma forma. Continue fazendo outros objetivos.”
- **Escopo:** somente a exigência de visibilidade privada do repositório GitHub Capri prevista na DEC-004.
- **Decisão:** a visibilidade pública atual é aceita e não constitui requisito, risco bloqueador ou condição do Definition of Done. B-011 passa a `N/A_APPROVED`; nenhuma alteração de visibilidade é necessária.
- **Relação com decisões anteriores:** esta decisão supersede exclusivamente a cláusula de DEC-004 que exige repositório privado. As demais decisões de governança, segurança, privacidade dos dados locais e aprovação humana permanecem inalteradas.
- **Consequências:** não executar nem solicitar mudança de visibilidade. Não descrever o repositório como privado. A missão e o PR podem avançar segundo os gates técnicos e de revisão restantes.
- **Estado:** APPROVED.

## DEC-020 — Primeiro transporte MCP da Capri: Streamable HTTP controlado

- Data: 2026-12-24 (America/Sao_Paulo).
- Solicitante/contexto: execução de M0012 autorizada pelo responsável do produto; decisão técnica de primeira implementação após inspeção da arquitetura real e documentação oficial.
- Decisão para o primeiro protótipo: adotar o SDK oficial rmcp = 3.17.0, com default-features = false, habilitando apenas cliente, Streamable HTTP via reqwest e TLS Rustls. Usar StreamableHttpClientTransport::with_client com cliente reqwest customizado; não usar o cliente default de conveniência.
- Controles mandatórios: resolução DNS explícita; validar todos os IPs com McpServerEndpoint::validate_resolved_addresses; fixar exatamente esses IPs no reqwest com resolve_to_addrs; manter hostname original para Host/TLS/SNI; redirects e proxies automáticos desativados; TLS com validação padrão; timeout connect/total; limites de JSON/SSE/erro e concorrência igual a um.
- Escopo negativo: sem OAuth/bearer token, sem STDIO/child process, sem browser pessoal, sem tools/calls automáticos, sem recursos/subscriptions/sampling/elicitation no primeiro vertical slice. Descoberta inicial é inventário para revisão humana.
- Fronteira de autorização: o servidor remoto não determina permissões ou risco. Tools só poderão ser registradas após revisão local e schema conversível sem perda; qualquer execução passará pelo ToolDispatcher, Policy Engine, approval broker e audit existentes. Nenhum grant Sensitive/Destructive é criado.
- Consequências/gates: nenhuma dependência foi adicionada ainda. Antes da integração ao workspace, criar protótipo isolado com Cargo.lock regenerado, servidor local de teste, runtime Tokio gerenciado fora da thread GPUI, shutdown/cancelamento e testes de DNS pinning/redirect/TLS/limites. A decisão não significa que o transporte esteja implementado nem aprova mudança da baseline.
- Evidência: 07_STATE/EVIDENCE/M0012/STREAMABLE-HTTP-TRANSPORT-DESIGN-2026-12-24.md; documentação oficial RMCP 3.17.0, MCP Streamable HTTP 2026-07-28 e reqwest 0.13.5.
- Estado: APPROVED FOR FIRST PROTOTYPE; implementação e validação continuam pendentes.

## DEC-022 — Aprovação da CR-0001 e encerramento definitivo do slice M0012

- **Data:** 2026-12-30 (America/Sao_Paulo).
- **Aprovador:** responsável do produto, confirmação expressa nesta conversa.
- **Escopo:** CR-0001 — separação do primeiro slice MCP e da entrega Browser de FR-014.
- **Decisão:** aprovar CR-0001 integralmente. M0012 encerra como DONE para o slice MCP, 7/7 AC PASS; M0012 não será reaberta. FR-014 permanece Must, dividido em FR-014-MCP (M0012) e FR-014-BROWSER (M0017A).
- **Nova missão:** M0017A — Browser isolado e navegação controlada, inserida antes de M0017; dependências M0003, M0004, M0009 e M0012. M0017 só pode iniciar após M0017A DONE.
- **Riscos transferidos:** R6/Browser para M0017A; R5/licenças internas e R2/R8/resolvedor DNS nativo para M0017. Transferência não é aceitação, waiver ou encerramento de risco. M0017 deve resolver ou obter aceite humano explícito antes de GO.
- **Preservações:** nenhum requisito Must foi reduzido; Browser permanece fail-closed até M0017A; nenhum perfil pessoal de navegador; sem enfraquecimento de segurança; nenhum merge/release/publicação ou alteração direta em main foi autorizado.
- **Execução experimental:** o run Dev 161 que já está em curso pode terminar como evidência histórica; não é gate para M0012 ou M0013.
- **Consequência:** qualquer trabalho Browser futuro ocorre em M0017A ou CR posterior, nunca por reabertura de M0012. PR #32 continua sujeita a aprovação de merge separada.
- **Estado:** APPROVED.
