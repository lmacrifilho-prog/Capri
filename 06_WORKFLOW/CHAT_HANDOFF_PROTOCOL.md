# Protocolo obrigatório de transferência de contexto entre chats

**Regra operacional crítica:** cada missão concluída encerra o chat atual. A missão seguinte começa em um chat novo, usando um prompt de transferência completo. O novo chat não pode depender do histórico, das mensagens, das explicações ou da memória do chat anterior.

## 1. Objetivo

Este protocolo impede perda de contexto quando o usuário abre uma conversa nova após cada etapa. O playbook e os arquivos persistentes do repositório são a memória oficial. A conversa é apenas uma sessão temporária de execução.

A transferência precisa permitir que outro modelo, em outro chat e sem acesso ao histórico anterior, consiga responder corretamente:

1. O que é a Capri e qual é o objetivo da versão 1.0?
2. Quais decisões já foram tomadas e quais não podem ser reabertas sem Change Request?
3. Qual é o estado real do repositório, da branch e do commit?
4. Quais missões foram concluídas, com quais evidências?
5. Qual é a única missão autorizada agora e por que suas dependências estão liberadas?
6. O que exatamente deve ser feito, em qual ordem e dentro de quais limites?
7. O que já foi tentado, o que falhou, o que ficou pendente e o que não pode ser repetido cegamente?
8. Quais testes precisam ser executados e quais resultados são conhecidos?
9. Quais arquivos persistentes devem ser atualizados ao final?
10. Como o novo chat deve preparar a transferência para o chat seguinte?

## 2. Unidade de troca de chat

- A unidade padrão é **uma missão** (`M0001` a `M0019`).
- O chat que conclui uma missão não deve iniciar a implementação da missão seguinte.
- Após a revisão e o encerramento formal, a IA prepara o contexto completo e o prompt para o novo chat.
- O usuário abre outro chat e envia o conteúdo integral de `09_PROMPTS/NEXT_SESSION_PROMPT.md` como primeira mensagem.
- Uma missão bloqueada ou interrompida também deve produzir um prompt de retomada, mesmo que não esteja concluída.
- Uma tarefa interna muito grande pode ser dividida em subtarefas, mas o identificador, progresso e evidências precisam ser persistidos. A divisão não pode criar dependências implícitas que só existam no histórico do chat.

## 3. Fontes da verdade

O novo chat deve aplicar esta ordem:

1. Estado real observado do repositório e evidências verificáveis.
2. Decisões aprovadas em `01_GOVERNANCE/DECISION_LOG.md`.
3. Requisitos e critérios aprovados em `02_PRODUCT/`.
4. Contratos arquiteturais e políticas em `03_ARCHITECTURE/` e `01_GOVERNANCE/`.
5. Estado persistente em `07_STATE/` e handoff mais recente.
6. Missão ativa em `05_MISSIONS/`.
7. Roadmap e backlog.
8. Prompt recebido no novo chat.
9. Histórico de conversas anteriores, somente se o usuário o fornecer e apenas como referência secundária.

O prompt de transferência não pode sobrepor evidências mais recentes do repositório. Se houver divergência, o novo chat deve parar antes de alterar arquivos, registrar a divergência e reconciliar o estado.

## 4. Artefatos obrigatórios de transferência

Ao encerrar qualquer sessão, atualizar:

| Artefato | Função | Regra |
|---|---|---|
| `07_STATE/PROJECT_STATE.md` | Fotografia do estado do produto | Sempre atualizar quando houver mudança material |
| `07_STATE/MISSION_BOARD.md` | Estado de todas as missões | Sempre atualizar quando mudar missão, critério ou dependência |
| `07_STATE/CURRENT_CONTEXT.md` | Cápsula de contexto atual | Sempre atualizar; deve refletir fatos verificados |
| `07_STATE/HANDOFFS/HANDOFF_Mxxxx.md` | Registro imutável da passagem da missão | Criar um por transição de missão ou interrupção relevante |
| `08_TEMPLATES/SESSION_REPORT_TEMPLATE.md` | Modelo do relatório | Não é preenchido em si; usar para produzir relatório no arquivo de missão ou handoff |
| `09_PROMPTS/NEXT_SESSION_PROMPT.md` | Prompt pronto para colar no novo chat | Sempre regenerar integralmente, sem deixar instruções genéricas ou dados desatualizados |
| `07_STATE/RISK_REGISTER.md` | Riscos abertos e mitigação | Atualizar se houver mudanças |
| `07_STATE/BACKLOG.md` | Itens fora do escopo imediato | Atualizar se surgirem itens |
| `01_GOVERNANCE/DECISION_LOG.md` | Decisões aprovadas | Atualizar somente quando houver decisão formal |

Quando um artefato não mudar, a IA não precisa reescrevê-lo; deve confirmar que continua consistente. Nunca criar um falso registro só para preencher a lista.

## 5. Conteúdo mínimo da cápsula de contexto

A cápsula em `07_STATE/CURRENT_CONTEXT.md` deve conter no mínimo:

### 5.1 Identidade
- Nome do produto e objetivo de release.
- Versão do playbook e data/hora de atualização, com fuso.
- Missão atual, estado e tipo de transferência: `MISSION_COMPLETE`, `MISSION_INCOMPLETE`, `BLOCKED` ou `PAUSED`.

### 5.2 Decisões permanentes relevantes
- Produto exclusivo Capri 1.0.
- Produto implementado em Rust + GPUI.
- ChatGPT no navegador como interface de trabalho da IA de desenvolvimento.
- Repositório privado no GitHub; integração direta quando conectada e autorizada.
- Branch por missão e PR; merge somente com aprovação humana.
- Windows 10 22H2 como alvo de compatibilidade escolhido e Windows 11 como alvo secundário, com ressalva explícita sobre ciclo de suporte.
- Painel próprio de desenvolvimento/operação dentro da Capri.
- Playbook somente Markdown; não desenvolver um gerenciador de tarefas para o playbook.
- Decisões adicionais específicas já aprovadas.

### 5.3 Estado do repositório
- URL/identificador do repositório somente se observado e permitido.
- Branch atual, commit (hash completo ou abreviado inequívoco), working tree limpa/suja.
- Alterações preexistentes antes do trabalho e alterações realizadas nesta missão.
- PR, checks e status remoto, somente se realmente consultados.
- Ambiente usado: SO/edição/build, Rust toolchain, GPUI revision, ferramentas relevantes.
- Dados desconhecidos devem aparecer como `NOT_VERIFIED`, nunca como suposição.

### 5.4 Histórico de execução
- Missões concluídas com commit/PR/evidência principal.
- Missão atual e progresso por critério.
- Tarefas concluídas, tentadas, falhas e não executadas.
- Arquivos criados/alterados/removidos, com motivo.
- Comandos executados e resultados resumidos, incluindo código de saída quando disponível.
- Testes executados, falhados, ignorados e não executados.

### 5.5 Próxima missão
- ID, título, fase, objetivo e resultado esperado.
- Justificativa de liberação e dependências, com evidências.
- Critérios de aceitação integrais ou resumo fiel com referência exata ao documento da missão.
- Arquivos de entrada obrigatórios para leitura.
- Limites, ações proibidas e aprovações necessárias.
- Primeiro passo seguro e validações previstas.

### 5.6 Riscos e incertezas
- Bloqueios ativos, riscos com impacto e mitigação.
- Decisões pendentes e quem deve aprová-las.
- Hipóteses explicitamente identificadas.
- Itens que não devem ser repetidos ou sobrescritos.

## 6. Como gerar o prompt do novo chat

`09_PROMPTS/NEXT_SESSION_PROMPT.md` deve ser um documento completo, pronto para ser colado como a primeira mensagem de uma conversa nova. Não basta escrever “leia o histórico anterior”, “continue de onde paramos” ou “consulte o chat anterior”.

O prompt deve conter, dentro do próprio arquivo:

1. Papel e objetivo da IA.
2. Aviso explícito de que é um chat novo e não possui o histórico anterior.
3. Resumo do produto e decisões vigentes relevantes.
4. Versão do playbook.
5. Tipo de handoff e resumo da missão anterior.
6. Estado real do repositório com branch/commit/working tree ou `NOT_VERIFIED`.
7. Missões concluídas relevantes e provas de dependência.
8. Missão ativa seguinte, objetivo, limites e critérios.
9. Caminhos exatos dos documentos que devem ser lidos no repositório.
10. Arquivos alterados e riscos de sobrescrita.
11. Testes/validações já realizados e pendentes.
12. Primeiro passo do novo chat, sem ambiguidade.
13. Instrução para reconciliar o snapshot com o repositório antes de escrever.
14. Regras de segurança, aprovação humana, evidência e encerramento.
15. Instrução para gerar um novo handoff e substituir o prompt ao concluir.

**Regra de completude:** todos os campos conhecidos devem ser preenchidos com dados concretos. Campos genuinamente desconhecidos devem ser escritos como `NOT_VERIFIED` e acompanhados da verificação que o novo chat deve realizar. Não deixar placeholders como `[preencher]`, `<branch>`, `TODO`, `a definir` ou texto-modelo em um prompt que será entregue ao usuário para colar.

## 7. Novo chat: procedimento obrigatório de entrada

O agente do novo chat deve:

1. Tratar o prompt recebido como cápsula inicial, não como prova absoluta.
2. Confirmar que recebeu o prompt inteiro. Se estiver truncado, pedir apenas o trecho ausente.
3. Ler `AGENTS.md`, `AI_RULES.md`, `QUICK_REFERENCE.md` e `07_STATE/CURRENT_CONTEXT.md` no repositório atual.
4. Ler `07_STATE/PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md`, `BACKLOG.md` e `DECISION_REGISTER.md`.
5. Ler `01_GOVERNANCE/DECISION_LOG.md` e a missão indicada integralmente.
6. Verificar no repositório o branch, commit e working tree, sem modificar nada nessa fase.
7. Comparar os fatos atuais com a cápsula. Se houver divergência relevante, não aplicar automaticamente o snapshot antigo.
8. Verificar as dependências da missão por critérios e evidências persistentes; não confiar apenas no rótulo `DONE`.
9. Confirmar permissões efetivas de GitHub/conectores/ambiente. A existência de uma integração no prompt não prova que está disponível nesta conversa.
10. Se o repositório não estiver disponível, pedir somente autorização/conexão do repositório ou um ZIP atual do código; não solicitar que o usuário reconte o histórico.
11. Informar ao usuário um resumo factual da recuperação do contexto e iniciar a missão autorizada.

O novo chat não deve pedir ao usuário para repetir decisões já documentadas. Perguntas só são permitidas quando uma informação indispensável não pode ser descoberta no repositório, no ambiente ou nas decisões persistentes.

## 8. Tipos de transferência

### `MISSION_COMPLETE`
- A missão anterior está `DONE` com todos os AC obrigatórios aprovados.
- O handoff aponta para a primeira missão `READY` pela DAG.
- O novo chat executa somente essa missão seguinte.

### `MISSION_INCOMPLETE`
- A missão atual não concluiu todos os critérios.
- O novo chat retoma a mesma missão, não escolhe outra.
- O handoff descreve precisamente o que já foi feito e o que falta.

### `BLOCKED`
- A missão não pode avançar por dependência, acesso, aprovação ou impedimento técnico.
- O novo chat começa verificando o bloqueio e executa apenas o diagnóstico seguro necessário.
- Não rotular a missão `DONE` nem selecionar dependentes.

### `PAUSED`
- Trabalho interrompido por decisão, limite de sessão ou prioridade.
- O novo chat reconfirma o estado do Git e dos artefatos antes de continuar.

## 9. Regras contra perda, duplicação e corrupção de contexto

- Não confiar em memória implícita do modelo, nomes de arquivos sem verificar existência ou resumos narrativos sem evidência.
- Não copiar segredos, tokens, chaves, cookies, dados pessoais desnecessários ou conteúdo privado para a cápsula ou prompt.
- Não embutir logs integrais enormes; registrar caminho do log, comando, resultado resumido e trecho relevante sanitizado.
- Não omitir falhas para reduzir o tamanho do prompt.
- Não transformar hipótese em decisão.
- Não afirmar que uma PR, branch, build ou teste existe sem comprovação observada.
- Não reexecutar migrações, operações destrutivas, instalações ou scripts apenas porque o novo chat não viu o chat anterior.
- Antes de repetir uma operação, verificar o estado atual e sua idempotência.
- Preservar alterações não commitadas. Se o estado do Git estiver sujo, listar as mudanças e nunca descartá-las.
- A cápsula deve ser suficientemente detalhada para orientar o novo chat, mas deve referenciar os arquivos persistentes para os detalhes completos. O prompt deve incluir os fatos necessários para escolher o trabalho correto sem depender apenas dessas referências.

## 10. Checklist de encerramento obrigatório

- [ ] Missão anterior marcada com estado real e critérios atualizados.
- [ ] Evidência por AC apontada em caminho persistente.
- [ ] Diff e working tree revistos.
- [ ] Branch, commit e PR verificados ou marcados `NOT_VERIFIED`.
- [ ] Testes executados e não executados diferenciados.
- [ ] Riscos, decisões, bloqueios e backlog atualizados.
- [ ] `PROJECT_STATE.md` e `MISSION_BOARD.md` coerentes.
- [ ] `CURRENT_CONTEXT.md` regenerado com fotografia atual.
- [ ] Arquivo de handoff criado em `07_STATE/HANDOFFS/`.
- [ ] `NEXT_SESSION_PROMPT.md` preenchido integralmente, autocontido e pronto para copiar.
- [ ] Próxima missão selecionada pela DAG, ou mesma missão selecionada para retomada/bloqueio.
- [ ] Usuário informado de que deve abrir um chat novo e colar o prompt integral.

Se qualquer item obrigatório falhar, a transferência continua `MISSION_INCOMPLETE` ou `BLOCKED`; não declarar encerramento perfeito.

## 11. Definição de sucesso da transferência

A transferência só está completa quando um modelo sem acesso ao chat anterior consegue, apenas com o prompt de `NEXT_SESSION_PROMPT.md` e o acesso autorizado ao repositório/documentos referenciados, identificar a missão correta, explicar as decisões relevantes, preservar trabalho existente e começar pelo primeiro passo seguro.
