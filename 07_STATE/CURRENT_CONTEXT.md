# Contexto atual da Capri

Atualizado em 2026-12-23 (America/Sao_Paulo). Repositório: https://github.com/lmacrifilho-prog/Capri

## Snapshot operacional
- Missão ativa: M0010 — Sistema de Skills; status técnico dos gates: **7/7 AC PASS; B-009 PASS; B-010 PASS; visual R2 PASS**. Estado global permanece IN_REVIEW até ação administrativa de privacidade e revisão formal do PR.
- Branch: mission/M0010-skill-system.
- PR #9: aberta, Draft, não mesclada; head atual deve ser consultado antes de qualquer nova alteração; base mission/M0009-controlled-tool-execution.
- Main observada: 4940282a88f95b113654cf379df26d96cdd484f2; permanece inalterada.
- Outros agentes podem atuar em paralelo. Antes de editar qualquer arquivo, refazer fetch e usar o blob SHA atual; não sobrescrever alterações concorrentes.

## Gates concluídos
- CI PR #760 / run 51419749656: **2/2 SUCCESS** em Windows x64 MSVC e Windows 11 Enterprise (ARM64 host, target x64).
- Ambos os targets passaram Rustfmt, Clippy workspace com -D warnings, testes workspace --all-targets --locked e Release build --locked.
- Testes em cada target: Application 78/78, Desktop/GPUI 28/28, Startup 2/2, Domain 30/30, Infrastructure 67/67, integração skill_catalog_import 1/1.
- B-009: RESOLVED / PASS, import de diretório real → FileSystem reader → SQLite → reopen → ImportedInactive; executor 0.
- B-010 / M0010-R7: RESOLVED / PASS. Traversal por handles, no-follow, validação do handle efetivo, limite durante enumeração; testes de handle retido, corrida symlink Unix, symlink/FIFO Unix, junction/reparse Windows e excesso de entradas passaram.
- M0010-R2: visual gate PASS. Artefato #17701510294 inspecionado; screenshot 1044×788 mostra painel integral e ambos os botões; SHA-256 e50c307b91e325ccffa5afa466c4731060accef280d1464fa8e41ff9c43a6418.
- Evidência completa: 07_STATE/EVIDENCE/M0010/CI-RUN-51419749656-2026-12-23.md; fichas AC-M0010-01..07 atualizadas.

## Pendências autorizadas / limitações
- **B-011 / R-011:** o usuário autorizou tornar o repositório privado segundo DEC-004. API ainda retorna public. Conector GitHub disponível não expõe ação de alteração de visibilidade; precisa ser aplicada manualmente em Settings → General → Danger Zone → Change repository visibility e validada por API. Não declarar concluída antes de private=true.
- PR #9 segue Draft; revisão formal não registrada. Não mesclar sem autorização específica.
- B-008 continua GATED; nenhum grant Sensitive/Destructive, nenhuma tool sensível ativa.
- Cancelamento de execução continua cooperativo; risco residual aceito.
- cargo audit/SBOM não foram executados; não marcar como PASS.

## Governança e continuidade
Manter main intacta, PR #9 sem merge e B-008 GATED. Aplicar a mudança de privacidade já autorizada pela área Settings quando a ferramenta de administração estiver disponível, verificar `private=true`, concluir a revisão formal e então reavaliar o encerramento de M0010. Não iniciar M0011 antes disso.
