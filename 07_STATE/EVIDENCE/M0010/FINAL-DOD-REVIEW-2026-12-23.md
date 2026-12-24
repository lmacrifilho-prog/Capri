# Revisão final do Definition of Done — M0010

**Data:** 2026-12-23 (America/Sao_Paulo)  
**Repo:** https://github.com/lmacrifilho-prog/Capri  
**Branch:** mission/M0010-skill-system  
**HEAD de código:** e133c7bf1853bab805dcabf31c56480f75b2e7e2  
**HEAD documental validado pela CI:** 56d8fdd7fc9b42dcb5f43c2ce4435a5f805d7972  
**PR:** #9, aberta/Draft/não mesclada.  
**Resultado vigente:** todos os gates técnicos AC-M0010-01..07, B-009, B-010, B-012 e M0010-R2 PASS; B-011 N/A_APPROVED pela DEC-019. M0010 permanece IN_REVIEW exclusivamente porque a PR #9 continua Draft e sem revisão/decisão formal de prontidão.

## Checklist final

| Área | Resultado | Evidência |
|---|---|---|
| Requisitos e arquitetura | PASS | AC-M0010-01..07 aprovados; Domain/Application/Infrastructure/GPUI separados; Policy Engine central. |
| Importação e persistência B-009 | PASS | Diretório real → reader → Domain/Application → SQLite → reopen → ImportedInactive; executor 0. Teste integrado 1/1 em cada target. |
| Interação e revisão visual R2 | PASS | CI PR #760 2/2; artefato #17701510294 inspecionado. PNG 1044×788 mostra painel de revisão e Aprovar/Negar completos. |
| Hardening B-010 / R7 | PASS | Abertura relativa a handles, no-follow, validação do handle aberto, leitura pelo mesmo handle, limites de enumeração. Testes Unix/Windows e reparse points passaram. |
| Formatação, lint, testes, build | PASS | Rust 1.100.1, fmt, Clippy -D warnings, workspace tests --all-targets --locked e Release build --locked passaram em Windows x64 e Windows 11. |
| Validação Windows 11/GUI | PASS | Capturas, resize/DPI, Tab/Enter, captura da revisão e encerramento limpo. Fixture continua ImportedInactive. |
| Diff/PR/revisão formal | PARCIAL | PR #9 permanece Draft; revisão formal de aprovação ainda não registrada. |
| Dependências/licenças | PASS COM LIMITAÇÃO | Dependências por plataforma compiladas/testadas com Cargo.lock. cargo audit e SBOM não foram executados; não são declarados PASS. |
| Visibilidade do repositório | N/A_APPROVED — DEC-019 | Responsável aceita expressamente a visibilidade pública; a exigência privada da DEC-004 foi supersedida somente para este repositório. |

## CI PR #760 — resultado integrado

- Run: [51419749656](https://github.com/lmacrifilho-prog/Capri/actions/runs/51419749656), evento pull_request, **2/2 SUCCESS**.
- HEAD: 56d8fdd7fc9b42dcb5f43c2ce4435a5f805d7972; mesmo código e133c7b submetido à validação, commits posteriores nesta sequência atualizaram documentação.
- Em cada target: Application 78/78; Desktop/GPUI 28/28; Startup 2/2; Domain 30/30; Infrastructure 67/67; skill_catalog_import 1/1.
- Rustfmt, Clippy com -D warnings, suite completa e Release build passaram nos dois targets.
- No Windows 11 passaram explicitamente `reader_bounds_directory_enumeration_before_collecting_all_entries` e `reader_rejects_windows_reparse_points`.
- Evidência completa: [CI-RUN-51419749656-2026-12-23.md](CI-RUN-51419749656-2026-12-23.md).

## M0010-R7 / B-010 — PASS

O leitor percorre diretórios por handles, abre entradas relativamente ao handle sem seguir symlink/reparse point, valida o tipo/atributos do handle efetivamente aberto e lê do mesmo handle. As regressões cobrem troca de nome após abertura, corrida de symlink fora da raiz em Unix, symlinks/FIFO em Unix e symlink/junctions em Windows.

A enumeração aplica `MAX_IMPORT_ENTRIES` antes de acumular entradas em memória. A falha anterior #752 era apenas o quoting do fixture `cmd /C mklink`; o fixture PowerShell corrigido passou integralmente em #760. Nenhum teste foi removido, ignorado ou enfraquecido.

**Decisão: M0010-R7 MITIGATED — B-010 RESOLVED / PASS.**

## M0010-R2 — gate visual PASS

Artefato Windows 11 [#17701510294](https://github.com/lmacrifilho-prog/Capri/actions/runs/51419749656/artifacts/17701510294), PNG `capri-skills-review-windows11-arm64.png`, 1044×788, SHA-256 `e50c307b91e325ccffa5afa466c4731060accef280d1464fa8e41ff9c43a6418`.

A imagem foi baixada e inspecionada. O painel “Revisão humana obrigatória”, identidade/origem/licença/hash, capability `text-metrics v1.0.0`, risco `ReadOnly`, permissão `ReadConversation` e os dois botões aparecem integralmente. Fixture `ImportedInactive`, sem clique, grant ou execução. Foreground activation não foi concedida; captura via PrintWindow no HWND Capri verificado.

## B-011 / R-011 — autorização recebida, execução administrativa pendente

O usuário confirmou e autorizou que Capri seja privado, conforme DEC-004. No último GET da API a propriedade continua `private=false` / `visibility=public`. A conexão GitHub disponível oferece operações de leitura do repositório, arquivos e PRs, mas não uma operação administrativa para atualizar visibilidade. Portanto a autorização está registrada, mas **a alteração não foi executada**. Aplicar em Settings → General → Danger Zone → Change repository visibility e só então confirmar via API `private=true`.

## Governança e decisão

- Main observada: `4940282a88f95b113654cf379df26d96cdd484f2`; inalterada.
- PR #9 aberta, Draft, sem merge; base `mission/M0009-controlled-tool-execution`.
- B-008 continua GATED; nenhum grant Sensitive/Destructive nem tool sensível foi habilitado.
- Cancelamento de executor continua cooperativo; risco residual aceito.
- cargo audit/SBOM não executados.
- Working tree local do usuário: NOT_VERIFIED.

**Decisão:** os gates técnicos de M0010 estão PASS, inclusive B-010. Manter a missão em **IN_REVIEW** até a ação de privacidade autorizada ser aplicada e verificada, e até a revisão formal/decisão de prontidão do PR #9. Não mesclar, não alterar main e não iniciar M0011 nesta etapa.


## Adendo vigente — DEC-019 e B-012 (2026-12-23)

- **B-011 / R-011:** encerrados pela DEC-019. A visibilidade pública é aceita e não constitui requisito do DoD. Não há ação administrativa pendente.
- **B-012 / M0010-R8:** revisão de código identificou incompatibilidade entre `SkillId` (até 96 caracteres) e o limite de 64 no SQLite. Corrigida com migração v2, preservando a migração v1 e seus registros. O teste `legacy_v1_catalog_migrates_without_data_loss_and_accepts_domain_maximum_id` cobre a migração a partir de um catálogo v1 com registro real e a gravação de ID de 96 caracteres.
- Commit da correção: `62c20d0aa83f6b32156d4897d43e9cbbd766f29e`.
- CI pull_request #51425758599 e push #51425747105 foram iniciadas para o commit. Neste adendo, o resultado ainda está pendente; B-012 não pode ser promovido a PASS antes de 2/2 SUCCESS.
- PR #9 permanece Draft e sem merge. Não foi registrada revisão externa/independente; não criar aprovação em nome do responsável.
- `cargo audit` e geração de SBOM permanecem previstos no gate M0017; não bloqueiam a conclusão específica da M0010 e não são declarados executados.


## Adendo final — CI PR #51429298118 (2026-12-23)

- **B-012 / M0010-R8: RESOLVED / PASS.** CI pull_request #51429298118 concluiu 2/2 SUCCESS no HEAD `8ff51caf297c1dd12580e220d85225abfbebd47d`; push #51429280224 também SUCCESS.
- Windows x64 MSVC e Windows 11 Enterprise passaram Rustfmt, Clippy workspace `-D warnings`, testes workspace `--all-targets --locked` e Release build. Suítes por target: Application 78/78, Desktop/GPUI 28/28, Startup 2/2, Domain 30/30, Infrastructure 71/71, integração skill_catalog_import 1/1.
- Checksums runtime e quatro regressões B-012 passaram: SHA-256 V1/V2/V3; migração V1→V3 com ID de 96 caracteres; migração V2→V3; round-trip de Markdown escapado JSON acima de 256 KiB.
- Artifact #17704905129 baixado e inspecionado. PNG de revisão 1044×788, DPI 96; painel e ações Aprovar/Negar completamente visíveis. SHA-256 PNG `e50c307b91e325ccffa5afa466c4731060accef280d1464fa8e41ff9c43a6418`. ZIP SHA-256 `d806047f811be8ae8e87d26d69e0a88ed8d59cc08d479b932b8b4f87e7217465`. Fixture permaneceu inativa; captura sem decisão, grant ou execução.
- **M0010-R2, AC-M0010-01..07, B-009, B-010 e B-012: PASS.**
- **B-011/R-011: N/A_APPROVED/CLOSED** pela DEC-019. Nenhuma ação de visibilidade é necessária.
- Main `4940282a88f95b113654cf379df26d96cdd484f2` inalterada. B-008 segue GATED. `cargo audit`/SBOM não foram executados e continuam no gate M0017.
- PR #9 permanece Draft/aberta/sem merge; review formal independente não registrada. Nenhuma aprovação formal é simulada em nome do responsável.

**Conclusão técnica do DoD:** 100% dos gates técnicos M0010 aprovados. **Estado de entrega:** `IN_REVIEW` até a decisão formal de prontidão/revisão do PR #9. Não mesclar, não alterar main e não iniciar M0011 nesta etapa.
