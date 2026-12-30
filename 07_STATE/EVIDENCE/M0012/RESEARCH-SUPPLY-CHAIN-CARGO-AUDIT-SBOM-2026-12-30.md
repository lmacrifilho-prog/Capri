# Diagnóstico — cargo audit e inventário SBOM da M0012

**Data:** 2026-12-30  
**Classificação:** `PASS` de subgate — advisories e geração/inventário SBOM; não fecha R5 nem a auditoria integral de supply chain.

## Resultado

**PASS — RustSec audit e geração dos quatro CycloneDX 1.6 SBOMs concluídos no commit testado.**

No job RustSec/SBOM do workflow [Run 52580734603](https://github.com/lmacrifilho-prog/Capri/actions/runs/52580734603):

- Job `162696699756`: conclusão `success`.
- `cargo +1.100.1 audit --file Cargo.lock --deny warnings` carregou 1.709 advisories e examinou 679 dependências de `Cargo.lock`.
- O comando terminou sem registrar advisories e o job prosseguiu para o upload dos artefatos.
- Foram gerados e validados os quatro SBOMs CycloneDX 1.6:
  - `apps/capri-desktop/capri-desktop.cdx.json`: 456 componentes.
  - `crates/capri-domain/capri-domain.cdx.json`: 58 componentes.
  - `crates/capri-application/capri-application.cdx.json`: 59 componentes.
  - `crates/capri-infrastructure/capri-infrastructure.cdx.json`: 154 componentes.
- O job normalizou 25 ocorrências exatas de licenças de terceiros distribuídas pelos quatro SBOMs.

## Evidência de integridade e continuidade

- Commit testado: `1bf1cec577e7cd49bc6d09655b7787e09d6813c3`.
- HEAD atual da branch `integration/M0012-browser-supply-chain` consultado: `be55c661c60d0ded69924678f06a30c4f02e7be7`.
- Comparação GitHub: o HEAD atual está 11 commits à frente; a comparação listou apenas alterações documentais.
- Hash do blob `Cargo.toml` no commit testado e no HEAD atual: `5d74130f9a4dc380b0fbc4fedf44366e15fa5864`.
- Hash do blob `Cargo.lock` no commit testado e no HEAD atual: `f4ce8b70c39fa02180952a4eb59e836978c13521`.
- Portanto, o grafo declarativo/lockfile auditado permanece idêntico ao snapshot atual da branch; esse PASS não depende de presumir a equivalência de versões.

## Artefato

- Artifact: [18168783628 — capri-cyclonedx-sbom-52580734603](https://github.com/lmacrifilho-prog/Capri/actions/runs/52580734603/artifacts/18168783628).
- Tamanho: 111.285 bytes.
- SHA-256: `d6ab6c05c515564f880692d397dd9a8c4e53a873018c87c0f605e90dca8d40e8`.
- O job RustSec/SBOM foi `success`; o workflow agregado Run 52580734603 não foi globalmente verde porque o job GUI do Browser falhou ao exigir uma capacidade browser-process ausente no Evergreen 159.

## Limites que permanecem

O próprio job registrou explicitamente quatro pacotes internos da Capri sem licença declarada:

- `capri-application@0.1.0`
- `capri-desktop@0.1.0`
- `capri-domain@0.1.0`
- `capri-infrastructure@0.1.0`

Nenhum `license` field foi adicionado aos manifests e nenhuma licença foi presumida. O relatório informa que a decisão permanece com o titular dos direitos.

Este resultado comprova apenas:
1. ausência de advisories no scan RustSec realizado sobre o lockfile do commit indicado;
2. geração dos quatro SBOMs e normalização das ocorrências de licenças de terceiros reconhecidas.

Este resultado **não** comprova:
- decisão/declaração da licença dos pacotes internos Capri;
- revisão jurídica de todas as obrigações de terceiros;
- auditoria de fontes/actions, assinaturas, provenance ou integridade de todo artefato produzido;
- encerramento de R5 (supply chain/licenças).

## Estado

`SUPPLY-CHAIN-DIAG-01 = PASS` para cargo audit do lockfile e geração/inventário SBOM.  
`M0012-R5 = OPEN` enquanto as quatro licenças internas e a revisão integral de obrigações permanecerem pendentes.  
M0012 permanece `IN_PROGRESS / NOT_READY_FOR_DONE`.
