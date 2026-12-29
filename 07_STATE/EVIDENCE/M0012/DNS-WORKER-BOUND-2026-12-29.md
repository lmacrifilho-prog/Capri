# M0012 — contenção de worker DNS após timeout — 2026-12-29

## Resultado da pesquisa isolada

- Branch: `research/M0012-dns-worker-bound`.
- HEAD validado: `85abf345134205ac97d771bdbb39352a8ac170b6`.
- CI Windows x64: [run #52391503285](https://github.com/lmacrifilho-prog/Capri/actions/runs/52391503285), job `162056945095`: **SUCCESS**.
- Ambiente: Windows Server 2022 x64, Rust 1.100.1, MSVC x64.
- `cargo fmt --all -- --check`, Clippy com `-D warnings`, testes do workspace e build Release passaram.

## Propriedade coberta pelo teste

O teste `dns_timeout_keeps_the_single_worker_permit_until_the_os_lookup_exits` usa um worker bloqueante controlado por fixture:

1. O worker sinaliza que começou e aguarda liberação explícita.
2. O waiter atinge o deadline e recebe `DnsTimedOut`.
3. A vaga do `Semaphore` continua ocupada enquanto o worker permanece ativo.
4. Uma segunda resolução atinge o próprio deadline sem iniciar outro worker.
5. Após liberar o primeiro worker, a resolução seguinte conclui e a vaga retorna.

O worker é mantido bloqueado por sincronização explícita; a asserção não depende de um atraso arbitrário para presumir que ele continua ativo.

## Incorporação à PR #32

- Branch integrada: `integration/M0012-browser-supply-chain`.
- Commit: `f41fdf669ec8fdd0480bdb1e4eec29b6e609cd49`.
- A implementação preexistente de DNS já mantinha o permit dentro do closure `spawn_blocking`. O commit extraiu esse trecho para `run_bounded_dns_lookup`, reutilizado pelo caminho real de resolução, e incorporou o teste determinístico.
- PR [#32](https://github.com/lmacrifilho-prog/Capri/pull/32) continua Draft e não mesclada.
- CI integrada [run #52527529907](https://github.com/lmacrifilho-prog/Capri/actions/runs/52527529907): **IN_PROGRESS** no último registro. Portanto, a evidência isolada é PASS; a integração ainda aguarda validação dos jobs Windows x64, Windows 11 e RustSec/SBOM.

## Limites e risco residual

- A fixture testa ownership do permit e contenção de workers após timeout.
- Não comprova cancelamento forçado de `ToSocketAddrs`, interrupção do resolver do Windows, nem comportamento de NRPT/VPN/split DNS.
- Não elimina a possibilidade de um worker continuar preso até a chamada do sistema operacional retornar.
- M0012-R2 e M0012-R8 permanecem **MITIGATED/PARTIALLY MITIGATED WITH RESIDUAL**, conforme a classificação já existente. Não há aceitação humana do risco residual neste registro.

## Evidência complementar de dependências na mesma PR

- Diagnóstico de feature graph [run #52527530000](https://github.com/lmacrifilho-prog/Capri/actions/runs/52527530000): **SUCCESS**.
- Artefato [#18146503299](https://github.com/lmacrifilho-prog/Capri/actions/runs/52527530000/artifacts/18146503299), SHA-256 `721c00e60adb6f5dbfa0b1f470d1544002817a785cd8f1474396495b9831cd53`.
- A árvore efetiva `capri-desktop` examinada não encontrou caminhos para `paste`, `ravif` ou `rav1e`; a consulta a `paste` retornou que o package ID não existe, com `pastey` como nome semelhante. Isso é diagnóstico do grafo de features, não substitui `cargo audit` global nem decide licença de pacotes Capri.
- R5 permanece aberto pela decisão de licença dos quatro pacotes próprios.

## Estado

M0012 permanece **IN_PROGRESS / NOT_READY_FOR_DONE**. Nenhum critério Browser foi promovido; nenhuma PR foi mesclada; `main` permanece inalterada.
