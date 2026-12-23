# Contexto atual da Capri

Atualizado em 2026-12-23 (America/Sao_Paulo). Repositório: https://github.com/lmacrifilho-prog/Capri

## Snapshot operacional
- Missão ativa: M0010 — Sistema de Skills.
- Estado dos gates técnicos: **AC-M0010-01..07 = 7/7 PASS; B-009 PASS; B-010 PASS; M0010-R2 visual PASS.**
- Branch: mission/M0010-skill-system; último HEAD conhecido antes deste snapshot: e02237dfaf1292a88a0bf8149e8c8280bc0f48cd.
- PR #9: aberta, Draft, não mesclada; head e02237dfaf1292a88a0bf8149e8c8280bc0f48cd; base mission/M0009-controlled-tool-execution.
- Main: 4940282a88f95b113654cf379df26d96cdd484f2; inalterada.
- Outros agentes podem trabalhar em paralelo. Antes de novas alterações, reler a branch, conferir HEAD e usar blob SHA atual.

## Evidência técnica decisiva
- CI PR #760 / run 51419749656: **2/2 SUCCESS** em Windows x64 MSVC e Windows 11 Enterprise (host ARM64, target x64).
- Ambos os targets passaram Rust 1.100.1, Rustfmt, Clippy workspace -D warnings, testes --all-targets --locked e Release build --locked.
- Contagens por target: Application 78/78; Desktop/GPUI 28/28; Startup 2/2; Domain 30/30; Infrastructure 67/67; skill_catalog_import 1/1.
- B-009: integração de diretório real → reader → SQLite → reopen → ImportedInactive; executor zero, PASS.
- B-010/M0010-R7: handle-relative traversal, no-follow, validação do handle aberto, leitura pelo mesmo handle, limite durante enumeração. Testes de handle substituído, symlink race Unix, symlink/FIFO Unix, symlink/junction Windows e limite passaram. PASS.
- M0010-R2: captura inspecionada no artefato #17701510294. Screenshot 1044×788, SHA-256 e50c307b91e325ccffa5afa466c4731060accef280d1464fa8e41ff9c43a6418; painel de revisão e os botões Aprovar/Negar aparecem integralmente; fixture ImportedInactive.
- Evidência consolidada: 07_STATE/EVIDENCE/M0010/CI-RUN-51419749656-2026-12-23.md; fichas AC-M0010-01..07 atualizadas; DoD atualizado.

## Pendências autorizadas e limites
- **B-011/R-011:** usuário autorizou que o repositório seja privado, conforme DEC-004. A API ainda retorna private=false / visibility=public. A conexão GitHub nesta sessão não expõe uma ação para alterar visibilidade; estado **AUTHORIZED — ACTION PENDING**, não concluído. Aplicar em Settings → General → Danger Zone → Change repository visibility e confirmar private=true pela API.
- PR #9 segue Draft, aberta, sem merge; revisão formal de prontidão não registrada.
- B-008 segue GATED; nenhum grant Sensitive/Destructive e nenhuma tool sensível ativa.
- Cancelamento do executor é cooperativo; risco residual aceito.
- cargo audit/SBOM não foram executados; não declarar PASS.

## Governança
- Main inalterada; não mesclar PR #9 nesta etapa.
- Gates técnicos da M0010 PASS; estado global permanece **IN_REVIEW** até a visibilidade privada ser aplicada/verificada e a revisão formal do PR ser concluída.
- Não iniciar M0011 antes de fechar essas pendências.
