# Estado persistente do projeto Capri

**Atualizado:** 2026-12-22 (America/Sao_Paulo)  
**Repositório:** https://github.com/lmacrifilho-prog/Capri  
**Main:** `4940282a88f95b113654cf379df26d96cdd484f2` (inalterada). **Branch ativa:** `mission/M0010-skill-system`.  
**PR #7, #8 e #9:** Draft, abertas e não mescladas.  
**Working tree local do usuário:** NOT_VERIFIED.

## Estado das missões

- M0003: DONE.
- M0004: DONE.
- M0005: DONE, 6/6 PASS.
- M0006: DONE, 6/6 PASS.
- M0007: DONE, 6/6 PASS; PR #6 integrada.
- **M0008: DONE na branch, 7/7 AC PASS; CI #50397034238 2/2 SUCCESS.**
- **M0009: DONE na branch, 7/7 AC PASS; CI #567 2/2 SUCCESS.**
- **M0010: IN_REVIEW — 7/7 AC PASS; CI #629 2/2 SUCCESS no HEAD de código `9a3ed2e887d7736fc2c02f2b6a84f04a54db1fd7`.**

## M0010 — validação em 2026-12-22

- Branch `mission/M0010-skill-system`; PR #9 Draft e não mesclada, base M0009. Main inalterada.
- [CI PR #629](https://github.com/lmacrifilho-prog/Capri/actions/runs/51219487550) — Windows x64 job `158205696543` e Windows 11 Enterprise GUI job `158205696291`, ambos SUCCESS. Push CI #628 também SUCCESS.
- Rustfmt, Clippy com warnings como erros, workspace tests, build release e smoke nativo passaram. Grupos aprovados no log x64: Application 75; desktop/GPUI 27; binário desktop 2; Domain 30; Infrastructure 59 e smoke de toolchain 1.
- Windows 11: build release; janela nativa; captura; resize; foco/seleção; Tab/Enter; encerramento limpo. Runner sem foreground activation; captura com PrintWindow no HWND verificado.
- Artefato GUI #17616425367: 7 arquivos, [download pelo Actions](https://github.com/lmacrifilho-prog/Capri/actions/runs/51219487550/artifacts/17616425367); digest SHA-256 `2010d239ecf3ff570ec6bdeed31764512bbcd12c9b118910dccd98f3d653df56`.
- AC-M0010-01..07: todas PASS; evidências nas fichas individuais em `07_STATE/EVIDENCE/M0010/`.
- AC-03: GPUI a11y test verifica review com capability, risco, permissões e botões Aprovar/Negar; teste do port confirma aprovação única. O teste injeta o estado de revisão e não simula clique completo; artifact GUI não captura a tela específica de review.
- Residuais: catálogo em memória e file picker ausente (B-009); dependências precisam estar previamente ativas; cancelamento é cooperativo. B-008 permanece GATED para ferramentas Sensitive/Destructive; nenhum grant foi concedido.
- **Estado da missão permanece IN_REVIEW**, não DONE, até revisão final desses resíduos e captura/teste de interação dedicado para a tela de revisão de Skills. Não iniciar M0011.

## Missões anteriores
- M0008 e M0009 concluídas na branch, com seus históricos e evidências preservados nas seções anteriores e pastas `07_STATE/EVIDENCE/`.
- Main não recebeu merge das PRs #7, #8 ou #9.
