# M0012 R5 — normalização estrita de metadados SPDX nas SBOMs (2026-12-28)

## Escopo e resultado

Artefato inspecionado: [CI #1742 / SBOM](https://github.com/lmacrifilho-prog/Capri/actions/runs/52358759883/artifacts/18076573077), SHA-256:
4689606c11bc20b61395d0de37b1b845bb22550554646b5d51421227e6cec8b3.

- Quatro SBOMs CycloneDX 1.6 foram geradas.
- cargo audit --file Cargo.lock --deny warnings passou após examinar 679 dependências.
- O gerador preservou 22 tuplas crate/versão como license.name, por strings históricas incompatíveis com SPDX. As 22 entradas aparecem 25 vezes entre as quatro SBOMs.
- O script scripts/supply-chain/normalize-sbom-licenses.py altera somente tuplas exatas de nome, versão e valor original com fonte upstream identificada. Qualquer valor textual novo, pacote não mapeado, versão alterada, SBOM ausente ou contagem divergente interrompe o job.
- A normalização é aplicada apenas aos JSONs CycloneDX gerados. Não altera manifests, lockfile, código de dependências ou binários.

## Allowlist de terceiros

| Crate | Versão | Valor original | Expressão SPDX | Fonte upstream |
|---|---:|---|---|---|
| atomic | 0.5.3 | Apache-2.0/MIT | Apache-2.0 OR MIT | [README 0.5.3](https://docs.rs/crate/atomic/0.5.3/source/README.md) |
| bitstream-io | 4.10.0 | MIT/Apache-2.0 | MIT OR Apache-2.0 | [crates.io 4.10.0](https://crates.io/crates/bitstream-io/4.10.0) |
| core_detect | 1.0.0 | MIT/Apache-2.0 | MIT OR Apache-2.0 | [README 1.0.0](https://docs.rs/crate/core_detect/1.0.0/source/README.md) |
| fallible-iterator | 0.3.0 | MIT/Apache-2.0 | MIT OR Apache-2.0 | [crates.io 0.3.0](https://crates.io/crates/fallible-iterator/0.3.0) |
| fallible-streaming-iterator | 0.1.9 | MIT/Apache-2.0 | MIT OR Apache-2.0 | [crates.io 0.1.9](https://crates.io/crates/fallible-streaming-iterator/0.1.9) |
| flume | 0.12.0 | Apache-2.0/MIT | Apache-2.0 OR MIT | [crates.io 0.12.0](https://crates.io/crates/flume/0.12.0) |
| fnv | 1.0.7 | Apache-2.0 / MIT | Apache-2.0 OR MIT | [crates.io 1.0.7](https://crates.io/crates/fnv/1.0.7) |
| num-bigint-dig | 0.9.1 | MIT/Apache-2.0 | MIT OR Apache-2.0 | [README 0.9.1](https://docs.rs/crate/num-bigint-dig/0.9.1/source/README.md) |
| page_size | 0.6.0 | MIT/Apache-2.0 | MIT OR Apache-2.0 | [crates.io 0.6.0](https://crates.io/crates/page_size/0.6.0) |
| pollster | 0.2.5 | Apache-2.0/MIT | Apache-2.0 OR MIT | [README 0.2.5](https://docs.rs/crate/pollster/0.2.5/source/README.md) |
| qoi | 0.4.1 | MIT/Apache-2.0 | MIT OR Apache-2.0 | [upstream Cargo.toml](https://github.com/aldanor/qoi-rust/blob/master/Cargo.toml), package version 0.4.1 |
| quick-error | 1.2.3 | MIT/Apache-2.0 | MIT OR Apache-2.0 | [crates.io 1.2.3](https://crates.io/crates/quick-error/1.2.3) |
| quick-error | 2.0.1 | MIT/Apache-2.0 | MIT OR Apache-2.0 | [crates.io 2.0.1](https://crates.io/crates/quick-error/2.0.1) |
| rustc-demangle | 0.1.28 | MIT/Apache-2.0 | MIT OR Apache-2.0 | [crates.io 0.1.28](https://crates.io/crates/rustc-demangle/0.1.28) and [release source](https://github.com/rust-lang/rustc-demangle/tree/rustc-demangle-v0.1.28) |
| rusty-fork | 0.3.1 | MIT/Apache-2.0 | MIT OR Apache-2.0 | [crates.io 0.3.1](https://crates.io/crates/rusty-fork/0.3.1) |
| same-file | 1.0.6 | Unlicense/MIT | Unlicense OR MIT | [crates.io 1.0.6](https://crates.io/crates/same-file/1.0.6) |
| serde_urlencoded | 0.7.1 | MIT/Apache-2.0 | MIT OR Apache-2.0 | [Cargo.toml](https://docs.rs/crate/serde_urlencoded/0.7.1/source/Cargo.toml) and [license terms](https://docs.rs/crate/serde_urlencoded/0.7.1) |
| unicode-vo | 0.1.0 | MIT/Apache-2.0 | MIT OR Apache-2.0 | [crates.io 0.1.0](https://crates.io/crates/unicode-vo/0.1.0) |
| vcpkg | 0.2.15 | MIT/Apache-2.0 | MIT OR Apache-2.0 | [crates.io 0.2.15](https://crates.io/crates/vcpkg/0.2.15) |
| version_check | 0.9.5 | MIT/Apache-2.0 | MIT OR Apache-2.0 | [release source](https://github.com/SergioBenitez/version_check/tree/0.9.5) and [license terms](https://github.com/SergioBenitez/version_check/blob/0.9.5/README.md) |
| wait-timeout | 0.2.1 | MIT/Apache-2.0 | MIT OR Apache-2.0 | [crates.io 0.2.1](https://crates.io/crates/wait-timeout/0.2.1) |
| walkdir | 2.5.1 | Unlicense/MIT | Unlicense OR MIT | [crates.io 2.5.1](https://crates.io/crates/walkdir/2.5.1) |

OR expresses the alternative licensing documented by upstream; it is not a cumulative AND obligation. The mapping table in code is closed and exact. It is not inferred from similar text or crate names.

## Reproducible local check

The script was executed against the four JSONs extracted from CI #1742:

- PASS: normalized 25 exact third-party license occurrences across four CycloneDX 1.6 SBOMs.
- Remaining third-party license.name entries: 0.
- Existing SPDX expressions and SPDX IDs are preserved.
- Four Capri root/package identities remain without license declarations: capri-desktop, capri-domain, capri-application and capri-infrastructure.

The script intentionally fails if a third-party component has no license metadata.

## Rights-holder decision remains open

All four Capri packages lack license and license-file declarations in their manifests and in the generated SBOM root metadata. No package-level license was added by this change. The project's own license must be decided by the rights holder; an automated metadata normalization cannot grant rights or substitute legal review.

- R5: PARTIAL / OPEN, not PASS or CLOSED.
- cargo audit PASS covers the locked dependency vulnerability inventory; it is not a project-license decision.


## CI integrada seguinte — run #52367131459 (HEAD 139d34e, 2026-12-28)

Run: https://github.com/lmacrifilho-prog/Capri/actions/runs/52367131459

- Windows x64 MSVC / Rust 1.100.1: **SUCCESS**; 385 testes e validações de código passaram.
- RustSec/SBOM: **SUCCESS**; inspeção de 679 dependências e quatro SBOMs CycloneDX 1.6.
- O script integrado `scripts/supply-chain/normalize-sbom-licenses.py` passou na CI: 25/25 ocorrências de terceiros convertidas por allowlist exata; nenhum `license.name` legado de terceiros permaneceu.
- Artefato SBOM #18080347124, SHA-256 `190600c23b2d9ca501b7c4ce6a09b7c4084f5e471a5dcb20e72970bea776699e`.
- Windows 11 GUI: **FAIL** apenas no gate de file chooser; os smoke/capturas anteriores e a limpeza de janelas passaram. Artefato GUI #18079414766, SHA-256 `94197fcad3c85433fde5967664793904b8a504e26396b24d306415a2bb4d0cb3`.
- R5 continua **PARTIAL / OPEN** exclusivamente pela ausência de decisão explícita sobre a licença dos quatro pacotes próprios do Capri. A normalização de terceiros e a auditoria de advisories estão validadas nesta CI.
