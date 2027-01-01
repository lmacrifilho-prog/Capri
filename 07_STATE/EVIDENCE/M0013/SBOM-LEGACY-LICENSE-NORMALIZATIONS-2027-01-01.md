# Evidência — normalização restrita de metadados de licença SBOM — 2027-01-01

**Branch:** `mission/M0013-computer-use-observe`  
**Run que originou a falha:** [CI #1894](https://github.com/lmacrifilho-prog/Capri/actions/runs/53167415418)  
**Correção submetida:** commit `c9cc2d3a2a0daca8b02a5ecbc07e654e05a38449`  
**Revalidação:** [CI #1896](https://github.com/lmacrifilho-prog/Capri/actions/runs/53192009715), ainda IN_PROGRESS na última consulta.

## 1. Falha original

O normalizador `scripts/supply-chain/normalize-sbom-licenses.py` falhou em #1894 diante de nomes legados que não constavam na allowlist exata: nome do crate + versão + label original. O artefato `capri-sbom-run-1894.zip` foi inspecionado; contém quatro SBOMs CycloneDX 1.6. Foram observadas 37 ocorrências de metadados de licença nomeados: 25 já correspondiam ao mapa existente e 12 ocorrências correspondiam a seis novas tuplas, cada uma presente em dois SBOMs.

## 2. Tuplas adicionadas

| Crate | Versão | Label de origem no SBOM | Expressão SPDX normalizada |
|---|---:|---|---|
| bitflags | 1.3.2 | `MIT/Apache-2.0` | `MIT OR Apache-2.0` |
| custom_derive | 0.1.7 | `MIT/Apache-2.0` | `MIT OR Apache-2.0` |
| itertools | 0.10.5 | `MIT/Apache-2.0` | `MIT OR Apache-2.0` |
| matrixmultiply | 0.3.11 | `MIT/Apache-2.0` | `MIT OR Apache-2.0` |
| rawpointer | 0.2.1 | `MIT/Apache-2.0` | `MIT OR Apache-2.0` |
| rusttype | 0.9.3 | `MIT / Apache-2.0` | `MIT OR Apache-2.0` |

## 3. Fontes de proveniência

- bitflags 1.3.2: manifest e licenças upstream — https://github.com/bitflags/bitflags/tree/1.3.2 ; metadata crates.io — https://crates.io/crates/bitflags/1.3.2
- custom_derive 0.1.7: metadata publicada do crate — https://crates.io/crates/custom_derive/0.1.7 ; repositório upstream indicado pelo manifest — https://github.com/DanielKeep/rust-custom-derive/tree/custom_derive-master
- itertools 0.10.5: manifest/documentação exata — https://docs.rs/crate/itertools/0.10.5 ; metadata de licença descreve dupla licença Apache-2.0 ou MIT.
- matrixmultiply 0.3.11: manifest de origem — https://docs.rs/crate/matrixmultiply/0.3.11/source/Cargo.toml.orig ; metadata crates.io — https://crates.io/crates/matrixmultiply/0.3.11
- rawpointer 0.2.1: metadata crates.io — https://crates.io/crates/rawpointer/0.2.1 ; repositório upstream — https://github.com/bluss/rawpointer/tree/v0.2.1
- rusttype 0.9.3: manifest de origem — https://docs.rs/crate/rusttype/0.9.3/source/Cargo.toml.orig ; licença documentada como MIT / Apache-2.0.

O campo `license` do Cargo usa expressão SPDX; a conjunção alternativa é representada por `OR`: https://doc.rust-lang.org/cargo/reference/manifest.html#the-license-and-license-file-fields

## 4. Escopo da correção

A allowlist continua exata e fechada. O normalizador só reescreve as seis combinações nome/versão/label listadas acima; qualquer combinação não revisada continua causando erro. A contagem esperada foi ajustada de 25 para 37 ocorrências, que corresponde ao conjunto observado no artefato #1894.

Não foram alterados:
- `Cargo.toml` ou `Cargo.lock`;
- versões ou seleção de dependências;
- licença dos crates Capri;
- decisão do titular sobre licença do produto;
- política de auditoria, RustSec ou tratamento de metadados desconhecidos.

## 5. Validação

A correção foi submetida no commit `c9cc2d3a`. **Não declarar a normalização validada em CI ainda:** o run #1896 estava IN_PROGRESS na última consulta, antes de executar o passo CycloneDX/normalização e `cargo audit`. O resultado final precisa ser confirmado nos logs do run #1896.
