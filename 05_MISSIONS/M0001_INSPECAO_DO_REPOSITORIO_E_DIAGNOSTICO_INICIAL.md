# M0001 — Inspeção do repositório e diagnóstico inicial

**Fase:** P00  
**Ordem:** 00  
**Estado inicial:** `READY`  
**Dependências:** Nenhuma  
**Peso inicial:** 1 unidade no roadmap documental.

## 1. Objetivo

Descobrir e documentar o estado real do repositório Capri antes de qualquer intervenção.

## 2. Resultado esperado

Relatório factual com repo/commit, estrutura, tecnologia, build, testes, CI, segurança, componentes existentes, lacunas e riscos.

## 3. Por que esta missão existe

Esta missão transforma uma parte do roadmap em resultado verificável. Ela não autoriza executar trabalho de missões futuras. O foco é produzir a menor entrega completa que satisfaça os requisitos associados, mantenha a arquitetura e reduza os riscos descritos.

## 4. Entradas obrigatórias

- `AI_RULES.md` e `AGENTS.md`.
- `01_GOVERNANCE/OPERATING_CONTRACT.md`, `DEFINITION_OF_DONE.md`, `SECURITY_RULES.md`, `HUMAN_APPROVALS.md`.
- `02_PRODUCT/PRODUCT_VISION.md`, `V1_SCOPE.md`, `REQUIREMENTS.md`, `ACCEPTANCE_TRACEABILITY.md`.
- `03_ARCHITECTURE/ARCHITECTURE_PRINCIPLES.md` e documentos do domínio correspondente.
- `04_ROADMAP/ROADMAP.md` e `PHASE_GATES.md`.
- `07_STATE/PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md`.
- Entregáveis/evidências de todas as dependências: Nenhuma.

## 5. Tarefas detalhadas

1. Confirmar repositório e identidade de acesso sem inferir URL.
2. Registrar branch principal, commit-base, branches e referências remotas preexistentes, histórico remoto e PRs existentes. Inspecionar a working tree e alterações locais somente quando o workspace original estiver acessível; caso contrário, registrar `NOT_VERIFIED`, sem inferir que esteja limpa.
3. Inventariar diretórios, crates/módulos, dependências, workflows, documentação e artefatos.
4. Identificar build/test/lint/CI atuais e executá-los somente se forem seguros e não destrutivos.
5. Mapear funcionalidades existentes como presente, parcial, ausente ou desconhecida.
6. Comparar a realidade com as decisões Rust + GPUI, Windows e painel próprio.
7. Registrar riscos, questões abertas e proposta de ajuste do plano, sem implementar.

## 6. Limites e não objetivos

- Não implementar escopo pertencente a outra missão.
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

- [x] **AC-M0001-01:** O repositório e commit estão identificados por evidência.
  - Evidência: `07_STATE/EVIDENCE/M0001/AC-M0001-01.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [x] **AC-M0001-02:** Estado remoto Git inicial — branch principal, commit-base, referências/branches remotas preexistentes, histórico remoto e PRs existentes — foi identificado e documentado, comprovando que nenhuma referência ou alteração remota preexistente foi perdida, sobrescrita ou reescrita durante a missão. A working tree local e alterações não publicadas permanecem explicitamente `NOT_VERIFIED` quando inacessíveis e não integram este critério.
  - Evidência: `07_STATE/EVIDENCE/M0001/AC-M0001-02.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [x] **AC-M0001-03:** Inventário cobre código, dependências, build, testes, CI e docs.
  - Evidência: `07_STATE/EVIDENCE/M0001/AC-M0001-03.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [x] **AC-M0001-04:** Cada conclusão material aponta para arquivo, comando ou observação real.
  - Evidência: `07_STATE/EVIDENCE/M0001/AC-M0001-04.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [x] **AC-M0001-05:** Nenhum arquivo/configuração do produto foi alterado durante M0001.
  - Evidência: `07_STATE/EVIDENCE/M0001/AC-M0001-05.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [x] **AC-M0001-06:** Relatório de diagnóstico e riscos foi salvo em 07_STATE.
  - Evidência: `07_STATE/EVIDENCE/M0001/AC-M0001-06.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.

## 9. Plano de validação

- Apenas comandos e consultas read-only durante a inspeção.
- Não executar install/update/build que altere arquivos gerados sem avaliar antes o efeito.
- Não editar arquivos do produto. A criação da branch e da PR exclusivamente documentais foi autorizada separadamente e registrada no handoff; não constitui autorização para alterar produto, código ou arquitetura.
- Capturar branch principal, commit, refs remotas preexistentes, histórico, PRs e árvore; capturar `git status` e alterações locais somente se o workspace original estiver acessível, mantendo-as `NOT_VERIFIED` se não estiver.
- Qualquer teste de build que gere arquivos deve ser identificado e seu efeito controlado; a regra read-only prevalece.

## 10. Riscos e bloqueios específicos

| ID | Risco | Impacto | Mitigação/evidência | Estado |
|---|---|---|---|---|
| M0001-R1 | Premissa ou dependência técnica divergente do estado real | Pode invalidar implementação | Confirmar em fonte oficial e ambiente real antes da decisão | OPEN |
| M0001-R2 | Evidência incompleta | Falsa conclusão | Manter AC como `NOT_VERIFIED` até validação | OPEN |

## 11. Relatório de execução

## Relatório de execução (preencher ao concluir)

- Data/ambiente: 2026-12-14; inspeção remota por integração GitHub, sem working tree local.
- Repo/branch/commit: macrifilho13-netizen/Capri; main em 87746ec1822ac9d6ae9d87d529ceab2cfd3a5710; branch de revisão mission/M0001-repository-diagnostic (HEAD vigente na PR #2).
- Resumo: inventário remoto concluído; estado remoto preservado; AC-M0001-02 revisado por DEC-011; estado local permanece NOT_VERIFIED.
- Arquivos/artefatos alterados: apenas documentos de governança, missão, estado, evidência, handoff e prompt na branch documental; lista exata na PR #2.
- Validações executadas e resultados: consultas remotas de branches, commits, histórico, PRs, árvore e comparação da branch; nenhum build/teste local executado.
- Critérios aprovados: 6/6 (100% no escopo formal vigente).
- Critérios reprovados: 0
- Critérios não verificados: 0 no escopo dos seis ACs; working tree e alterações locais permanecem NOT_VERIFIED fora do AC-M0001-02.
- Riscos residuais: working tree local não observada; limitação aceita exclusivamente para M0001 por DEC-011; R-002 a R-012 conforme registro de riscos.
- Decisões/CRs: DEC-011 — revisão formal de escopo do AC-M0001-02, autorizada pelo usuário.
- Estado atual: `IN_REVIEW`; 6/6 AC PASS no escopo revisado; PR #2 aguarda revisão humana, sem merge.

## 12. Encerramento

Aplicar DoD. Só alterar estado para `DONE` após todos os AC obrigatórios estarem `PASS` ou `N/A_APPROVED`, entregáveis revisados e riscos críticos resolvidos/aceitos. Se houver critério em aberto, estado permanece `IN_PROGRESS`, `IN_REVIEW` ou `BLOCKED`. Atualizar `07_STATE/PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md`, `BACKLOG.md` e `DECISION_LOG.md` quando aplicável.

## 13. Prompt de execução

> ## Prompt autocontido para executar M0001

Você é o agente de desenvolvimento da Capri. Antes de atuar, leia `README.md`, `AGENTS.md`, `AI_RULES.md`, `QUICK_REFERENCE.md`, `01_GOVERNANCE/OPERATING_CONTRACT.md`, `01_GOVERNANCE/DEFINITION_OF_DONE.md`, `01_GOVERNANCE/SECURITY_RULES.md`, `01_GOVERNANCE/HUMAN_APPROVALS.md`, `01_GOVERNANCE/DECISION_LOG.md`, `02_PRODUCT/PRODUCT_VISION.md`, `02_PRODUCT/V1_SCOPE.md`, `02_PRODUCT/REQUIREMENTS.md`, `03_ARCHITECTURE/ARCHITECTURE_PRINCIPLES.md`, `04_ROADMAP/ROADMAP.md`, `07_STATE/PROJECT_STATE.md`, `07_STATE/MISSION_BOARD.md` e esta missão integralmente.

Confirme repositório, branch principal, commit-base, referências remotas e PRs. Inspecione a working tree local somente se o workspace original estiver acessível; caso contrário, mantenha `NOT_VERIFIED` e respeite o limite aprovado em DEC-011. Execute exclusivamente **M0001 — Inspeção do repositório e diagnóstico inicial**. Objetivo: Descobrir e documentar o estado real do repositório Capri antes de qualquer intervenção. Resultado esperado: Relatório factual com repo/commit, estrutura, tecnologia, build, testes, CI, segurança, componentes existentes, lacunas e riscos. Siga tarefas, limites e ACs. Não invente estado, APIs, comandos ou resultados. Faça mudanças incrementais e preserve trabalho existente. Para tecnologias mutáveis, consulte a documentação oficial da revisão realmente usada. Não faça merge/publicação/ação sensível sem aprovação humana. Ao terminar, valide cada AC no escopo vigente, atualize estado/board/risco/backlog/decisões, mantenha a limitação local explicitamente `NOT_VERIFIED`, preencha este relatório e escreva o próximo prompt em `09_PROMPTS/NEXT_SESSION_PROMPT.md`. Não faça merge sem aprovação humana e não inicie M0002. Apresente resumo, evidências, testes e limitações. Se bloqueado, pare no limite seguro e registre o próximo passo específico.


## 14. Revisão formal do AC-M0001-02 — DEC-011

**Aprovada em:** 2026-12-14, por autorização explícita do usuário.

O critério AC-M0001-02 passa a avaliar a preservação e documentação do estado **remoto** do GitHub: branch principal e commit-base, branches/referências remotas preexistentes, histórico remoto e PRs existentes, incluindo a comprovação de que as referências preexistentes não foram perdidas, sobrescritas ou reescritas durante M0001.

A working tree local, arquivos não commitados e alterações ainda não publicadas permanecem fora do escopo verificável deste critério quando o workspace original não estiver acessível. Esses estados devem continuar identificados como `NOT_VERIFIED`; esta revisão não declara uma working tree limpa nem autoriza descartar ou sobrescrever alterações locais.

A decisão e seus limites estão registrados em `01_GOVERNANCE/DECISION_LOG.md` (DEC-011).