# PROMPT DE CONTINUIDADE — CAPRI / M0012

Continue exclusivamente a missão M0012 no repositório oficial `lmacrifilho-prog/Capri`.

## Regra de continuidade

Antes de qualquer escrita, confirme no GitHub os HEADs atuais, PR #32, `main`, execuções de CI e SHAs dos arquivos. Agentes concorrentes podem alterar a branch. Não repita operação não idempotente sem verificar o efeito anterior.

## Fontes obrigatórias

Leia integralmente:
- `AGENTS.md`, `AI_RULES.md`, `README.md`, `QUICK_REFERENCE.md`;
- `01_GOVERNANCE/OPERATING_CONTRACT.md`, `DEFINITION_OF_DONE.md`, `SECURITY_RULES.md`, `HUMAN_APPROVALS.md`, `DECISION_LOG.md`;
- `02_PRODUCT/PRODUCT_VISION.md`, `V1_SCOPE.md`, `REQUIREMENTS.md`, `ACCEPTANCE_TRACEABILITY.md`;
- `03_ARCHITECTURE/ARCHITECTURE_PRINCIPLES.md`, `03_ARCHITECTURE/MCP_AND_BROWSER_INTEGRATION.md`;
- `04_ROADMAP/ROADMAP.md`, `PHASE_GATES.md`;
- `07_STATE/CURRENT_CONTEXT.md`, `PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md`, `BACKLOG.md`;
- `05_MISSIONS/M0012_INTEGRACAO_EXTERNA_E_NAVEGADOR_MCP.md`;
- handoff mais recente em `07_STATE/HANDOFFS/` e evidências M0012 relacionadas.

## Estado observado no último handoff (revalidar, não presumir)

- Branch integrada: `integration/M0012-browser-supply-chain`.
- HEAD de código em validação: `64885e35dceb7f81f04e47c5d415131ff70b99a9`. Os documentos de handoff, board e backlog receberam commits subsequentes; confirme o HEAD documental atual na ref da branch antes de editar.
- PR #32 permanece Draft/open/não mesclada, base `mission/M0012-discovery-integration`.
- `main`: `4940282a88f95b113654cf379df26d96cdd484f2`, inalterada.
- M0012 continua `IN_PROGRESS / NOT_READY_FOR_DONE`. Os 7/7 AC PASS são apenas do slice MCP. Browser FR-014/R6 continua Must e OPEN/BLOCKED.
- MCP e Browser agora usam o singleton `shared_dns_resolution_gate()` com uma vaga por processo. O worker `spawn_blocking` retém o permit após timeout do waiter. Browser cobre vazio, deduplicação, 32 respostas únicas e rejeição na 33ª; feature graph #52870521647 passou.
- R2/R8 permanecem com residual: `ToSocketAddrs` não pode ser cancelado à força; worker preso retém o único slot; o limite de 32 é aplicado aos resultados depois da chamada do SO.
- Canary/Preview 162 passou em Windows 11 ARM64 nativo [CI #52853293665](https://github.com/lmacrifilho-prog/Capri/actions/runs/52853293665), com Browser por proxy, evento browser-process e três FSA pickers em `AbortError`. Isso não prova Evergreen/Stable.
- Stable 159.0.4402.78 não anuncia `mode` no schema CDP incorporado. O teste legado `cancel=true` [CI #52870849641](https://github.com/lmacrifilho-prog/Capri/actions/runs/52870849641) estava em fmt/lint/test/build; a tentativa anterior #52852566002 parou antes do probe por Rustfmt. O Chromium distingue `cancel=true` renderer/legacy de `mode="cancel"` browser-process; não tratá-los como equivalentes sem prova funcional, incluindo os três FSA pickers.
- CI mais recente da PR [#52871603605](https://github.com/lmacrifilho-prog/Capri/actions/runs/52871603605) estava QUEUED; feature graph [#52871603639](https://github.com/lmacrifilho-prog/Capri/actions/runs/52871603639) estava IN_PROGRESS. A #52871517168 foi cancelada por supersessão documental. A CI anterior #52870521707 teve audit fail por `zbus 6.9.0 / RUSTSEC-2026-0740`; x64/GUI foram cancelados quando supersedida.
- Remediação isolada [#52869045330](https://github.com/lmacrifilho-prog/Capri/actions/runs/52869045330): atualizou `zbus`/`zbus_macros` para 6.11.1; RustSec audit e quatro SBOMs CycloneDX 1.6 passaram. Windows x64 e AVIF ainda precisavam validar o exato lockfile; não integrar antes de o workflow terminar e publicar o lockfile validado.
- R5 OPEN: quatro crates Capri sem licença declarada (`capri-desktop`, `capri-domain`, `capri-application`, `capri-infrastructure`). Somente o titular pode decidir; nunca inferir ou preencher licença.
- CR-0001 continua DRAFT / AWAITING HUMAN DECISION. B-008 permanece GATED; sem `tools/call`, `resources/read`, OAuth/bearer, STDIO, browser pessoal ou grants Sensitive/Destructive.

## Próximas ações prioritárias

1. Consultar o status final e jobs/logs da Stable 159 #52870849641. Se o probe legado passar, inspecionar os marcadores e executar/inspecionar os três probes FSA; seletor HTML cancelado não prova FSA. Se falhar, arquivar a evidência exata e manter R6 aberto.
2. Consultar a remediação zbus #52869045330. Só após Windows workspace e AVIF passarem, confirmar que o workflow publicou o mesmo `Cargo.lock` auditado. Buscar o arquivo no branch `mission/M0012-zbus-lock-remediation`, conferir `zbus 6.11.1`, e então atualizar `Cargo.lock` em `integration/M0012-browser-supply-chain` usando o SHA de blob atual. Não copiar lockfile antes de todas as provas.
3. Consultar a CI mais recente da PR #32 (#52871161072 ou posterior). Corrigir falhas reais do HEAD atual; não atribuir resultados de runs supersedidas a outro commit.
4. Depois de integrar o lockfile corrigido, disparar/revisar CI completa: Windows x64, Windows 11 ARM64/GUI com Evergreen runtime, RustSec `--deny warnings`, quatro SBOMs e feature graph.
5. Fazer backport somente de correções estritamente isoladas e com CI própria. Não mesclar branches de pesquisa divergentes inteiras.
6. Manter `PROJECT_STATE.md`, `CURRENT_CONTEXT.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md`, `BACKLOG.md`, missão, handoff e este prompt consistentes.

## Restrições inegociáveis

- Não alterar `main`, mesclar PR #32, marcar Ready, fechar PR, publicar release ou aceitar advisory/risco sem aprovação humana explícita aplicável.
- Não promover AC/R2/R5/R6/R8 para PASS sem prova correspondente.
- Manter fail-closed para Browser quando o runtime não comprovar o cancelamento browser-process; não relaxar TLS, proxy, DNS pinning, file chooser ou política de navegação.
- Não usar a interceptação legada como substituto de `mode="cancel"` sem prova funcional de HTML e FSA.
- Não alterar licenças dos quatro crates internos sem decisão do titular.
- Não habilitar OAuth/bearer, STDIO, tools remotas, browser pessoal, grants Sensitive/Destructive ou qualquer ação externa.
- Continuar exclusivamente M0012; não iniciar M0013 enquanto M0012 não cumprir DoD.
