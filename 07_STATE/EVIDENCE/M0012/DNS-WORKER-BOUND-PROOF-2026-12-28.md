# M0012 — prova de contenção do worker DNS após timeout

- Data: 2026-12-28 (BRT).
- Repositório: lmacrifilho-prog/Capri.
- Branch experimental: research/M0012-dns-worker-bound.
- Commit validado: 85abf345134205ac97d771bdbb39352a8ac170b6.
- CI Windows x64: [run #52391503285](https://github.com/lmacrifilho-prog/Capri/actions/runs/52391503285).

## Validação

A workflow executou em Windows Server 2022 x64 com Rust 1.100.1 e MSVC x64. Rustfmt, Clippy com -D warnings, testes de workspace e build Release passaram. O grupo de testes de capri-infrastructure concluiu 136/136 testes; os demais grupos do workspace também passaram.

Teste central: dns_timeout_keeps_the_single_worker_permit_until_the_os_lookup_exits.

1. Um worker spawn_blocking adquire o único permit global e aguarda sinal explícito da fixture.
2. O waiter assíncrono atinge seu deadline e retorna DnsTimedOut.
3. O teste verifica que o permit continua indisponível enquanto o worker ainda está ativo.
4. Uma segunda resolução expira à espera do mesmo permit, sem iniciar outro worker.
5. A fixture libera o primeiro worker; uma terceira chamada completa e o permit volta a ficar disponível.

A primeira execução [#52384996971](https://github.com/lmacrifilho-prog/Capri/actions/runs/52384996971) falhou porque o worker não sinalizou início dentro de 2 segundos. O teste foi ajustado para aguardar até 10 segundos pelo sinal de startup; o deadline efetivo da resolução continua independente e curto. A execução seguinte #52391503285 passou.

## Limitações e decisão

- O teste usa um worker determinístico, não um ToSocketAddrs realmente travado. Não prova cancelamento nem interrupção forçada do resolvedor do Windows.
- O código experimental não foi integrado à branch da PR #32.
- R2/R8 continuam PARTIALLY MITIGATED — RESIDUAL. A evidência reduz a incerteza sobre contenção de workers após timeout, mas permanecem riscos de disponibilidade/encerramento associados ao resolver síncrono do SO. Faltam cenários de NRPT, VPN/split DNS, A/AAAA e travamento real.
- Nenhum PASS de M0012 foi promovido por este teste isolado.
