# Remediação RustSec — zbus 6.11.1 e validação Windows / 2026-12-31

**Workflow:** [M0012 zbus lockfile remediation #52869045330](https://github.com/lmacrifilho-prog/Capri/actions/runs/52869045330)  
**Estado:** SUCCESS — 3/3 jobs  
**Commit que contém somente Cargo.lock:** [5c7334c3bf31fd801bc8df414d7ea72be4b0c12c](https://github.com/lmacrifilho-prog/Capri/commit/5c7334c3bf31fd801bc8df414d7ea72be4b0c12c)  
**Blob SHA validado de Cargo.lock:** `068c3f5d38cdfa1ea320cf9e70643ae2eb13d904`  
**Artifact RustSec/SBOM:** #18290675358, SHA-256 `c421530dbf9d17ede14fbb574eb02172257b2179c463b3c917d4abbb33c884c7`.

## Jobs e provas

1. **Update zbus lock and audit supply chain — SUCCESS**
   - Atualizou `zbus` e `zbus_macros` de 6.9.0 para 6.11.1; `zbus_utils` 6.2.0 para 6.2.2.
   - `cargo audit --file Cargo.lock --deny warnings` passou; o advisory `RUSTSEC-2026-0740` deixou de aparecer no lockfile corrigido.
   - Quatro SBOMs CycloneDX 1.6 foram geradas e validadas: Desktop 456 componentes, Domain 58, Application 59, Infrastructure 154.
   - Normalizador de licenças converteu 25 ocorrências exatas de terceiros para expressões SPDX, com allowlist/registro upstream. Os quatro crates Capri internos permanecem intencionalmente sem licença declarada; nenhum campo `license` foi inventado.

2. **Windows x64 workspace and optional AVIF validation — SUCCESS**
   - Runner Windows x64, Rust 1.100.1/MSVC.
   - Validação de fmt, Clippy, testes do workspace e build Release passaram.
   - A suíte de infraestrutura registrou 139/139 testes; as demais saídas de teste do workspace foram 148, 33, 2, 66 e 1, todas com zero falhas.
   - Smoke real de Ollama: instalação oficial, pull do modelo, verificação de identidade e geração via `/api/chat` passaram.
   - Lifecycle smoke criou janela nativa visível, localizou HWND, fechou e confirmou ExitCode 0.
   - O caminho opcional AVIF foi compilado com `--features ci-avif-encoder-smoke`; compilação de `ravif`/`rav1e` terminou com sucesso. Foram observados warnings de API depreciada/lifetimes em `vendor/rav1e` e warning de dependência opcional `image`; não falharam o job nem a compilação.

3. **Commit only the validated Cargo.lock — SUCCESS**
   - O commit `5c7334c` altera somente `Cargo.lock`; a diff do GitHub lista um arquivo.
   - A árvore de lockfile em branch de remediação diverge da integração, por isso não se deve mesclar a branch inteira. O arquivo isolado foi buscado pelo conteúdo e SHA exatos.

## Aplicação à PR #32

A cópia exata do blob validado foi aplicada em `integration/M0012-browser-supply-chain`:

- Commit de integração: [`40f2f04d7f76ec2473d2255af3e14bed7ef73257`](https://github.com/lmacrifilho-prog/Capri/commit/40f2f04d7f76ec2473d2255af3e14bed7ef73257).
- O novo blob SHA de `Cargo.lock` é idêntico ao validado: `068c3f5d38cdfa1ea320cf9e70643ae2eb13d904`.
- PR #32 continua Draft/open/não mesclada.
- Nova validação completa foi disparada sobre o HEAD corrigido: [CI #52872680126](https://github.com/lmacrifilho-prog/Capri/actions/runs/52872680126), com Windows x64, Windows 11 GUI/Evergreen e RustSec/SBOM. Feature graph: [#52872680241](https://github.com/lmacrifilho-prog/Capri/actions/runs/52872680241).

## Limites e decisões que permanecem

- Esta prova fecha o advisory específico no lockfile testado, não a revisão integral de licenças.
- R5 permanece OPEN: os quatro crates internos Capri ainda aguardam decisão explícita do titular.
- R6/FR-014 Browser permanece OPEN/BLOCKED até prova com runtime suportado.
- R2/R8 continuam com residual DNS; o gate process-wide contém workers, mas não cancela o resolver do SO à força.
- Nenhum AC da M0012 foi promovido por esta remediação. `main` não foi alterada, e nenhuma PR foi mesclada.
