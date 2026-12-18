# PROMPT DE CONTINUIDADE — CAPRI / M0008

Repo: https://github.com/lmacrifilho-prog/Capri

## Gate obrigatório antes de iniciar

1. Consulte PR #6: https://github.com/lmacrifilho-prog/Capri/pull/6.
2. Confirme que está MERGED e obtenha o SHA do merge commit. Se ainda não estiver integrada, não iniciar alterações de M0008.
3. Confirme que main aponta para a integração M0007 e verifique a CI pós-merge; não herdar PASS de uma branch sem verificar o estado atual.
4. Crie uma branch exclusiva para M0008 a partir do HEAD atual de main; registre branch, SHA e estado remoto.

## Missão ativa

**M0008 — Conversação, contexto e histórico**
Documento oficial: 05_MISSIONS/M0008_CONVERSACAO_CONTEXTO_E_HISTORICO.md
Dependências: M0006 e M0007 — ambas DONE por evidência após merge da PR #6.
Objetivo: entregar o fluxo central de conversa com contexto explícito, histórico persistente e cancelamento.

Antes de atuar, leia integralmente:
- README.md, AGENTS.md, AI_RULES.md, QUICK_REFERENCE.md;
- 01_GOVERNANCE/OPERATING_CONTRACT.md, DEFINITION_OF_DONE.md, SECURITY_RULES.md, HUMAN_APPROVALS.md, DECISION_LOG.md;
- 02_PRODUCT/PRODUCT_VISION.md, V1_SCOPE.md, REQUIREMENTS.md, ACCEPTANCE_TRACEABILITY.md, OPEN_PRODUCT_DECISIONS.md;
- 03_ARCHITECTURE/ARCHITECTURE_PRINCIPLES.md e ADRs relevantes;
- 04_ROADMAP/ROADMAP.md, PHASE_GATES.md;
- 07_STATE/PROJECT_STATE.md, MISSION_BOARD.md, RISK_REGISTER.md, BACKLOG.md;
- a missão M0008 e as evidências completas das dependências M0006/M0007.

## Critérios M0008 — iniciar todos como NOT_VERIFIED

- AC-01: usuário envia e recebe resposta em fluxo testado.
- AC-02: histórico preserva ordem/consistência após restart.
- AC-03: streaming/completed/cancelled/failed são estados distintos.
- AC-04: contexto enviado é minimizado e explicável.
- AC-05: cancelamento não apresenta resposta parcial como completa.
- AC-06: falhas não corrompem conversa nem travam UI.
- AC-07: política de exclusão e anexos está testada/documentada.

## Limites obrigatórios

- A tela Conversas do shell M0006 ainda é placeholder; não afirmar que conversa já está implementada.
- O provider aprovado é Ollama local (DEC-013), mas o adapter de M0007 cobre discovery/configuração/teste de conexão, não prova por si só geração de respostas ou streaming. Verificar a API e versão oficialmente suportadas antes de implementar.
- Não presumir streaming, structured output, multimodalidade ou cancelamento total. Marcar capability como suportada somente com evidência.
- Histórico local por padrão; sem sincronização ou telemetria de conteúdo por padrão.
- **B-002 continua OPEN:** retenção, criptografia adicional, backup/restore e exclusão de histórico. Não implementar exclusão irreversível ou limpeza de derivados/índices sem decisão do responsável de produto.
- **B-007 continua OPEN:** definir troca explícita de modelo ativo após startup e o que ocorre com requisições/conversas em andamento; não fazer hot-swap implícito.
- Não adicionar anexos, backup automático ou export/import além do escopo aprovado. Tratar AC-07 como gate de política: propor opções e pedir decisão antes de comportamento destrutivo.
- Operações destrutivas, push, merge e publicação seguem HUMAN_APPROVALS.md.

## Método

1. Fazer inventário read-only do código atual, placeholders, contratos e dependências; confirmar se há trabalho preexistente.
2. Mapear requisitos para camadas Domain/Application/Infrastructure/Desktop; preservar GPUI somente na UI.
3. Propor contratos conversation/message/part, estados, context builder, storage e cancellation antes de implementar.
4. Separar decisões técnicas de produto. Não mudar baseline nem adicionar dependências críticas sem justificativa/review e aprovação quando exigida.
5. Implementar incrementalmente, executar testes de domínio, aplicação, storage, UI e integração do provider; validar Windows x64 e GUI conforme disponibilidade.
6. Atualizar evidência individual AC-01..07, missão M0008, PROJECT_STATE, MISSION_BOARD, RISK_REGISTER, BACKLOG e este prompt.
7. Não marcar PASS sem evidência específica. Se política crítica estiver pendente, manter o critério correspondente NOT_VERIFIED/BLOCKED e continuar apenas no subescopo seguro.

Ao concluir, apresentar os commits/PRs, testes, evidências, limitações e riscos residuais. Não fazer merge da PR M0008 sem autorização específica.