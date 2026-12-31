# M0018 — Empacotamento, instalação e documentação de usuário

**Fase:** P06  
**Ordem:** 17  
**Estado inicial:** BLOCKED  
**Dependências:** M0004, M0005, M0017  
**Peso inicial:** 1 unidade no roadmap documental.

## 1. Objetivo

Preparar uma distribuição instalável, verificável e documentada para o conjunto de plataformas aprovado, incluindo os componentes opcionais de voz somente se M0016 tiver decidido INCLUDE e M0017 tiver validado a implementação.

## 2. Resultado esperado

Pacote assinado/verificável quando aplicável, instalador testado, upgrade/uninstall e documentação. Quando voz estiver incluída, a distribuição deve identificar com precisão os recursos de captura, wake detection, ASR, VAD/endpointing e TTS, suas licenças, proveniência, requisitos de hardware, permissões e políticas de privacidade.

## 3. Por que esta missão existe

A instalação precisa ser previsível e segura. Componentes de voz podem introduzir modelos grandes, bibliotecas nativas, runtimes específicos de GPU, permissões de microfone, downloads e obrigações de licença. Eles não podem ser incluídos silenciosamente ou ativar captura sem consentimento.

## 4. Entradas obrigatórias

- AI_RULES.md e AGENTS.md.
- 01_GOVERNANCE/OPERATING_CONTRACT.md, DEFINITION_OF_DONE.md, SECURITY_RULES.md e HUMAN_APPROVALS.md.
- 02_PRODUCT/PRODUCT_VISION.md, V1_SCOPE.md, REQUIREMENTS.md e ACCEPTANCE_TRACEABILITY.md.
- 03_ARCHITECTURE/ARCHITECTURE_PRINCIPLES.md e documentos de distribuição/runtime.
- 04_ROADMAP/ROADMAP.md e PHASE_GATES.md.
- 07_STATE/PROJECT_STATE.md, MISSION_BOARD.md e RISK_REGISTER.md.
- Entregáveis/evidências de M0004, M0005 e M0017.
- Decisão M0016 e todas as CRs/ADRs de implementação relevantes.
- Se M0016=INCLUDE: inventário de modelos/bibliotecas/runtime de voz, locks, hashes, licenças, avisos, requisitos de hardware e evidências M0017.
- Se M0016=DEFER: evidência da exclusão formal da voz/avatar da 1.0.

## 5. Tarefas detalhadas

1. Escolher formato de pacote com ADR, considerando update, assinatura e permissões.
2. Definir versionamento, build provenance, hash e assinatura.
3. Construir artefato reproduzível a partir de commit identificado.
4. Testar instalação limpa, upgrade, reparo/rollback quando suportado e desinstalação.
5. Validar dados de usuário, migrations e remoção conforme política.
6. Documentar pré-requisitos, setup, configuração, privacidade, permissões e troubleshooting.
7. Testar instalação em ambientes Windows aprovados e usuário sem admin quando aplicável.
8. Se voz estiver INCLUDE, inventariar e fixar versões de todos os componentes de captura, wake detection, VAD, ASR, TTS e runtimes nativos; auditar licenças, avisos, proveniência, hashes, tamanho, dependências transitivas e advisories.
9. Se voz estiver INCLUDE, definir se os modelos são incluídos no instalador ou baixados sob demanda. Download deve exigir consentimento informado, mostrar tamanho, origem, licença, integridade e permitir cancelamento; nenhum download ou custo oculto.
10. Se voz estiver INCLUDE, validar a política de microfone no primeiro uso: permissão explícita, OFF por padrão, auto-start apenas após opt-in revogável, indicador de captura e parada imediata.
11. Se voz estiver INCLUDE, testar comportamento sem modelo/dispositivo, falta de espaço, falha de download, hash inválido, GPU incompatível, falta de VRAM e modo CPU/fallback, sem ativar providers externos silenciosamente.
12. Se voz estiver INCLUDE, documentar WAKE_WORD e CONTINUOUS_CONVERSATION, follow-up window, entrada/saída independentes, requisitos de hardware, dados processados, possíveis envios ao provider, retenção, interrupção e recuperação.
13. Se voz estiver DEFER, garantir que instalador e documentação não incluam runtimes/modelos de áudio não utilizados nem afirmem suporte inexistente.

## 6. Limites e não objetivos

- Não implementar escopo pertencente a outra missão.
- Não alterar baseline, arquitetura, permissões ou dependências críticas sem CR aprovada.
- Não empacotar dependências sem versão, origem, licença e integridade avaliadas.
- Não iniciar download de modelo, chamada paga ou transmissão de áudio sem consentimento explícito.
- Não solicitar permissão de microfone sem explicar o recurso e sua finalidade.
- Nenhuma configuração pode iniciar a captura automaticamente sem opt-in explícito e revogável.
- Sem gravação persistente de áudio por padrão.
- Se M0016=DEFER, não incorporar modelos, bibliotecas ou UI de voz não utilizados.
- Operações externas, destrutivas, privilegiadas, push, merge e publicação seguem HUMAN_APPROVALS.md.
- Não declarar compatibilidade de hardware ou sistema operacional sem teste.

## 7. Entregáveis

- ADR de formato de pacote e artefatos identificados.
- SBOM, hashes, licenças, provenance e inventário de runtimes.
- Testes de instalação/upgrade/uninstall.
- Documentação de usuário, setup, privacidade, permissões e recuperação.
- Se voz INCLUDE: inventário de áudio/modelos, fluxo de permissões, downloads e teste de fala.
- Evidência por critério em 07_STATE/EVIDENCE/M0018/.
- Atualização desta missão, state, board, risks, backlog e handoff.

## 8. Critérios de aceitação

- [ ] **AC-M0018-01:** Formato de pacote foi decidido e justificado.
  - Evidência: 07_STATE/EVIDENCE/M0018/AC-M0018-01.md.
  - Estado inicial: NOT_VERIFIED.
- [ ] **AC-M0018-02:** Artefato é identificável por versão/commit e possui integridade verificável.
  - Evidência: AC-M0018-02.md.
  - Estado inicial: NOT_VERIFIED.
- [ ] **AC-M0018-03:** Instalação e desinstalação foram testadas em máquina limpa.
  - Evidência: AC-M0018-03.md.
  - Estado inicial: NOT_VERIFIED.
- [ ] **AC-M0018-04:** Upgrade/migração preserva dados conforme política.
  - Evidência: AC-M0018-04.md.
  - Estado inicial: NOT_VERIFIED.
- [ ] **AC-M0018-05:** Documentação de usuário cobre instalação, setup, limites e recuperação.
  - Evidência: AC-M0018-05.md.
  - Estado inicial: NOT_VERIFIED.
- [ ] **AC-M0018-06:** Matriz de Windows/lifecycle e requisitos runtime são explícitos.
  - Evidência: AC-M0018-06.md.
  - Estado inicial: NOT_VERIFIED.
- [ ] **AC-M0018-07:** Se voz for INCLUDE, todos os componentes de áudio/modelos/runtime possuem origem, versão, hash, licença, aviso, SBOM e compatibilidade avaliados; se DEFER, N/A_APPROVED confirma ausência de componentes não utilizados.
  - Evidência: AC-M0018-07.md e inventário/SBOM.
  - Estado inicial: NOT_VERIFIED.
- [ ] **AC-M0018-08:** Se voz for INCLUDE, primeiro uso, permissão do SO, microfone OFF por padrão, opt-in de auto-start, indicador persistente, parada e revogação foram documentados e testados.
  - Evidência: AC-M0018-08.md e teste de instalação/primeiro uso.
  - Estado inicial: NOT_VERIFIED.
- [ ] **AC-M0018-09:** Se voz for INCLUDE, downloads, offline/fallback, hardware incompatível, privacidade e setup dos modos de voz estão documentados e testados; se DEFER, N/A_APPROVED aponta para M0016.
  - Evidência: AC-M0018-09.md.
  - Estado inicial: NOT_VERIFIED.

## 9. Plano de validação

- Validar entregáveis contra cada AC.
- Executar instalação limpa, upgrade, rollback/reparo e desinstalação nos ambientes aprovados.
- Verificar hashes e origem de cada binário/modelo, conteúdo da SBOM e avisos/licenças efetivamente distribuídos.
- Se voz INCLUDE: testar instalação sem internet, download consentido, cancelamento, arquivo truncado/hash incorreto, hardware sem GPU compatível, modo CPU/fallback, permissão negada/revogada, microfone desconectado e estado OFF após instalação/primeiro boot.
- Confirmar que nenhum serviço ou captura de microfone inicia antes da escolha/opt-in do usuário.
- Se voz DEFER: confirmar ausência de dependências de voz não utilizadas e que documentação não promete funcionalidade.
- Registrar comandos, ambiente, exit codes e limitações; não substituir teste real por mock.

## 10. Riscos e bloqueios específicos

| ID | Risco | Impacto | Mitigação/evidência | Estado |
|---|---|---|---|---|
| M0018-R1 | Premissa ou dependência técnica divergente | Pode invalidar pacote | Confirmar fonte oficial e teste real | OPEN |
| M0018-R2 | Evidência incompleta | Falsa conclusão | Manter AC como NOT_VERIFIED | OPEN |
| M0018-R3 | Modelo/runtime de voz grande ou incompatível | Instalação lenta ou falha | Download opt-in, inventário, hardware check e fallback | OPEN |
| M0018-R4 | Licença de modelo/biblioteca não compatível | Risco de distribuição | Auditoria de licença/proveniência e avisos | OPEN |
| M0018-R5 | Microfone ativado sem consciência do usuário | Violação de privacidade | OFF por padrão, opt-in e indicador persistente | OPEN |

## 11. Relatório de execução

Preencher ao encerrar: data/ambiente; repo/branch/commit; resumo; artefatos; hashes/SBOM/licenças; instalação/upgrade/uninstall; testes e resultados; critérios PASS/FAIL/NOT_VERIFIED/N/A_APPROVED; riscos; decisões/CRs; limitações.

## 12. Encerramento

DONE exige ACs obrigatórios aprovados por evidência, CI concluída, artefatos revisáveis e riscos críticos tratados/aceitos. Critérios condicionais de voz só podem ser N/A_APPROVED com decisão DEFER válida. Critérios não testados permanecem NOT_VERIFIED. Se houver critério aberto, manter IN_PROGRESS, IN_REVIEW ou BLOCKED. Atualizar state/board/risks/backlog/decisions e handoff.

## 13. Prompt de execução

> ## Prompt autocontido para executar M0018
>
> Você é o agente de desenvolvimento da Capri. Leia integralmente README.md, AGENTS.md, AI_RULES.md, QUICK_REFERENCE.md, governança, product vision/scope/requirements/traceability, arquitetura, roadmap/gates, state/board/risk register e dependências M0004, M0005 e M0017. Confirme repo/branch/commit/working tree.
>
> Execute exclusivamente M0018 — Empacotamento, instalação e documentação de usuário. Confirme a decisão M0016: se INCLUDE, use apenas a implementação de voz já concluída e validada em M0017; inventarie, fixe, audite e teste cada dependência, modelo, licença, hash, permissão e download. Se DEFER, confirme que componentes de voz não utilizados não foram empacotados nem prometidos. Preserve microfone OFF por padrão e auto-start somente por opt-in explícito. Não faça downloads, transmissões, chamadas pagas, merge ou publicação sem autorização. Não presuma compatibilidade, licença ou resultado. Ao terminar, valide os ACs, atualize SBOM/evidências/state/board/risks/backlog/decisions e escreva o próximo handoff. Se faltar evidência, mantenha NOT_VERIFIED.
