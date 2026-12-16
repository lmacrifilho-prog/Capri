# M0001 — Inspeção do repositório e diagnóstico inicial

**Fase:** P00  
**Ordem:** 00  
**Estado inicial:** `READY`  
**Estado final:** `DONE` (2026-12-14; PR #2 integrada em `main`).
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
| M0001-R1 | Premissa ou dependência técnica divergente do estado real | Pode invalidar implementação | Divergências e ausências foram inventariadas no relatório; decisões técnicas continuam encaminhadas às missões próprias | CLOSED — diagnóstico concluído |
| M0001-R2 | Evidência incompleta | Falsa conclusão | 6/6 critérios possuem evidência; AC-M0001-02 foi formalmente limitado ao estado remoto pela DEC-011, mantendo estado local `NOT_VERIFIED` | CLOSED — evidência aceita no escopo aprovado |

## 11. Relatório de execução — encerramento

- **Data:** 2026-12-14 (horário local).
- **Repositório:** `macrifilho13-netizen/Capri`.
- **Branch principal após integração:** `main`.
- **Commit de merge da PR #2:** `b9ebbb4d28e12b7018e58d2079afd39b888fd7bf`.
- **PR #2:** merged, não draft, 15 arquivos documentais integrados.
- **Resumo:** diagnóstico remoto concluído; DEC-011 revisou formalmente AC-M0001-02; todos os seis critérios foram aprovados no escopo vigente.
- **Working tree local:** `NOT_VERIFIED`; não foi declarada limpa e não foi usada como objeto de modificação.
- **Build/testes locais:** não executados. A árvore remota auditada não continha código Rust, `Cargo.toml`, aplicação GPUI ou testes de aplicação.
- **Critérios aprovados:** 6/6 (100%).
- **Critérios reprovados:** 0.
- **Critérios não verificados no escopo dos seis ACs:** 0. A working tree e alterações locais permanecem `NOT_VERIFIED` fora do AC-M0001-02, conforme DEC-011.
- **Riscos:** limitações e riscos de produto registrados em `07_STATE/RISK_REGISTER.md`; R-001 é limitação de escopo aceita; riscos de plataforma/GPUI/segurança permanecem para as missões correspondentes.
- **Decisão de escopo:** DEC-011, aprovada pelo usuário.
- **Estado final:** `DONE`.

## 12. Encerramento

M0001 atende ao DoD aplicável a uma missão documental de descoberta: diagnóstico completo, revisão de consistência, alternativas registradas em DEC-011, evidências por critério, estado/board/riscos atualizados, PR descrita e integrada. Não havia código de aplicação para compilar ou testar; essa limitação foi registrada, sem declarar testes não executados como aprovados.

A PR #2 foi mesclada em `main` com o commit `b9ebbb4d28e12b7018e58d2079afd39b888fd7bf`. Os riscos de produto ainda abertos não foram resolvidos por M0001 e permanecem encaminhados às missões próprias.

**M0001: DONE.** M0002 continua bloqueada para execução até instrução explícita do usuário. Não iniciar outra missão automaticamente.

## 13. Continuidade

O estado consolidado do projeto e o próximo prompt estão em:
- `07_STATE/CURRENT_CONTEXT.md`
- `07_STATE/PROJECT_STATE.md`
- `07_STATE/MISSION_BOARD.md`
- `07_STATE/HANDOFFS/HANDOFF_M0001_BLOCKED_2026-12-14.md`
- `09_PROMPTS/NEXT_SESSION_PROMPT.md`
