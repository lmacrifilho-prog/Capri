# Matriz de rastreabilidade — Capri 1.0

**Baseline aprovada:** `CAPRI-1.0-RB-0.1` (2026-12-14).  
**Regra:** todo FR/NFR Must está mapeado individualmente para missão, AC exato e tipo de teste/evidência. Referência a AC futuro não significa que o requisito esteja implementado; os ACs de implementação permanecem NOT_VERIFIED até serem testados.

## Requisitos funcionais

| Requisito | Pri. | Missão | Critério(s) de aceitação | Teste/evidência futura |
|---|---|---|---|---|
| FR-001 | Must | M0005 | AC-M0005-01,02,05 | smoke startup/shutdown, erro de init, persistência de estado confirmado |
| FR-002 | Must | M0006 | AC-M0006-01,03,04,05 | UI walkthrough, navegação por teclado, estados vazio/loading/error, escala |
| FR-003 | Must | M0007 | AC-M0007-01,02,05,06 | provider/model matrix, validação de config, capability discovery, contract tests |
| FR-004 | Must | M0008 | AC-M0008-01,02,03 | conversa positiva, ordenação, streaming e restart |
| FR-005 | Must | M0008 | AC-M0008-02,07 | persistência, exclusão, anexos/índices e recuperação |
| FR-006 | Must | M0008 | AC-M0008-03,05,06 | cancel em streaming, conclusão tardia e erro de cancelamento |
| FR-007 | Must | M0009 | AC-M0009-01,02 | registry, IDs duplicados/desconhecidos, schema e origem |
| FR-008 | Must | M0009 | AC-M0009-01,06 | input/output malformado, payload excessivo e sanitização |
| FR-009 | Must | M0009/M0014 | AC-M0009-02,03,04; AC-M0014-01,02,03 | denial, approval ausente/expirada/replay, backend recheck e alvo stale |
| FR-010 | Must | M0009/M0015 | AC-M0009-07; AC-M0015-03 | audit event, correlation ID, secret scan e export sanitizado |
| FR-011 | Must | M0010 | AC-M0010-01,02,03 | import/list sem execução, origem/hash/manifest inválido |
| FR-012 | Must | M0010 | AC-M0010-03,04,06,07 | capability allowlist, policy tampering, revogação e teste de script/path traversal |
| FR-013 | Must | M0011 | AC-M0011-01..07 | ciclos, limite, budget, delegação, cancelamento, falha parcial e retomada |
| FR-014-MCP | Must | M0012 | AC-M0012-01..07 | catálogo MCP, servidor limitado, transporte/auth, TLS/redirect/timeout, conteúdo não confiável, revogação; 7/7 PASS |
| FR-014-BROWSER | Must | M0017A | AC-M0017A-01..06 | perfil isolado, egress proxy obrigatório, file chooser/FSA cancelados no browser process, permissões bloqueadas, lifecycle/cleanup, runtime Windows suportado |
| FR-014 (agregado) | Must | M0012 + M0017A | FR-014-MCP + FR-014-BROWSER | só PASS quando ambos os sub-requisitos estiverem PASS |
| FR-015 | Must | M0013/M0014 | AC-M0013-01..06; AC-M0014-01..07 | teste read-only não mutável, alvo, preview, approval, pós-condição e kill switch |
| FR-016 | Must | M0015 | AC-M0015-01..06 | painel com estado real, operações, permissions, logs e policy |
| FR-017 | Should | M0015 | AC-M0015-03 | export preview e ausência de secrets/conteúdo privado |
| FR-018 | Must | M0018/M0019 | AC-M0018-01..06; AC-M0019-02,04,06 | integridade, instalação limpa, upgrade, uninstall e release notes |
| FR-019 | Must (decision) | M0016 | AC-M0016-01..05 | ADR INCLUDE/DEFER, privacidade, custo, DAG e escopo |

## Requisitos não funcionais

| Requisito | Pri. | Missões | Critério(s) de aceitação | Teste/evidência futura |
|---|---|---|---|---|
| NFR-001 | Must | M0003/M0009/M0017 | AC-M0003-03,05; AC-M0009-02,03,04; AC-M0017-03,04 | policy denial, approval replay/expiry, backend recheck, threat review |
| NFR-002 | Must | M0003/M0008/M0015/M0017 | AC-M0003-04,05; AC-M0008-04,07; AC-M0015-03; AC-M0017-04 | local data flow, secret separation, masking, deletion, retention tests |
| NFR-003 | Must | M0007/M0008/M0017 | AC-M0007-04,06; AC-M0008-06; AC-M0017-02 | provider timeout/rate-limit, idempotent retry, storage fault, no duplicate |
| NFR-004 | Must | M0005/M0006/M0017 | AC-M0005-04; AC-M0006-04; AC-M0017-02 | UI responsiveness durante I/O, startup e interação sob workload registrado |
| NFR-005 | Must | M0009/M0011/M0015 | AC-M0009-07; AC-M0011-06; AC-M0015-01,02,03 | audit completeness, correlation, runtime/panel agreement, redaction |
| NFR-006 | Must | M0008/M0011/M0018 | AC-M0008-03,05,06,07; AC-M0011-04,05,07; AC-M0018-04 | cancel/shutdown, partial state, recovery/checkpoint, backup/restore |
| NFR-007 | Must | M0004/M0017/M0018 | AC-M0004-06; AC-M0017-05; AC-M0018-06 | Windows 10 22H2 x64 + Windows 11 x64, edition/build/hardware/lifecycle |
| NFR-008 | Must | M0003/M0005/M0017 | AC-M0003-01,02,07; AC-M0005-06; AC-M0017-04 | dependency direction, domain tests, architecture review, source/license review |
| NFR-009 | Must | M0018/M0019 | AC-M0018-01,02,03,04,06; AC-M0019-02,06 | package integrity, clean install/uninstall, upgrade, artifact provenance |
| NFR-010 | Must | M0004/M0017/M0018 | AC-M0004-01,05; AC-M0017-04; AC-M0018-02 | license/dependency inventory, binary notices, secret/supply-chain scan e proveniência antes da distribuição |

## Verificação de órfãos

- FR Must: FR-001–FR-016, FR-018 e FR-019 — todos possuem missão, AC e validação futura.
- FR Should: FR-017 — possui missão, AC e validação; sua ausência não bloqueia 1.0, sujeita à divulgação.
- NFR Must: NFR-001–NFR-010 — todos possuem missão, AC e validação futura.
- Nenhum Must está sem caminho de entrega ou evidência planejada.
- Os ACs citados são critérios futuros definidos nas missões; continuam `NOT_VERIFIED` até execução com evidência.

Quando a baseline mudar, atualizar simultaneamente este documento, requisito, missão, teste, estado e Change Request.

## Nota de rastreabilidade FR-014 após DEC-022

M0012 satisfaz somente FR-014-MCP. FR-014-BROWSER continua Must e é rastreado em M0017A, sem dependência de reabertura/alteração da missão M0012. M0017 depende de M0017A para a auditoria final da Capri 1.0.
