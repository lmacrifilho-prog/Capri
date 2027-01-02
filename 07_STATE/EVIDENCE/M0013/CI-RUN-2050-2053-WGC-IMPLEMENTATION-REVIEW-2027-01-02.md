# M0013 — WGC capture, CI #2050–#2053 e revisão do HEAD — 2027-01-02

## Identidade e escopo

- Repositório: `lmacrifilho-prog/Capri`.
- Branch: `mission/M0013-uia-read-only-inspection`.
- Código observado: `2dc7b60b756d3dc6bf51b1850cb6928add66564f`.
- PR #42: aberta, Draft, não mesclada; base `mission/M0013-computer-use-read-only-isolated` em `246057218530243df0738c1962e5cb8cd51e60cf`.
- `main`: `4940282a88f95b113654cf379df26d96cdd484f2`, sem alteração.
- Dependências M0003, M0004 e M0009 continuam DONE por evidência; M0012 não é dependência e não foi reaberta.

## Reconciliação do código

- O HEAD `7691cce721ee0726c05b32f2ea2dfa86707fae79` introduziu captura real de um quadro via Windows Graphics Capture (WGC), além da UIA read-only preexistente.
- O adapter usa `windows-capture = 2.1.0`, captura BGRA8, desabilita o cursor, exclui janelas secundárias, limita dimensões/orçamento de bytes, pede um único quadro e passa o buffer para `CapturedFrame`, cujo ciclo de vida zera pixels no Drop.
- O supervisor da captura é separado da aquisição UIA; o contrato continua read-only e não ganhou API de input.
- O cabeçalho do módulo ainda afirma que `capture_window` está explicitamente `Unsupported`; essa frase ficou obsoleta após a implementação WGC e deve ser corrigida junto à próxima revisão do código.
- O commit `2dc7b60b756d3dc6bf51b1850cb6928add66564f` corrigiu apenas formatação e importação: removeu `PixelFormat` do import de produção e o colocou sob o módulo de testes. Não corrigiu ainda a cópia do buffer WGC.

## Evidência CI por SHA

- #2050 / run `53301380124`, push, SHA `7691cce`: FAILURE em `cargo fmt --all -- --check`; o workspace chegou ao `cargo check`, mas a validação restante foi interrompida pelo gate de formatação.
- #2051 / run `53301386801`, pull_request, SHA `7691cce`: FAILURE nos dois jobs. No Windows 11 ARM64 o `cargo check` concluiu, mas `cargo fmt --check` falhou; captura/screenshot foi skipped e o upload sem arquivos foi efeito secundário. No x64 o log também mostra diferenças de Rustfmt. Não há resultado de live WGC smoke nesse SHA.
- A advertência `unused import: PixelFormat` do SHA `7691cce` foi endereçada no commit seguinte `2dc7b60`.
- #2052 / run `53301798596`, push, SHA `2dc7b60`: estava `in_progress` na consulta.
- #2053 / run `53301804197`, pull_request, SHA `2dc7b60`: estava `in_progress` nos dois jobs (Windows x64 e Windows 11 Enterprise ARM64). Nenhum job/artifact tinha conclusão no momento desta evidência. Reconsultar antes de registrar PASS/FAIL.
- #2049 e execuções anteriores foram canceladas/substituídas por commits posteriores; não são falhas de código nem sucessos.
- Artefato de Cargo.lock gerado por #2051: ID `18466528838`, nome `capri-generated-cargo-lock-53301386801`; ZIP SHA-256 `d234a077b0d64f5a51978745686dbcc3556ee6c695c3c4668cc6f60801fe2c45`. O Cargo.lock extraído tem 169346 bytes e SHA-256 `0a877e3117fa0c1281067745d756dd0fc3057b64feeb80ae45a033417829e267`. É saída autêntica do Cargo para aquele run, não prova ainda de lockfile versionado/reprodutível.

## Revisão estática do buffer WGC — finding aberto

A função `copy_bgra_frame` cria `Vec::with_capacity(expected_bytes)` e depois chama `buffer.as_nopadding_buffer(&mut pixels)`. Na implementação da versão 2.1.0, o caminho sem padding retorna diretamente o buffer bruto antes de preencher o `Vec` de destino; o vetor pode continuar com length zero, levando `CapturedFrame::new` a rejeitar um frame válido. O caminho com padding tem lógica de cópia diferente. Esta constatação precisa de teste em CI e não deve ser classificada como falha de runtime observada ainda.

Correção proposta, sem `unsafe`: extrair linhas de `as_raw_buffer()` usando `row_pitch`, `stride_bytes` e aritmética checked; testar buffer tight/no-padding, buffer padded e input truncado; validar que o vetor final tem exatamente o tamanho esperado e zerar cópia temporária em erro. Não modificar enquanto outra execução CI estiver ativa; após #2053, reconsultar HEAD e aplicar só se o finding ainda existir.

## Dependências e supply chain

- Nova dependência direta: `windows-capture = "=2.1.0"`, licença MIT declarada.
- O grafo gerado inclui família Windows `0.101.x`, enquanto UIA usa `0.62.x` e GPUI/zed-scap mantém outra família `0.61.x`; isso aumenta compilação, superfície transitiva e a necessidade de revisão de compatibilidade.
- O pacote é recente (publicação documentada em 2026-12-30). A consulta do crates.io não listou advisories para o pacote naquele momento, o que não substitui análise do código, transitivas, licenças, SBOM e atualização de advisories.
- A auditoria formal completa de transitivas, licenças, manutenção, advisories e SBOM ainda não está concluída. Não remover ou trocar dependência sem teste e decisão fundamentada.
- O Cargo.lock versionado continua sem refletir a resolução completa dessa linha; não editar checksums/versões manualmente. Estabilizar resolução com Cargo e então versionar o arquivo validado.

## Estado dos critérios

- M0013 permanece `IN_PROGRESS`, **0/6 AC PASS; 6/6 NOT_VERIFIED**.
- Implementação WGC não equivale a validação ao vivo; #2051 não executou o smoke WGC.
- Ainda faltam evidências por AC de ausência de input/efeitos externos, identidade e revalidação do target, falhas explícitas, minimização/retention e fronteira estrutural sem mutação.
- OCR local e integração visual do observer à composição GPUI não estão demonstrados nesta entrega.
- Testes Cargo locais nesta sessão: NÃO EXECUTADOS; workspace local não montado.

## Próximos passos

1. Reconsultar #2052/#2053 no SHA `2dc7b60`; recolher os dois jobs, logs e artefatos.
2. Corrigir Rustfmt/imports adicionais somente se houver novos erros observados.
3. Corrigir `copy_bgra_frame` com cópia de linhas safe e testes tight/padded/truncado, após cessarem as execuções CI concorrentes.
4. Reexecutar Windows x64 e Windows 11 live UIA + WGC smoke; inspecionar a captura e comprovar fechamento do processo.
5. Revisar dependência e lockfile com saídas autênticas do Cargo, sem alterações manuais.
6. Atualizar evidências individuais AC-M0013-01..06; manter todos NOT_VERIFIED até prova direta.

Nenhuma alteração em `main`, merge, publicação, mudança de acesso ou promoção da PR Draft foi feita nesta atualização.
