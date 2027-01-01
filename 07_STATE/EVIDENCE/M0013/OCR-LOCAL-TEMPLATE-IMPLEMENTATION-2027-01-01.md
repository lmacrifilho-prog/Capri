# Evidência de implementação — OCR local delimitado — 2027-01-01

**Repositório:** `lmacrifilho-prog/Capri`  
**Branch:** `mission/M0013-computer-use-observe`  
**Estado da missão:** `IN_PROGRESS`; 0/6 AC PASS.  
**Estado desta evidência:** implementação inspecionada; validação funcional em desktop real ainda não comprovada.

## 1. Implementação observada

O OCR local não está mais ausente. A branch contém:

- `crates/capri-infrastructure/src/local_template_ocr.rs`: `LocalTemplateOcrAdapter`, implementando `LocalOcrPort`.
- `crates/capri-application/src/computer_use.rs`: `DesktopOcrObservationService`, que orquestra UIA → uma frame → recorte explícito → OCR → revalidação UIA.
- `crates/capri-infrastructure/src/lib.rs`: exporta o adapter local.
- `apps/capri-desktop/src/main.rs`: `attach_desktop_observation` compõe primeiro o adapter UIA e depois o OCR local no runtime Windows.
- `crates/capri-infrastructure/Cargo.toml`: fixa `ocr = 0.1.6` com `default-features = false` e Rayon `1.12.0`.

O motor usado é `ocr::webocr::TemplateOcr`, uma implementação de template matching sem modelo ML no caminho `webocr`; a biblioteca cria os templates a partir de fontes do sistema durante a inicialização lazy. A documentação upstream descreve esse caminho como local/puro e sem modelo:  
- https://docs.rs/crate/ocr/0.1.6/source/ARCHITECTURE.md  
- https://docs.rs/crate/ocr/0.1.6/source/README.md  
- https://docs.rs/crate/ocr/0.1.6/source/Cargo.toml.orig

A seleção do módulo `webocr::TemplateOcr` não equivale a afirmar que todos os componentes opcionais do pacote `ocr` são usados. O adapter Capri não chama API de rede, servidor, gravação de arquivo ou persistência de imagem.

## 2. Limites implementados no adapter

- Pool privado de Rayon limitado a 1–2 threads; engine carregado uma vez, sob demanda.
- Frame de entrada: dimensões não nulas, máximo 16 MP/64 MiB, buffer RGBA8 com comprimento exato.
- Região explícita, relativa ao frame: dimensão máxima 4.096 por eixo e 2 MP.
- Apenas pixels dentro da região solicitada são convertidos para grayscale e entregues ao motor; alpha é ignorado porque o contrato WGC não declara sua semântica.
- Saída limitada a 128 linhas e 4.096 caracteres; cada caractere e linha carrega caixa delimitadora e score de similaridade.
- As caixas são deslocadas para as coordenadas do frame original e verificadas contra a região solicitada.
- Não há escrita de frames/texto em disco nem transporte remoto no adapter.

## 3. Guardas na camada Application

Antes de aceitar texto OCR, o serviço:

1. valida timeout e forma/limite da região;
2. inspeciona o target UIA e recusa árvore truncada ou janela sem bounds;
3. captura somente a janela selecionada;
4. inspeciona novamente o mesmo target, exigindo bounds estáveis e árvore completa;
5. converte a região para coordenadas de tela e nega OCR se intersectar controle marcado como password; se password não tiver bounds, nega também;
6. executa o OCR em worker limitado;
7. valida limites, caixas, scores e confiança mínima; rejeita score por caractere abaixo de 0,50;
8. inspeciona novamente a janela e repete a exclusão de password; mudança de target/geometria, árvore truncada ou erro resulta em falha explícita.

O score é similaridade de template (0–1), não probabilidade calibrada. Não tratar 0,50 como qualidade universal comprovada; precisa de avaliação com janelas/fontes reais.

## 4. Testes já presentes (ainda precisam de execução no HEAD atual)

Em `crates/capri-application/src/computer_use.rs`:

- `local_ocr_returns_region_bound_results_only_after_three_stable_uia_checks`
- `local_ocr_is_blocked_when_password_control_intersects_crop`
- `local_ocr_fails_closed_when_a_password_control_has_no_bounds`
- `local_ocr_fails_closed_when_ui_tree_is_truncated`
- `local_ocr_rejects_low_similarity_without_returning_text`
- `local_ocr_rejects_results_outside_the_authorized_region`
- `local_ocr_discards_results_when_window_geometry_changes`

Em `crates/capri-infrastructure/src/local_template_ocr.rs`:

- `crop_is_limited_to_the_requested_region_and_boxes_are_offset` — usa fonte sintética de teste, não prova reconhecimento em janela real.
- `out_of_frame_region_is_rejected_before_ocr`.

## 5. Lacunas / limites de validação

- Não foi observado nesta sessão um teste end-to-end combinando UIA real, WGC real e OCR do texto renderizado em uma janela Windows.
- Não foi observada uma prova de qualidade com fontes/escala/DPI variados. A inicialização com fontes do sistema pode variar entre máquinas.
- O caminho de OCR está composto no runtime Windows, mas a composição não executa leitura de tela no startup; o motor é lazy.
- CI #1896, no commit `c9cc2d3a2a0daca8b02a5ecbc07e654e05a38449`, estava `IN_PROGRESS` na última consulta. O job de GUI Windows 11 é `skipped` em evento `push`; portanto esse run, mesmo que passe, não provará o fluxo nativo completo UIA/WGC/OCR.
- Nenhum critério AC-M0013 foi promovido com base apenas na presença do código ou nos testes ainda não executados.

## 6. Conclusão

OCR local delimitado está implementado e composto no runtime Windows. **Não está validado funcionalmente em desktop real nesta evidência.** M0013 permanece `IN_PROGRESS`, 0/6 AC PASS; todos os AC continuam `NOT_VERIFIED` até execução e inspeção das evidências aplicáveis.


## 7. Gap de conformidade do fallback — revisão estática

A arquitetura `03_ARCHITECTURE/COMPUTER_USE_ARCHITECTURE.md` diz que OCR só deve ser usado quando UIA estiver ausente ou não expuser informação suficiente para o alvo explicitamente pedido, e que a razão do fallback deve ser registrada em metadados de auditoria.

Na API Application observada (`recognize_window_region(target, region, timeout)`), não há parâmetro tipado para a razão de fallback nem port/callback de auditoria que registre esse motivo. A função revalida target, bounds, árvore truncada e password region; isso protege o crop, mas não prova que a condição de fallback UIA foi cumprida ou auditada. Tratar como gap aberto, não como vulnerabilidade explorada. Antes de promover AC-03/04, impor a justificativa na fronteira Application/Policy e gravar apenas metadados mínimos, sem conteúdo OCR ou imagem.

A geração de templates usa fontes instaladas no Windows, não assets de fonte versionados/hash-pinned. Isso pode variar entre ambientes; medir precisão/falsos positivos por fonte, escala e DPI. `match_score` representa similaridade, não probabilidade calibrada.

**Resultado:** implementação e testes de ports estão registrados; prova end-to-end de UIA + WGC + OCR em janela real e conformidade do gate de fallback ainda não estão demonstradas. ACs permanecem NOT_VERIFIED.
