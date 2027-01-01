# POC — contrato OCR com caixa por linha — 2027-01-01

**Branch:** `poc/M0013-line-level-ocr-contract`  
**Base:** pesquisa `research/M0013-rusto-ocr-backend`, que deriva do estado M0013.  
**Último commit desta POC:** `22ff8385370dda69f9664e8c78ee360f5a5900ba`.  
**Estado:** experimental; CI #1901 em fila na última consulta; não integrado.

## Motivação

A API de OCR do RustO entrega uma coleção de resultados por linha: `text`, `score`, quatro pontos de caixa e frame. Ela não entrega caixas individuais por caractere. O contrato antigo do Capri exigia pelo menos uma caixa por caractere para qualquer linha com texto, levando à tentação de derivar boxes artificiais a partir da caixa da linha. Isso seria semanticamente incorreto.

A POC permite `OcrLineSnapshot.characters = []` para indicar explicitamente que o provider só fornece a caixa/score da linha. Nenhuma caixa por caractere é inventada.

## Alterações POC

1. `crates/capri-domain/src/computer_use.rs`
   - Documenta que `characters` pode estar vazio quando o provider é line-only.
   - Proíbe sintetizar caixas de caractere a partir da caixa da linha na semântica do contrato.

2. `crates/capri-application/src/computer_use.rs`
   - `validate_ocr_lines` valida sempre texto, score e caixa da linha dentro do crop.
   - Limita o total de caracteres de texto (não apenas a quantidade de character boxes), evitando que line-only bypass o limite de 4.096 caracteres.
   - Quando há character boxes, continua validando todas individualmente e mantendo a regra de score mínimo 0,50 por caractere.
   - Quando não há character boxes, aplica o mesmo limite mínimo 0,50 ao score da linha.
   - O score médio usa scores por caractere em providers character-aware; para providers line-only, usa os scores das linhas. Nunca preenche caixas artificiais.

3. Testes adicionados:
   - `local_ocr_accepts_line_level_boxes_without_synthetic_character_boxes`: aceita uma linha com caixa e score, sem character boxes, e confirma `mean_match_score`.
   - `local_ocr_rejects_low_confidence_line_only_results`: rejeita score de linha abaixo de 0,50.

Os testes anteriores de password-region, árvore truncada, target stale, score baixo por caractere e caixas fora do crop permanecem no módulo.

## Critérios que esta POC NÃO satisfaz

- Não adiciona ainda `rusto-core` nem o adapter RustO ao runtime.
- Não baixa, armazena ou inclui modelos.
- Não provou o grafo Windows x64 ou RustSec do RustO.
- Não resolve a revisão de `unsafe` presente em dependências do Rusto upstream.
- Não resolve o gate de política: a API ainda não exige um motivo tipado de fallback UIA ausente/materialmente incompleta nem registra esse motivo como metadado de auditoria.
- Não prova qualidade OCR, UIA/WGC/OCR end-to-end, desempenho ou consumo em máquina real.

## Checksums documentados para o candidato PP-OCRv6 Tiny MNN

Fonte: manifesto `SHA256SUMS` do modelo `byrizki/rusto-models`, no snapshot identificado pelo histórico como commit assinado `7cde0ed`:

| Asset | SHA-256 |
|---|---|
| `ppocrv6-tiny/det.mnn` | `7d5badf4799718dbe17113b29d75ffcf37e90fc575fcba4e7b7dd1cb641508a1` |
| `ppocrv6-tiny/rec.mnn` | `539ad7adcdc2bc92d824903eba323b19205d1091ef7c2f1c119daf7fcfb5d285` |
| `ppocrv6-tiny/dict.txt` | `c5cbe34ef40c29c4df07ed012bf96569cb69a2d2a01a07027e9f13cb832bd9cd` |

Esses valores são os digests publicados no manifesto; os três bytes dos assets ainda não foram baixados/re-hashados localmente. Uma futura integração deve fixar o commit completo do snapshot, verificar os bytes localmente e falhar fechado se qualquer digest divergir. Nenhum download automático pode ocorrer no processo Capri.

## CI

Workflow #1901 (push da branch POC) deve validar o contrato no Windows x64. O resultado precisa ser verificado antes de considerar a POC estável. O job GUI pode ser skipped em evento push; isso não é prova UIA/WGC.

**Estado da missão oficial:** M0013 continua IN_PROGRESS, 0/6 AC PASS na branch `mission/M0013-computer-use-observe`. Esta POC não altera o estado da missão oficial.


## CI e formatação da POC

- Commit de código atual após ajuste de formatação: `4e1a1e45eb2ae7bb0f1c9680841dc02bc6aa366a`.
- Run #1901 (`53195523856`), SHA anterior `22ff838`: o job Windows x64 falhou apenas em `cargo fmt --check`, por uma quebra de linha no cálculo de `mean_match_score`. O runner não chegou aos testes da workspace. A lista de falhas não indicou Clippy ou erros de compilação da alteração nesta etapa.
- Run #1902 (`53195673580`), SHA `4e1a1e45`: criado após aplicar exatamente o wrap recomendado pelo rustfmt Windows; estava `pending` na última consulta.
- Não declarar teste funcional da POC como PASS antes de #1902 concluir. A normalização de SBOM e o job de auditoria RustSec também fazem parte dos gates; o job GUI é skipped em push.
