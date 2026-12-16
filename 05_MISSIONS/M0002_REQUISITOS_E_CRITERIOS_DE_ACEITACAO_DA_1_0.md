# M0002 — Requisitos e critérios de aceitação da 1.0

**Fase:** P00  
**Ordem:** 01  
**Estado inicial:** `BLOCKED`  
**Estado atual:** `IN_REVIEW`  
**Dependências:** M0001 — DONE, evidência em `07_STATE/EVIDENCE/M0001/CLOSEOUT.md`.  
**Branch de missão:** `mission/M0002-requirements-baseline`  
**Base remota:** `main` em `6ad03478ae23a64c860ed96446a3ef36ee9e7c99`.  
**Baseline aprovada:** `CAPRI-1.0-RB-0.1` — aprovação explícita do usuário registrada em DEC-012 (2026-12-14).

## 1. Objetivo

Converter a visão, o diagnóstico e os requisitos existentes em uma baseline de produto 1.0 priorizada, verificável e rastreável.

## 2. Resultado esperado

Baseline de produto 1.0 com jornadas J1–J8, prioridades Must/Should/Could, inclusões e exclusões, requisitos funcionais e não funcionais, critérios observáveis, matriz requisito→missão→AC→teste e decisões pendentes com responsáveis e próximos passos.

## 3. Tarefas detalhadas

1. Revisar visão, diagnóstico remoto M0001, limitações e requisitos existentes.
2. Detalhar J1–J8 com sucesso, falha, cancelamento, autorização e recuperação.
3. Priorizar cada requisito Must/Should/Could e separar resultado de produto de solução técnica.
4. Definir critérios Given/When/Then ou equivalentes, incluindo negativos e limites.
5. Tornar requisitos de segurança, privacidade, confiabilidade, responsividade, observabilidade, recuperação, compatibilidade e distribuição verificáveis.
6. Delimitar providers, tools, Skills, agents, browser/MCP e Computer Use sem antecipar as missões de implementação.
7. Registrar decisões ainda pendentes sobre providers, storage, ferramentas iniciais, Skills, integrações, automação, voz/avatar, instalação/atualização, Windows e ARM64.
8. Completar rastreabilidade e submeter a baseline à revisão/aprovação humana.

## 4. Escopo e limites

- Esta é uma missão de requisitos e documentação. Não criar código, dependências, workflows, instaladores ou integrações.
- Não aprovar silenciosamente escolhas de provedor, modelo, formato de storage, embalagem, telemetria ou funcionalidades que dependam de decisão do usuário.
- Hipóteses reversíveis devem ser marcadas como propostas. Decisões com impacto em escopo, custo, privacidade, suporte ou segurança ficam pendentes até aprovação.
- Não marcar implementação como concluída: o snapshot remoto auditado em M0001 não continha aplicação Rust/GPUI.
- Working tree local original continua `NOT_VERIFIED`; a branch desta missão foi criada a partir do commit remoto conhecido e não prova estado local.

## 5. Entregáveis

- `02_PRODUCT/REQUIREMENT_BASELINE_1_0.md`
- `02_PRODUCT/REQUIREMENTS.md`
- `02_PRODUCT/V1_SCOPE.md`
- `02_PRODUCT/USER_JOURNEYS.md`
- `02_PRODUCT/ACCEPTANCE_TRACEABILITY.md`
- `02_PRODUCT/PLATFORM_SUPPORT.md`
- `02_PRODUCT/ERROR_CATALOG_AND_MESSAGES.md`
- `02_PRODUCT/OPEN_PRODUCT_DECISIONS.md`
- Evidência consolidada em `07_STATE/EVIDENCE/M0002/ACCEPTANCE_MATRIX.md`
- Estado, board, riscos, backlog, handoff e prompt de continuidade atualizados.

## 6. Critérios de aceitação

- [x] **AC-M0002-01 — PASS:** Todo requisito Must tem ID estável e critério verificável.
  - Evidência: baseline e catálogo `REQUIREMENTS.md`; ver `EVIDENCE/M0002/ACCEPTANCE_MATRIX.md`.
- [x] **AC-M0002-02 — PASS:** Escopo incluído/excluído da 1.0 está explícito.
  - Evidência: `V1_SCOPE.md` e seção 5 da baseline.
- [x] **AC-M0002-03 — PASS:** Jornadas críticas cobrem sucesso, erro, cancelamento e autorização.
  - Evidência: J1–J8 em `USER_JOURNEYS.md`.
- [x] **AC-M0002-04 — PASS:** Requisitos de segurança/privacidade e Windows não são vagos.
  - Evidência: NFR-001/NFR-002/NFR-007, `PLATFORM_SUPPORT.md` e decisões pendentes.
- [x] **AC-M0002-05 — PASS:** Matriz de rastreabilidade não tem Must órfão.
  - Evidência: cada FR/NFR Must mapeado em `ACCEPTANCE_TRACEABILITY.md`.
- [x] **AC-M0002-06 — PASS:** Decisões pendentes têm responsável e próximo passo.
  - Evidência: `OPEN_PRODUCT_DECISIONS.md`.
- [x] **AC-M0002-07 — PASS:** Baseline de requisitos revisada, aprovada e versionada.
  - Versão aprovada: `CAPRI-1.0-RB-0.1`.
  - Evidência de aprovação: mensagem explícita do usuário “Aprovei AC-M0002-07”, registrada em `01_GOVERNANCE/DECISION_LOG.md` como DEC-012 (2026-12-14).

## 7. Plano de validação

- Conferir consistência entre requisito, prioridade, jornada, missão, AC e evidência futura.
- Verificar que cada FR/NFR Must tem pelo menos um teste ou validação futura identificada.
- Verificar que propostas ainda sem aprovação aparecem como pendentes e não como decisões canônicas.
- Validar links e nomes de arquivos no próprio repositório.
- Não executar testes de aplicação: não existe código de produto no snapshot-base auditado. Essa ausência não é reportada como teste aprovado.

## 8. Riscos e bloqueios específicos

| ID | Risco | Impacto | Mitigação/evidência | Estado |
|---|---|---|---|---|
| M0002-R1 | Detalhes ainda pendentes podem ser confundidos com decisões de escopo aprovadas | Implementação pode adotar provider, storage ou integração não escolhidos | Baseline aprovada separa limites ratificados de decisões nominais/técnicas abertas em `OPEN_PRODUCT_DECISIONS.md` | MITIGATED — decisões específicas continuam abertas |
| M0002-R2 | Rastreabilidade insuficiente entre Must e missão/teste | Requisito pode ficar sem implementação ou prova | Matriz individual para cada FR/NFR e AC exato | MITIGATED — revisão humana pendente |
| M0002-R3 | Ciclo de vida do Windows 10 interpretado como suporte de segurança | Risco de release e comunicação enganosa | Matriz de SO e aviso de lifecycle com fontes oficiais Microsoft | MITIGATED — risco de produto permanece |

## 9. Relatório de execução — parcial

- **Data/ambiente:** 2026-12-14, revisão documental remota por integração GitHub.
- **Repositório:** `macrifilho13-netizen/Capri`.
- **Base de `main`:** `6ad03478ae23a64c860ed96446a3ef36ee9e7c99`.
- **Branch:** `mission/M0002-requirements-baseline`.
- **PR:** [#4 — M0002: baseline de requisitos da Capri 1.0](https://github.com/macrifilho13-netizen/Capri/pull/4), aberta para revisão; não mesclada.
- **Resumo:** baseline de requisitos 1.0 elaborada; jornadas detalhadas; matriz FR/NFR individual; decisões materiais registradas como pendentes; lifecycle Windows atualizado com fonte oficial.
- **Critérios aprovados documentalmente:** 7/7.
- **Critérios reprovados:** 0.
- **Critérios não verificados:** 0.
- **Validações executadas:** leitura das entradas de produto/arquitetura/governança; inspeção dos ACs das missões relacionadas; conferência documental de IDs e relações; pesquisa da documentação oficial Microsoft para Windows 10 ESU.
- **Não executados:** build, Cargo, lint, testes de aplicação, UI, runtime, integração de provider, testes Windows e testes de instalação — fora do escopo de requisitos e sem aplicação implementada no snapshot auditado.
- **Working tree local:** `NOT_VERIFIED`.
- **Estado atual:** `IN_REVIEW` até integração da PR #4; os 7 critérios estão PASS. Merge requer autorização humana separada.

## 10. Encerramento

AC-M0002-07 foi aprovado pelo usuário e os 7 critérios estão PASS. M0002 permanece `IN_REVIEW` enquanto a PR #4 não for integrada. A aprovação do critério não autoriza merge: solicitar aprovação específica para essa ação. Não iniciar M0003 neste chat.

## 11. Prompt de retomada

Consultar `09_PROMPTS/NEXT_SESSION_PROMPT.md`. Enquanto M0002 não estiver DONE, o próximo chat deve retomar M0002, revisar feedback do usuário e não iniciar missão posterior.
