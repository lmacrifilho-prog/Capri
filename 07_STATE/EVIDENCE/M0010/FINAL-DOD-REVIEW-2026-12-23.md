# Revisão final do Definition of Done — M0010

**Data:** 2026-12-23 (America/Sao_Paulo)  
**Repo:** https://github.com/lmacrifilho-prog/Capri  
**Branch:** mission/M0010-skill-system  
**HEAD de código:** e133c7bf1853bab805dcabf31c56480f75b2e7e2  
**HEAD documental validado pela CI:** 56d8fdd7fc9b42dcb5f43c2ce4435a5f805d7972  
**PR:** #9, aberta/Draft/não mesclada.  
**Resultado:** **GATES TÉCNICOS PASS — missão global IN_REVIEW por ação administrativa autorizada ainda não aplicada e revisão formal do PR.**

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
| Privacidade do repositório | AUTORIZADO — AÇÃO PENDENTE | Usuário autorizou alterar para privado conforme DEC-004. API ainda retorna public. Conector atual não fornece operação administrativa de alteração de visibilidade. |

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
