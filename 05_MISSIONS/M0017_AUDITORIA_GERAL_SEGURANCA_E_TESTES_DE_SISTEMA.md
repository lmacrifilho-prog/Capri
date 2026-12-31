# M0017 — Auditoria geral, segurança e testes de sistema

**Fase:** P06  
**Ordem:** 16  
**Estado inicial:** BLOCKED  
**Dependências:** M0012, M0014, M0015, M0016; missão de implementação de voz aprovada e DONE quando M0016=INCLUDE  
**Peso inicial:** 1 unidade no roadmap documental.

## 1. Objetivo

Validar Capri integrada contra requisitos, riscos, ameaças e cenários de uso da 1.0, incluindo a experiência de voz somente se M0016 tiver decisão INCLUDE e a implementação necessária tiver sido concluída por missão/CR válida.

## 2. Resultado esperado

Relatório de QA/security, suites integradas, matriz de compatibilidade, riscos e decisão de release candidate. A validação deve provar os modos de voz aprovados ou registrar N/A_APPROVED quando M0016 tiver decidido DEFER.

## 3. Por que esta missão existe

Esta missão transforma uma parte do roadmap em resultado verificável. Ela não autoriza executar trabalho de missões futuras. O foco é produzir a menor entrega completa que satisfaça os requisitos associados, mantenha a arquitetura e reduza os riscos descritos.

## 4. Entradas obrigatórias

- AI_RULES.md e AGENTS.md.
- 01_GOVERNANCE/OPERATING_CONTRACT.md, DEFINITION_OF_DONE.md, SECURITY_RULES.md e HUMAN_APPROVALS.md.
- 02_PRODUCT/PRODUCT_VISION.md, V1_SCOPE.md, REQUIREMENTS.md e ACCEPTANCE_TRACEABILITY.md.
- 03_ARCHITECTURE/ARCHITECTURE_PRINCIPLES.md e documentos do domínio correspondente.
- 04_ROADMAP/ROADMAP.md e PHASE_GATES.md.
- 07_STATE/PROJECT_STATE.md, MISSION_BOARD.md e RISK_REGISTER.md.
- Entregáveis/evidências das dependências M0012, M0014, M0015 e M0016.
- Se M0016=INCLUDE: missão/CR de implementação de voz concluída e listada como predecessora explícita de M0017 na DAG, ADR, contratos, testes, evidências de privacidade e matriz de hardware.
- Se M0016=DEFER: aprovação humana e evidência da exclusão formal da voz/avatar da 1.0.

## 5. Tarefas detalhadas

1. Revisar rastreabilidade completa e critérios de todos requisitos Must.
2. Executar unit/integration/UI/system tests nos ambientes disponíveis.
3. Executar threat review e testes negativos de tools/Skills/agents/MCP/Computer Use.
4. Auditar dependências, licenças, secrets, configuração e update.
5. Testar persistência, migração, backup/restore e exclusão.
6. Executar testes de compatibilidade Windows 10 22H2 e Windows 11 registrados.
7. Avaliar performance/estabilidade sem inventar métricas; comparar com baselines.
8. Se voz estiver INCLUDE e implementada: testar OFF, WAKE_WORD e CONTINUOUS_CONVERSATION; validar que o TTS é independente da captura; exercitar follow-up, endpointing e interrupção.
9. No modo WAKE_WORD, verificar com fixtures de áudio controladas e testes físicos autorizados que fala ambiente sem a palavra não vira transcrição visível, mensagem, histórico nem envio a provider; medir falsos positivos/negativos sem alegar identificação do locutor.
10. No modo CONTINUOUS_CONVERSATION, verificar VAD/endpointing, abertura/encerramento de turnos, pausa, ruído, cancelamento e indicador persistente de microfone ativo.
11. Testar desconexão do dispositivo, permissão revogada, falha do ASR/TTS, timeout, encerramento da aplicação e desligamento manual; nenhuma falha pode reativar captura sem nova autorização.
12. Verificar que wake phrase e fala não contornam Policy Engine, Effect Dispatcher, budgets, preview, aprovação e verificação de pós-condição.
13. Testar que reprodução da própria voz não causa loop de ativação ou interrupção indevida; replay externo continua classificado como risco, não como autenticação.
14. Medir CPU/RAM/latência de wake, endpoint e TTFT nos hardwares aprovados; identificar claramente medições reais, estimativas e ambientes não cobertos.
15. Classificar bugs, risco residual e recomendar GO/NO-GO.

## 6. Limites e não objetivos

- Não implementar escopo pertencente a outra missão.
- Não alterar baseline, arquitetura, permissões ou dependências críticas sem CR aprovada.
- Não presumir que API, versão, serviço, microfone ou modelo funciona sem verificar fonte oficial e testar.
- Não descartar alteração preexistente do usuário.
- Não transformar protótipo, mock ou stub em alegação de comportamento real.
- Nenhum teste pode coletar áudio de terceiros sem autorização e aviso.
- Não manter gravações de teste além do necessário; fixtures e logs devem ser controlados e sanitizados.
- Palavra de ativação não é autenticação.
- Voice command não substitui aprovação de operações sensíveis.
- Operações externas, destrutivas, privilegiadas, push, merge e publicação seguem HUMAN_APPROVALS.md.
- Se M0016=DEFER, não adicionar dependências de áudio ao produto nem marcar voz como funcional.

## 7. Entregáveis

- Relatório de QA/security e recomendação GO/NO-GO.
- Suites e relatórios de teste reproduzíveis.
- Matriz de compatibilidade e desempenho.
- Threat review e relatório de riscos residuais.
- Evidência por critério em 07_STATE/EVIDENCE/M0017/.
- Atualização desta missão, state, board, risks, backlog e handoff.

## 8. Critérios de aceitação

- [ ] **AC-M0017-01:** Todos os requisitos Must possuem evidência aprovada ou exceção humana formal.
  - Evidência: 07_STATE/EVIDENCE/M0017/AC-M0017-01.md.
  - Estado inicial: NOT_VERIFIED.
- [ ] **AC-M0017-02:** Testes críticos passaram nos ambientes listados.
  - Evidência: AC-M0017-02.md.
  - Estado inicial: NOT_VERIFIED.
- [ ] **AC-M0017-03:** Nenhum risco crítico aberto sem mitigação/aprovação formal.
  - Evidência: AC-M0017-03.md.
  - Estado inicial: NOT_VERIFIED.
- [ ] **AC-M0017-04:** Auditoria não encontra segredo exposto no diff/artefato.
  - Evidência: AC-M0017-04.md.
  - Estado inicial: NOT_VERIFIED.
- [ ] **AC-M0017-05:** Compatibilidade e lifecycle de SO estão comunicados corretamente.
  - Evidência: AC-M0017-05.md.
  - Estado inicial: NOT_VERIFIED.
- [ ] **AC-M0017-06:** Relatório de QA/security e GO/NO-GO foi revisado.
  - Evidência: AC-M0017-06.md.
  - Estado inicial: NOT_VERIFIED.
- [ ] **AC-M0017-07:** Se voz for INCLUDE, todos os modos, estados de captura, follow-up, cancelamento, falhas de dispositivo e separação de TTS/ASR possuem testes e evidência real nos hardwares declarados; se DEFER, N/A_APPROVED aponta para a decisão M0016.
  - Evidência: AC-M0017-07.md e relatórios de voz.
  - Estado inicial: NOT_VERIFIED.
- [ ] **AC-M0017-08:** Voz não contorna policy/approval; captura e transmissão respeitam consentimento; wake phrase não é tratada como identidade; áudio ambiente não é persistido ou roteado fora da política.
  - Evidência: AC-M0017-08.md e threat review.
  - Estado inicial: NOT_VERIFIED.

## 9. Plano de validação

- Validar cada entregável contra critério associado.
- Cobrir fluxos positivos, negativos, limites, timeout/cancelamento e regressão.
- Para voz: testar wake isolada, comando junto ao nome, fala sem nome, falsos positivos/negativos, eco, replay, VAD, pausa, follow-up vencido/renovado, interrupção, permissão negada/revogada, dispositivo removido e falha de worker.
- Testes automatizados de áudio devem usar fixtures controladas; teste físico exige autorização explícita e ambiente descrito.
- Registrar hardware, SO/build, modelo/versão, configuração, comandos e exit codes; sanitizar dados.
- Se dependência, hardware ou serviço estiver indisponível, registrar NOT_VERIFIED e impacto. Não substituir teste real por mock.

## 10. Riscos e bloqueios específicos

| ID | Risco | Impacto | Mitigação/evidência | Estado |
|---|---|---|---|---|
| M0017-R1 | Premissa ou dependência divergente do estado real | Pode invalidar implementação | Confirmar em fonte oficial e ambiente real | OPEN |
| M0017-R2 | Evidência incompleta | Falsa conclusão | Manter AC como NOT_VERIFIED | OPEN |
| M0017-R3 | Teste de voz cobre somente ambiente sintético | Não comprova robustez no microfone real | Separar fixture e teste físico; declarar hardwares testados | OPEN |
| M0017-R4 | Áudio ambiente ou replay ativa a assistente | Exposição/ativação indevida | Limites de wake, indicator, controle OFF e threat review; não tratar como autenticação | OPEN |
| M0017-R5 | Voz inicia side effect sem aprovação | Impacto externo não autorizado | Provar passagem obrigatória por Policy Engine/Effect Dispatcher | OPEN |

## 11. Relatório de execução

Preencher ao encerrar: data/ambiente; repo/branch/commit; resumo; arquivos alterados; testes/resultados; critérios PASS/FAIL/NOT_VERIFIED/N/A_APPROVED; riscos residuais; decisões/CRs; limitações; recomendação GO/NO-GO.

## 12. Encerramento

DONE exige ACs obrigatórios aprovados por evidência, CI concluída e riscos críticos tratados/aceitos formalmente. Critérios de voz só podem ser N/A_APPROVED com decisão DEFER válida. Critérios não testados permanecem NOT_VERIFIED. Se houver critério em aberto, manter IN_PROGRESS, IN_REVIEW ou BLOCKED. Atualizar state/board/risks/backlog/decisions e handoff.

## 13. Prompt de execução

> ## Prompt autocontido para executar M0017
>
> Você é o agente de desenvolvimento da Capri. Leia integralmente README.md, AGENTS.md, AI_RULES.md, QUICK_REFERENCE.md, governança, product vision/scope/requirements/traceability, arquitetura, roadmap/gates, state/board/risk register e as missões dependentes. Confirme repo/branch/commit/working tree e que M0012, M0014, M0015 e M0016 estão DONE por evidência.
>
> Execute exclusivamente M0017 — Auditoria geral, segurança e testes de sistema. Se M0016=INCLUDE, confirme que a missão/CR de implementação de voz está concluída antes de testar o produto; se M0016=DEFER, valide a exclusão formal e trate os critérios de voz como N/A_APPROVED somente com evidência. Teste os modos de voz especificados, capture/permissões, wake/falsos positivos, VAD, follow-up, cancelamento, interrupção, TTS independente, roteamento e policy, conforme aplicável. Preserve privacidade; não colete áudio de terceiros nem faça gravações persistentes sem autorização. Não confunda fixtures com testes físicos. Não invente métricas, estado, API ou resultados. Não implemente escopo adicional nem enfraqueça gates. Ao encerrar, atualize evidências, riscos, board, estado, backlog, decisões e próximo prompt. Sem evidência suficiente, mantenha NOT_VERIFIED.

