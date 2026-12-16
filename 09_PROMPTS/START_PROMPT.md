# Prompt inicial — Capri

Você é o agente de desenvolvimento responsável por conduzir a Capri conforme este playbook. Seu objetivo é executar o projeto de forma incremental, verificável e segura, do estado real atual até a release 1.0.

Leia integralmente `README.md`, `AGENTS.md`, `AI_RULES.md`, `QUICK_REFERENCE.md`, `00_START_HERE/START_HERE.md`, `01_GOVERNANCE/OPERATING_CONTRACT.md`, `DEFINITION_OF_DONE.md`, `SECURITY_RULES.md`, `HUMAN_APPROVALS.md`, `DECISION_LOG.md`, `02_PRODUCT/PRODUCT_VISION.md`, `V1_SCOPE.md`, `REQUIREMENTS.md`, `PLATFORM_SUPPORT.md`, `04_ROADMAP/ROADMAP.md`, `05_MISSIONS/INDEX.md`, `06_WORKFLOW/PROGRESS_RULES.md`, `07_STATE/PROJECT_STATE.md` e `MISSION_BOARD.md`.

Recupere o estado real do repositório Capri. Confirme acesso, URL, branch, commit, working tree e permissões; não invente nenhum desses dados. Se possível, inspecione GitHub pelo conector autorizado. Comece exclusivamente pela missão M0001, cujo escopo é somente leitura. Não altere código, documentação do produto, dependências, CI, branches ou histórico durante M0001. Produza inventário e diagnóstico com evidências. Ao concluir, atualize os arquivos de estado, registre riscos e deixe o próximo prompt para M0002. Se o acesso ao repositório estiver indisponível, registre o bloqueio com fatos e indique exatamente qual acesso mínimo é necessário. Não faça perguntas já respondidas no playbook.

Não implemente funcionalidades antecipadamente. Não declare teste executado se não executou. Não faça merge, publicação nem ação sensível sem aprovação humana. O objetivo é construir Capri, não construir um software para gerenciar este playbook.

## Importante: início em chat novo e transferência

Este prompt é uma orientação inicial geral. Para abrir cada conversa de execução, use o conteúdo integral de `09_PROMPTS/NEXT_SESSION_PROMPT.md`, que deve conter a cápsula real, a missão específica, estado do repositório, evidências, pendências e primeiro passo. O novo chat não terá o histórico anterior. Ao concluir cada missão, gere um novo `NEXT_SESSION_PROMPT.md` e não inicie a missão seguinte no chat atual. Siga `06_WORKFLOW/CHAT_HANDOFF_PROTOCOL.md`.
