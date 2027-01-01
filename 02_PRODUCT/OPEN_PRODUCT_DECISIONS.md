# Decisões de produto — Capri 1.0

Baseline `CAPRI-1.0-RB-0.1` aprovada em DEC-012. Decisões de escopo abaixo permanecem vinculadas à baseline; exceções exigem CR e aprovação expressa.

| ID | Tema | Decisão/limite | Estado | Próximo passo |
|---|---|---|---|---|
| PD-M0002-01 | Provider/model | Ollama local; descoberta dinâmica; capabilities apenas com evidência (DEC-013); smoke real com instalação oficial e modelo local validado em CI #50397034238 | APPROVED / M0007 DONE / M0008 real smoke PASS | Perfil/modelo em máquina do usuário permanece dependente do ambiente local |
| PD-M0002-02 | Histórico/storage | DEC-017: retenção até exclusão explícita; sem backup/sync gerenciados; sem criptografia adicional própria; exclusão confirmada; sem anexos | RESOLVED — M0008 AC-07 PASS | Risco de ACL/ausência de crypto documentado |
| PD-M0002-03 | Tools nativas | Registry/schemas/classes de risco/policy; sem shell irrestrito por padrão | OPEN | Missão futura; obter aprovação de catálogo |
| PD-M0002-04 | Scripts em Skills | Importar/listar/inspecionar não executa scripts arbitrários por padrão | APPROVED BY BASELINE | Exceções exigem CR e sandbox |
| PD-M0002-05 | Browser/MCP | FR-014 dividido: MCP controlado em M0012; Browser isolado em M0017A. Ambos desligados por padrão, configurados individualmente, revisados e revogáveis | SPLIT / PARTIALLY RESOLVED — DEC-022 | MCP 7/7 PASS em M0012; concluir M0017A antes de M0017/release. M0012 não será reaberta |
| PD-M0002-06 | Computer Use | OBSERVE read-only; ASSISTED_ACTION de uma ação por vez com preview/aprovação/pós-condição; AUTOMATION_SESSION fora por padrão | OPEN | Validar contratos e APIs Windows em missão futura |
| PD-M0002-07 | Voz/avatar | Decidir INCLUDE ou DEFER antes do release | OPEN | Análise e decisão expressa |
| PD-M0002-08 | Instalação/pacote | Deve haver instalação, desinstalação e artefatos verificáveis | OPEN | Comparar formatos e assinatura |
| PD-M0002-09 | Atualização automática | Não é Must; Could/backlog | OPEN | Avaliar origem/assinatura/rollback |
| PD-M0002-10 | Windows lifecycle | Windows 10 22H2 base; Windows 11 secundário; comunicar ciclo de vida | OPEN | Decisão GO/NO-GO release |
| PD-M0002-11 | ARM64 | Fora da matriz automática da 1.0 | RESOLVED BY BASELINE | CR se requisito mudar |
| PD-M0002-12 | Export/import | Diagnóstico sanitizado Should; geral não é Must | OPEN | Manter em backlog |
| PD-M0002-13 | Telemetria | Conteúdo desativado por padrão; qualquer opt-in requer finalidade/consentimento | APPROVED BY BASELINE | Não transmitir sem decisão explícita |

## PD-M0002-02 — Histórico e storage (RESOLVED)

DEC-017 aprovada em 2026-12-18. SQLite local com ACL existente, sem criptografia adicional própria na 1.0. Retenção indefinida até exclusão explícita. Sem purge temporal, backup recorrente gerenciado ou sincronização. Exclusão por conversa com confirmação, cascade transacional e secure_delete de melhor esforço; bloqueio durante Streaming. Anexos/arquivos não são suportados, armazenados, indexados ou enviados. Backups/snapshots/cópias externas não são removidos pela Capri.

**Implementação/validação M0008:** exclusão confirmada e transacional, cascade, bloqueio Streaming, rollback sob falha injetada, reabertura SQLite e confirmação acessível passaram na CI #50397034238 (2/2). AC-M0008-07 PASS. Evidência: `07_STATE/EVIDENCE/M0008/AC-M0008-07.md`.

## PD-M0002-01 — Provider Ollama local (APPROVED)

DEC-013 aprova Ollama local, descoberta dinâmica e verificação individual do modelo/capabilities. DEC-016 define POST /api/chat NDJSON, apenas done:true conclui, sem retry automático. O smoke real da CI #50397034238 instalou Ollama oficial no runner Windows, baixou `qwen2.5:0.5b`, verificou digest e concluiu resposta por streaming. A instalação no computador do usuário permanece dependente de validação local.

## PD-M0002-07 — Voz/avatar

A baseline exige INCLUDE ou DEFER formal antes do release; nenhuma entrega ou inclusão é inferida.

## PD-M0002-05 — Browser/MCP (SPLIT / PARTIALLY RESOLVED)

DEC-022 aprovou a CR-0001 em 2026-12-30. O requisito agregado FR-014 continua Must:
- FR-014-MCP: M0012 DONE, 7/7 AC PASS no escopo MCP; integração continua desligada por padrão, com revisão local, policy e revogação.
- FR-014-BROWSER: M0017A pendente; Browser permanece indisponível/fail-closed até aprovação dos ACs da missão.
A decisão não autoriza navegador pessoal, cookies/SSO/credenciais existentes, uploads/downloads automáticos, OAuth ou relaxamento do proxy. PD-M0002-05 só poderá ser resolvida quando ambos os sub-requisitos estiverem PASS.
