# HANDOFF M0012 — preparação de encerramento — 2026-12-25

## Estado validado
- Repo `lmacrifilho-prog/Capri`; branch `mission/M0012-discovery-integration`.
- HEAD documental atual: `2052588bf8ba2adf756f2826a75ce90036602809`; código validado: `1a0a82943f717a9d26d911eafe9f09683620265c`.
- CI #1577 / run `51832659455`: **2/2 SUCCESS**; Windows x64 e Windows 11 ARM64/target x64; 361 testes por job, Rustfmt, Clippy, Release, smoke Ollama x64 e artefato GUI inspeccionado.
- CI #1578 / run `51835691410`: IN_PROGRESS no HEAD documental `2052588`; verificar os dois jobs e conclusão antes de considerar a documentação validada.
- ACs: **7/7 PASS**. AC-07 verifica apenas resposta remota HTTP 401 com desafio `invalid_token`/expiração, rejeitada sem Authorization/Cookie e sem retry. Nenhum token real/OAuth; DEC-020 permanece.
- PR #22 Draft/open. `main` = `4940282a88f95b113654cf379df26d96cdd484f2`.
- Relatório: `07_STATE/EVIDENCE/M0012/CLOSEOUT-READINESS-2026-12-25.md`.

## Gates restantes para DONE
1. Obter resultado 2/2 da CI #1578 no HEAD atual.
2. Decisão humana sobre CR-0001: preservar FR-014 como Must, dividir o slice Browser e atribuí-lo a uma missão futura, ou manter M0012 aberta e implementar browser aqui. Não aplicar a CR sem aprovação.
3. Completar auditoria formal de supply chain do workspace: dependências transitivas/feature graph, fontes, licenças e notices, advisories e SBOM.
4. Mitigar ou obter aceitação explícita dos resíduos R2/R8 (resolver DNS bloqueante não cancelável à força).
5. Reconciliar pilha de PRs: #16–#22; PR #16 foi reportada `mergeable=false / dirty`; #17–#21 clean e #22 unstable com CI em curso. Revalidar snapshots/merge-base antes de qualquer integração; sem rebase/force-push sem plano e sem aprovação aplicável.
6. Revisão final do DoD e autorização humana específica para conversão de Draft/merge/fechamento.

## Limites
- Não habilitar `tools/call`, `resources/read`, OAuth/bearer/credentials, STDIO/child process ou browser pessoal.
- Não conceder Sensitive/Destructive; B-008 permanece GATED.
- Não alterar FR-014/baseline nem marcar browser N/A até CR aprovada.
- M0012 permanece IN_PROGRESS até todos os gates aplicáveis serem satisfeitos. Não marcar DONE por 7/7 AC isoladamente.
- Não mesclar/fechar PR, alterar `main` ou publicar release sem autorização específica.
