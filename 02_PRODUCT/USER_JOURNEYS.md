# Jornadas do usuário — Capri 1.0

**Baseline aprovada:** `CAPRI-1.0-RB-0.1` (2026-12-14).

As oito jornadas são consideradas críticas para a definição da 1.0. Cada uma define sucesso, erro, cancelamento e autorização; cenários técnicos/integrações serão testados nas missões correspondentes. A aplicação não pode alegar comportamento funcional antes dos testes reais.

## J1 — Primeira inicialização e configuração

**Objetivo:** iniciar Capri e configurar um provider sem expor credenciais.

1. Usuário instala e abre Capri.
2. Aplicação mostra versão, privacidade, permissões, pré-requisitos e estado de configuração.
3. Usuário escolhe provider/model disponível; a interface informa capacidades verificadas e limitações.
4. Usuário insere credencial em fluxo seguro do próprio aplicativo; não a cola no chat nem é incluída em log/config texto puro.
5. Capri valida configuração e mostra conectado, não conectado ou erro.

**Sucesso:** shell abre; setup é concluído; segredo fica no armazenamento seguro escolhido pela arquitetura.  
**Erro:** provider ausente, credencial inválida, timeout ou capability indisponível geram código/mensagem acionável; app permanece em modo limitado.  
**Cancelamento:** usuário pode sair do setup sem credencial; nenhum provider aparece conectado.  
**Autorização:** salvar/usar credencial requer ação consciente do usuário; permissões de SO são solicitadas somente quando necessárias.  
**Aceitação:** Given primeira execução sem provider, When o usuário ignora setup, Then Capri continua sem enviar requisição externa. Given credencial inválida, When testar conexão, Then falha não revela o segredo nem ativa provider.

## J2 — Conversa normal, streaming e histórico

**Objetivo:** criar conversa, receber resposta, cancelar e retomar.

1. Usuário cria conversa e envia mensagem.
2. Capri seleciona contexto mínimo e informa quando conteúdo será enviado a provider remoto.
3. UI mostra idle/sending/streaming/completed/cancel_requested/cancelled/failed.
4. Usuário pode cancelar, navegar histórico e retomar conversa.

**Sucesso:** mensagens ordenadas e sem duplicação; stream fecha com estado completed.  
**Erro:** timeout/rate limit/auth/network geram estado e mensagem distintos; retry só se seguro/idempotente.  
**Cancelamento:** resposta parcial fica identificada como incompleta; se provider não confirmar cancelamento, status é incerto e exibido como tal.  
**Autorização:** envio remoto usa provider/model previamente configurado; conteúdo/contexto enviado deve ser minimizado e visível de forma compreensível.  
**Aceitação:** Given stream ativo, When cancelar, Then mensagem parcial não vira resposta completa. Given restart, When reabrir histórico, Then ordem e estado persistido permanecem consistentes.

## J3 — Chamada de ferramenta controlada

**Objetivo:** executar somente ferramentas registradas e autorizadas.

1. Modelo solicita tool por ID e parâmetros.
2. Capri valida registry, schema, origem, risco, permissões e side effects.
3. Policy avalia; se ação sensível, UI mostra alvo/parâmetros/efeito e pede approval.
4. Backend revalida token/contexto antes de dispatcher.
5. Resultado é sanitizado, auditado e apresentado.

**Sucesso:** ferramenta aprovada conclui e retorna resultado limitado.  
**Erro:** tool inexistente, schema incorreto, output excessivo, timeout ou falha são bloqueados/identificados.  
**Cancelamento:** cancelamento interrompe quando suportado; efeito externo incerto fica UNKNOWN e não é repetido cegamente.  
**Autorização:** nenhuma chamada de modelo concede permissão; aprovação vale para uma operação específica, expira e não pode ser reutilizada.  
**Aceitação:** Given tool não registrada ou approval ausente, When modelo requisita, Then backend nega antes do efeito externo. Given approval expirada/replay, Then nova execução não ocorre.

## J4 — Importar, inspecionar, habilitar e revogar Skill

**Objetivo:** tratar Skills como conteúdo não confiável até revisão.

1. Usuário importa Skill.
2. Capri mantém Skill inativa e exibe origem, descrição, versão, licença, integridade/hash, permissões, tools e dependências.
3. Usuário inspeciona conteúdo e aprova conjunto explícito de capabilities.
4. Skill invoca tools através do registry/policy.
5. Usuário pode desabilitar/revogar; atualização que muda capabilities exige nova revisão.

**Sucesso:** Skill aprovada fica habilitada dentro das capabilities autorizadas.  
**Erro:** manifest inválido, origem desconhecida, incompatibilidade, hash inconsistente ou tentativa de alterar policy são rejeitados.  
**Cancelamento:** cancelar inspeção/importação não ativa nem executa.  
**Autorização:** importar/listar/preview nunca executa conteúdo; habilitar requer consentimento; revogação bloqueia novas chamadas.  
**Aceitação:** Given Skill importada e inativa, When listada, Then nenhum script é executado e nenhuma capability é concedida automaticamente.

## J5 — Delegar tarefa a agentes

**Objetivo:** delegar trabalho com visibilidade e limites.

1. Usuário solicita uma tarefa.
2. Orchestrator produz objetivo/dependências/subtarefas e mostra escopo, ferramentas e budgets.
3. Usuário inicia execução; subagentes recebem contexto mínimo e capabilities específicas.
4. Usuário acompanha estados e pode pausar/cancelar.
5. Resultado parcial/final é apresentado com proveniência e falhas.

**Sucesso:** DAG válida termina e resultados são consolidados sem ocultar falha parcial.  
**Erro:** ciclo, budget excedido, agent falho ou tool negada resultam em estado explícito; task pai não marca sucesso indevido.  
**Cancelamento:** cancelar pai propaga a filhos; operação externa não idempotente/incerta não é repetida sem confirmação.  
**Autorização:** cada tool call do agente passa pela mesma policy; agente não herda permissões não declaradas.  
**Aceitação:** Given DAG cíclica ou budget excedido, When executar, Then execução é bloqueada/limitada. Given subagente falho, Then tarefa pai mostra falha parcial e não sucesso total.

## J6 — Inspecionar desktop (OBSERVE)

**Objetivo:** observar contexto visual/acessível sem alterar estado.

1. Usuário ativa modo OBSERVE e identifica aplicação/janela-alvo.
2. Capri exibe o alvo e tipo de informação coletada.
3. Adapter consulta captura/árvore de acessibilidade dentro do escopo.
4. Resultados são resumidos e minimizados; retenção segue a política.

**Sucesso:** informações do alvo selecionado são apresentadas.  
**Erro:** alvo ambíguo, janela stale, UI Automation indisponível ou captura falha gera NOT_VERIFIED/erro.  
**Cancelamento:** interrompe coleta e descarta buffers temporários conforme política.  
**Autorização:** iniciar OBSERVE exige ação explícita; nenhuma tecla, clique, escrita, download ou side effect é permitido neste modo.  
**Aceitação:** Given OBSERVE, When inspeção é executada, Then APIs/capabilities mutáveis não são invocadas.

## J7 — Ação assistida no desktop (ASSISTED_ACTION)

**Objetivo:** executar uma única ação identificada com controle humano.

1. Usuário escolhe alvo, ação e contexto.
2. Capri resolve alvo por evidência atual e cria preview de ação, parâmetros e consequência.
3. Usuário confirma ou recusa.
4. Backend revalida approval, alvo e contexto; dispatcher executa uma etapa.
5. Adapter observa pós-condição e mostra sucesso, falha ou resultado desconhecido.

**Sucesso:** pós-condição esperada é observada.  
**Erro:** alvo ambíguo/stale, approval inválida, timeout ou divergência interrompe a cadeia.  
**Cancelamento:** kill switch/cancelamento interrompe novas etapas; resultado incerto não é repetido cegamente.  
**Autorização:** confirmação é por ação/alvo/parâmetros; ação irreversível requer confirmação explícita; UAC e credenciais não são contornados.  
**Aceitação:** Given preview não confirmado, When executar, Then não há mutação. Given pós-condição divergente, Then sequência para e status não é sucesso.

## J8 — Diagnosticar a própria Capri

**Objetivo:** tornar estado e falhas observáveis sem vazar dados.

1. Usuário abre painel operacional.
2. Painel exibe componentes, tarefas, provider (sem segredo), permissões, status, erros e correlation IDs.
3. Usuário consulta logs e solicita export de diagnóstico.
4. Capri mostra preview sanitizado e só então prepara arquivo.

**Sucesso:** painel reflete estado real e export pode ser correlacionado à versão/commit.  
**Erro:** componente indisponível aparece como unavailable; não usar status simulado.  
**Cancelamento:** cancelar export não cria/transmite arquivo.  
**Autorização:** export requer ação explícita; nenhuma telemetria ou upload externo é implícito.  
**Aceitação:** Given diagnóstico, When exportado, Then tokens, Authorization headers e conteúdo de conversas estão ausentes por padrão.

## Cobertura transversal

J1–J8 cobrem sucesso, erro, cancelamento e autorização. Cenários automatizados e manuais devem ser associados aos ACs nas missões de implementação; esta documentação não é evidência de que os fluxos já funcionem.
