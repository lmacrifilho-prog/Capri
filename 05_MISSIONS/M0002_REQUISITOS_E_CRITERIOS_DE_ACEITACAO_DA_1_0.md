# M0002 — Requisitos e critérios de aceitação da 1.0

**Fase:** P00  
**Ordem:** 01  
**Estado inicial:** `BLOCKED`  
**Estado atual:** `DONE`  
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

## 9. Relatório final de execução

- **Data/ambiente:** 2026-12-14, revisão documental remota via integração GitHub; encerramento confirmado às 23:32:37 (America/Sao_Paulo).
- **Repositório:** `macrifilho13-netizen/Capri`.
- **Base inicial da missão:** `main` em `6ad03478ae23a64c860ed96446a3ef36ee9e7c99`.
- **Branch da missão:** `mission/M0002-requirements-baseline`, head aprovado `dcb9b19db821a0f43b901eb939c68c63ecfd8d51`.
- **PR:** [#4 — M0002: baseline aprovada de requisitos da Capri 1.0](https://github.com/macrifilho13-netizen/Capri/pull/4) — `CLOSED / MERGED`.
- **Commit de integração:** `e401f4e46dfcb754f5b3b8429025d1525c8d2314`; verificado como HEAD de `main` após o merge.
- **Escopo integrado:** 20 arquivos, 3 commits; alterações exclusivamente documentais e de governança.
- **Critérios:** 7/7 PASS; 0 FAIL; 0 NOT_VERIFIED.
- **Validações executadas:** revisão documental, rastreabilidade e consistência da baseline; revalidação do estado da PR #4 após o merge e leitura direta da referência `main`.
- **Não executados:** build, Cargo, lint, testes de aplicação, UI, runtime, provider, storage, Computer Use, testes Windows e instalação. M0002 é uma missão documental e não alterou código nem workflows.
- **Working tree local original:** `NOT_VERIFIED`; a integração GitHub não a observa.
- **Implementação funcional:** permanece em 0,0% confirmada; este encerramento não declara a aplicação implementada.
- **Estado final:** `DONE`, após todos os AC PASS e integração autorizada/verificada da PR #4.

A sincronização desta conclusão nos arquivos de estado está sendo preparada em branch documental separada, sem alteração direta de `main` e sem executar a missão seguinte.

## 10. Encerramento

M0002 está formalmente **DONE**: AC-M0002-01..07 estão PASS, a baseline `CAPRI-1.0-RB-0.1` foi aprovada por DEC-012 e a PR #4 foi integrada na `main` no commit `e401f4e46dfcb754f5b3b8429025d1525c8d2314`.

M0003 passa a satisfazer sua dependência documental e fica **READY**, mas não foi iniciada neste chat. A prontidão da DAG não substitui autorização explícita do usuário para iniciar uma nova missão.

A implementação funcional da Capri continua não confirmada (0,0% no snapshot auditado). Nenhum build ou teste de aplicação foi executado em M0002.

## 11. Prompt de retomada

Consultar `09_PROMPTS/NEXT_SESSION_PROMPT.md`. O próximo chat deve reconciliar a integração PR #4 e a atualização documental de encerramento. M0003 está READY, porém deve aguardar comando explícito do usuário para começar. Não iniciar implementação automaticamente.
