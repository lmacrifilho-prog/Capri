# Pesquisa de backend OCR — RustO / PP-OCRv6 Tiny — 2027-01-01

**Estado:** candidato para protótipo isolado; NÃO selecionado, integrado ou validado.  
**Branch de pesquisa:** `research/M0013-rusto-ocr-backend`  
**Base:** `mission/M0013-computer-use-observe` em `342d5cc291f2fd311593a16da4a6a2f17c3c6de1`.  
**Missão proprietária:** M0013; continua IN_PROGRESS, 0/6 AC PASS.

## 1. Motivação

O backend atual `ocr 0.1.6` foi identificado no grafo de produção Windows x64 como origem das seis advertências rejeitadas por `cargo audit --deny warnings`:

| Pacote / versão | Advisory | Tipo |
|---|---|---|
| `chrono 0.4.46` | RUSTSEC-2026-0543 | unmaintained |
| `custom_derive 0.1.7` | RUSTSEC-2025-0058 | unmaintained |
| `paste 1.0.15` | RUSTSEC-2024-0436 | unmaintained |
| `rusttype 0.9.3` | RUSTSEC-2021-0140 | unmaintained |
| `ttf-parser 0.15.2` | RUSTSEC-2026-0192 | unmaintained |
| `rand 0.7.3` | RUSTSEC-2026-0097 | unsound |

O dependency-tree step do CI #1900 confirmou, no target `x86_64-pc-windows-msvc`, que pelo menos estes dois pacotes chegam ao executável desktop pelo caminho normal/build:

- `paste 1.0.15 → simba 0.7.3 → nalgebra 0.30.1 → imageproc 0.23.1 → ocr 0.1.6 → capri-infrastructure → capri-desktop`.
- `ttf-parser 0.15.2 → owned_ttf_parser 0.15.2 → rusttype 0.9.3 → imageproc 0.23.1 → ocr 0.1.6 → capri-infrastructure → capri-desktop`.

Não adicionar exceções no auditor. A normalização SPDX das quatro SBOMs já passou no CI #1900; o bloqueio restante de supply-chain é RustSec.

## 2. Candidato: RustO com PP-OCRv6 Tiny (MNN)

A pesquisa encontrou uma composição potencialmente adequada ao desktop Windows:

- Repositório upstream: https://github.com/byrizki/rusto-rs
- Commit de fonte inspecionado: `59b21bb1863bc1ec9205c6efbae6ae71c0dfd809`.
- Pacote core: `rusto-core 0.4.1`, licença MIT.
- Engine: `rusto-nn 0.4.1`, licença MIT OR Apache-2.0; executa o formato MNN em Rust puro.
- Assets: PP-OCRv6 Tiny FP32 — detector, reconhecedor e dicionário; o catálogo documenta MNN, ONNX e RTen. O cartão declara MNN como formato recomendado para Windows nativo; RTen é recomendado para WASM/ambientes sem toolchain C.
- A nota de licença do cartão do modelo distingue o motor RustO (MIT/Apache-2.0) dos pesos Indra (OpenRAIL-M) e indica PP-OCRv6 Tiny FP32 como a opção permissiva Apache-2.0. Os cartões oficiais PaddlePaddle para PP-OCRv6 Tiny det/rec também declaram Apache-2.0.

Fontes consultadas:
- RustO source/API: https://github.com/byrizki/rusto-rs/tree/59b21bb1863bc1ec9205c6efbae6ae71c0dfd809
- Manifest `rusto-core`: https://github.com/byrizki/rusto-rs/blob/59b21bb1863bc1ec9205c6efbae6ae71c0dfd809/crates/rusto-core/Cargo.toml
- Manifest `rusto-nn`: https://github.com/byrizki/rusto-rs/blob/59b21bb1863bc1ec9205c6efbae6ae71c0dfd809/crates/rusto-nn/Cargo.toml
- Model card / formatos / integridade: https://huggingface.co/byrizki/rusto-models
- Cartão oficial de detecção: https://huggingface.co/PaddlePaddle/PP-OCRv6_tiny_det
- Cartão oficial de reconhecimento: https://huggingface.co/PaddlePaddle/PP-OCRv6_tiny_rec_safetensors
- Licença upstream PaddleOCR: https://github.com/PaddlePaddle/PaddleOCR/blob/main/LICENSE

## 3. Caminho de integração que deve ser prototipado

Preferir dependência direta de `rusto-core` no commit exato acima, em vez do pacote raiz `rusto-rs`.

A razão é importante: o pacote raiz contém `src/download.rs` e uma API `parse_config_with_auto_download` que pode baixar assets quando caminhos/modelos locais falham. O caminho proposto não deve compilar nem chamar essa API.

A API core observada permite:

1. criar `InitializeConfig::ppv6(det_model_path, rec_model_path, dict_path)` com caminhos explícitos;
2. chamar `rusto_core::engine::RustO::initialize(config)`;
3. chamar `detect_text_rgb(pixels, width, height, stride, options)` usando somente o buffer RGB já recortado e validado pela Application;
4. receber resultados estruturados com caixas e score, convertendo-os para `OcrLineSnapshot`/ `OcrCharacterSnapshot` sem persistir frame ou texto.

O backend nativo `MnnSession::from_path` usa `rusto_nn::Model::from_file` e executa os grafos MNN. Portanto, o protótipo deverá usar os arquivos `.mnn` do PP-OCRv6 Tiny em vez do caminho RTen opcional. O carregamento deve falhar imediatamente quando os três assets locais não existirem; nenhuma busca/cache/download de rede pode ser chamada.

## 4. Sinais positivos e limites da auditoria de dependências

Foi feita análise estática do `Cargo.lock` do repositório RustO, commit `59b21bb...`, partindo dos pacotes `rusto-core` e `rusto-nn`. A análise alcançou 75 pacotes no lockfile e não encontrou nenhum dos seis nomes/versões advertidos acima na closure percorrida.

**Isso não é uma execução de `cargo tree` nem de `cargo audit` no workspace Capri.** O lockfile upstream também contém `paste 1.0.15` no conjunto total do workspace; a análise estática não o encontrou como dependência alcançável a partir dos dois pacotes raiz usados. A confirmação deverá ser feita no branch POC, usando Cargo 1.100.1 e target Windows x64:

- `cargo tree --locked --package capri-desktop --target x86_64-pc-windows-msvc --edges normal,build --invert paste`
- `cargo tree --locked --package capri-desktop --target x86_64-pc-windows-msvc --edges normal,build --invert ttf-parser`
- `cargo +1.100.1 audit --file Cargo.lock --deny warnings`

A adição só pode ser considerada após as duas árvores e o auditor confirmarem que nenhuma dependência avisada chega ao produto. Não permitir allowlist/ignore para contornar o gate.

## 5. Riscos que ainda impedem a seleção

### 5.1 Código unsafe dentro de dependências — incompatibilidade com a restrição atual

A inspeção estática do commit upstream `59b21bb1863bc1ec9205c6efbae6ae71c0dfd809` encontrou uma superfície `unsafe` ampla em `rusto-nn`, não apenas no carregamento:

- `rusto-nn/src/model.rs`: `Mmap::map` sobre arquivo local;
- `rusto-nn/src/par/pool.rs`: `transmute` de lifetime para agendar closure concorrente;
- `rusto-nn/src/par/iter.rs`: acesso indexado por ponteiro cru;
- `rusto-nn/src/kernels/gemm/avx2.rs` e `avx512.rs`: wrappers `Send`/`Sync` para ponteiro mutável e kernels SIMD;
- `rusto-nn/src/kernels/gemm/mod.rs`, `activation.rs`, `binary.rs`, `depthwise.rs`, `pool.rs`, `reduction.rs` e `unary.rs`: blocos/funções SIMD unsafe selecionados por detecção de recursos;
- `rusto-nn/src/schema/reader.rs` e `schema/mnn.rs`: conversões de slice bruto e transmute de discriminants;
- `rusto-core/src/engine.rs`: `transmute` de ponteiro atômico para `SessionLoader` opcional.

A revisão também encontrou módulos FFI/C++ separados no workspace (não usados pelo plano MNN direto), mas isso não elimina o unsafe do caminho `rusto-nn` puro Rust. O manifest `rusto-core` ativa `parallel`, `onnx` e `rten` em sua dependência `rusto-nn`; não é possível afirmar que o POC compile sem a implementação ampla do backend.

**Decisão de triagem:** dado o requisito Capri de não introduzir código `unsafe`, RustO é **REJEITADO como backend elegível no estado atual**. O fato de o código de integração Capri respeitar `#![forbid(unsafe_code)]` não restringe nem audita os blocos unsafe das dependências. Só poderia voltar à avaliação mediante revisão e autorização explícita da regra, ou um fork/engine alternativo que elimine a superfície unsafe inteira relevante e volte a passar auditoria, CI e testes. Não basta deixar callbacks opcionais sem registro.

### 5.2 Hash e proveniência dos pesos

O manifesto `SHA256SUMS` foi aberto e contém digests publicados para os três assets PP-OCRv6 Tiny MNN (ver seção 8). **Os bytes dos assets não foram baixados nem re-hashados localmente.** Para qualquer alternativa futura compatível com as restrições:

- fixar a revisão imutável do repositório de modelos;
- obter e validar o SHA-256 real de `det.mnn`, `rec.mnn` e `dict.txt`;
- registrar tamanho, origem e licença de cada arquivo;
- implementar verificação local antes de abrir cada asset;
- definir como os assets chegam ao instalador/pacote (bundle assinado ou pacote offline separado). Não permitir auto-download no processo Capri.

O cartão do repositório RustO tem metadado global MIT, enquanto a nota do próprio cartão distingue a licença dos pesos por família. Usar somente PP-OCRv6 Tiny com evidência específica Apache-2.0 e preservar a licença/NOTICE aplicável ao bundle de pesos. Não usar os pesos Indra (OpenRAIL-M) sem nova avaliação.

### 5.3 Qualidade, consumo e comportamento

Ainda não há benchmark executado no Capri. O protótipo deve medir:

- memória residente e pico de alocação;
- CPU threads efetivas e latência de inicialização/inferência;
- qualidade por idioma, fonte, escala, DPI, rotação, antialiasing e fundo;
- texto, score e caixas comparados a fixture sintética e fixture Windows real;
- falsos positivos e falsos negativos; score não deve ser tratado como probabilidade sem calibração;
- encerramento/timeout com worker ainda ocupado e prevenção de fan-out.

Manter limites rígidos de frame/crop, pool privado de no máximo duas threads e revalidação de target. Se o engine não suportar interrupção, registrar timeout como deadline soft, mantendo slot ocupado até término real.

## 6. Alternativas examinadas

| Alternativa | Resultado da triagem |
|---|---|
| `readrs 2.1.0` | Não priorizar: documentação descreve ORT binário nativo no build e download de runtime/modelo por padrão; caminhos locais existem, mas aumentam o risco de supply-chain/binary egress. |
| `fontdue 0.9.5` | Rejeitado como substituto direto: é somente parser/rasterizador de fonte, não OCR, e seu manifest depende de `ttf-parser 0.25`, coberto por RUSTSEC-2026-0192. |
| `skrifa` / `swash` | Parser/rasterizador tipográfico moderno; candidato para reconstruir o antigo template matcher sem `ttf-parser`, mas não é motor OCR e exigiria reimplementar segmentação/matching e medir qualidade. |

## 7. Critério de decisão

**Status atual: REJEITADO sob a restrição Capri de não introduzir código `unsafe`.**

RustO não pode ser proposto para integração enquanto mantiver unsafe de terceiro no backend alcançável. Uma eventual reavaliação exigiria fork/engine comprovadamente sem unsafe no caminho de execução, pin completo de fonte/modelos, confirmação de grafo Windows x64 e `cargo audit --deny warnings`, assets locais re-hashados, build/test Windows e prova end-to-end. Independentemente do motor, M0013 ainda exige que a solicitação Application contenha motivo tipado para UIA ausente/materialmente incompleta e registre somente metadados mínimos de auditoria.

M0013 permanece IN_PROGRESS, 0/6 AC PASS. Esta pesquisa não promove AC, não muda a branch ativa, não altera `main`, e não substitui o resultado pendente do CI #1900.


## 8. Checksums verificados no manifesto upstream — PP-OCRv6 Tiny MNN

A página atual `byrizki/rusto-models` identifica no histórico de `SHA256SUMS` o commit de 12/12/2026 `7cde0ed` (“restore multilingual packs”), com assinatura verificada. O arquivo `SHA256SUMS` foi aberto na revisão e contém os seguintes digests para a pasta `ppocrv6-tiny/`:

| Asset | SHA-256 publicado |
|---|---|
| `ppocrv6-tiny/det.mnn` | `7d5badf4799718dbe17113b29d75ffcf37e90fc575fcba4e7b7dd1cb641508a1` |
| `ppocrv6-tiny/rec.mnn` | `539ad7adcdc2bc92d824903eba323b19205d1091ef7c2f1c119daf7fcfb5d285` |
| `ppocrv6-tiny/dict.txt` | `c5cbe34ef40c29c4df07ed012bf96569cb69a2d2a01a07027e9f13cb832bd9cd` |

Fontes:
- Página model card e lista de formatos/arquivos: https://huggingface.co/byrizki/rusto-models
- Manifesto de integridade: https://huggingface.co/byrizki/rusto-models/blob/main/SHA256SUMS
- Histórico do manifesto (commit assinado abreviado `7cde0ed`): https://huggingface.co/byrizki/rusto-models/commits/main/SHA256SUMS

**Limite de proveniência:** os digests são valores publicados no manifesto visto em `main`; o corpo binário dos três assets não foi baixado nem re-hashado nesta etapa. Antes de vendorizá-los no Capri, fixar o commit completo do snapshot do modelo e recalcular localmente os três hashes sobre os bytes obtidos. Não usar a branch móvel `main` em configuração de release.

## 9. Compatibilidade do contrato OCR Capri — lacuna de representação

O contrato atual Capri `OcrLineSnapshot` contém texto, caixa da linha, score e uma lista de `OcrCharacterSnapshot`. O validator Application recusa linha com texto não vazio e lista de caracteres vazia, e o score médio do resultado é calculado sobre scores por caractere.

O API RustO `DetectTextResult::Structured(Vec<TextResult>)` fornece, para cada linha, `text`, `score`, quatro pontos de caixa e frame axis-aligned. Não expõe segmentação/caixas individuais por caractere. **Não converter o box da linha em boxes sintéticos por caractere.** Isso inventaria evidência geométrica e score por símbolo.

Antes de um adapter RustO ser integrado, é necessária uma decisão explícita de domínio/API:
- suportar observações OCR com box/score somente por linha e declarar que character boxes são indisponíveis; ou
- definir um contrato separado de line-only OCR e adaptar validação/score médio sem diminuir os gates de região, score, alvo, password e timeout.

Uma mudança de contrato deve ter testes negativos/positivos, atualização dos consumidores e aprovação de arquitetura. Até lá, o candidato é somente pesquisa.

## 10. Outra alternativa rejeitada na triagem — ocr-rs 2.4.1

`ocr-rs 2.4.1` oferece PaddleOCRv6 Tiny e API in-memory, mas a ficha Docs.rs lista dependências de build `bindgen`, `cc` e `cmake`; a descrição indica runtime MNN. Isso implica toolchain/C++/FFI em conflito com a diretriz Capri de runtime 100% Rust/sem C++ no core. Portanto não é candidato prioritário, mesmo antes de comparar as advisories do seu grafo.

Fonte: https://docs.rs/crate/ocr-rs/2.4.1

## 11. Reavaliação de status

**RustO está REJEITADO sob a restrição de não introduzir código `unsafe`.** A análise encontrou diversos pontos unsafe no `rusto-nn` alcançável, incluindo mmap, raw pointers, transmute de lifetime e kernels SIMD. Os hashes dos pesos são os valores publicados no manifesto, não re-hash local; o commit completo do snapshot ainda não está fixado. A POC line-only pode servir para outro backend que respeite a política. Nenhum código RustO/modelo foi adicionado à branch ativa ou ao binário Capri.
