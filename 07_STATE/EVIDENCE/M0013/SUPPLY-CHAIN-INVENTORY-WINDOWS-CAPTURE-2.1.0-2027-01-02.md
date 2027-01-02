# M0013 — inventário preliminar de supply chain de `windows-capture 2.1.0`

**Data:** 2027-01-02  
**Escopo:** inventário transitivo do nó `windows-capture 2.1.0`, metadados públicos de licença/MSRV encontrados e advisories RustSec relevantes.  
**Estado:** PARCIAL — não fecha M0013-R9.

## Proveniência e snapshot de resolução

A dependência direta do adapter está fixada em `windows-capture = "=2.1.0"` em `crates/capri-infrastructure/Cargo.toml`. O pacote upstream declara MIT e publicou a versão 2.1.0 em 2026-12-30; os metadados declaram as dependências `parking_lot`, `rayon`, `thiserror` e a família `windows-* 0.101`.

A árvore abaixo foi reconstruída a partir do arquivo gerado pelo Cargo 1.100.1 nos runs CI #2066 e #2067. Os dois artefatos independentes tinham 169.346 bytes e SHA-256 idêntico:

`0a877e3117fa0c1281067745d756dd0fc3057b64feeb80ae45a033417829e267`.

Este é um snapshot reproduzível, mas **não é ainda o `Cargo.lock` versionado na branch**. O lock versionado continua antigo e R7 permanece aberto. Portanto, o inventário não deve ser tratado como prova de que o grafo atual já está congelado no repositório.

## Grafo transitivo encontrado

34 pares nome/versão alcançáveis a partir de `windows-capture 2.1.0` no lock gerado:

| Grupo | Pacotes resolvidos |
|---|---|
| Captura | `windows-capture 2.1.0` |
| Concorrência | `parking_lot 0.13.0`, `parking_lot_core 0.10.0`, `lock_api 0.5.0`, `scopeguard 1.2.0`, `smallvec 1.16.8`, `rayon 1.12.0`, `rayon-core 1.13.0`, `either 1.19.0`, `crossbeam-deque 0.8.8`, `crossbeam-epoch 0.9.21`, `crossbeam-utils 0.8.23` |
| Windows projection | `windows-collections 0.101.0`, `windows-core 0.101.0`, `windows-future 0.101.0`, `windows-implement 0.101.0`, `windows-interface 0.101.0`, `windows-link 0.101.0`, `windows-reference 0.101.0`, `windows-result 0.101.0`, `windows-strings 0.101.0`, `windows-threading 0.101.0`, `windows-time 0.101.0`, `windows-link 0.2.1` |
| Macros/erro/suporte | `thiserror 2.0.32`, `thiserror-impl 2.0.32`, `syn 2.0.119`, `syn 3.0.15`, `proc-macro2 1.0.113`, `quote 1.0.47`, `unicode-ident 1.0.27`, `bitflags 2.13.4` |
| Plataforma | `libc 0.2.192`, `redox_syscall 0.9.5` |

## Metadados confirmados — subconjunto

As páginas consultadas indicam as licenças e MSRV abaixo. MSRV é o declarado pelo crate; a validação real de build permanece a CI Windows da Capri.

| Pacote/versão | Metadados encontrados | Observação |
|---|---|---|
| `windows-capture 2.1.0` | MIT | Release recente; fonte principal do caminho WGC |
| `parking_lot 0.13.0`, `parking_lot_core 0.10.0` | MIT OR Apache-2.0; MSRV 1.95 | Compatível com Rust 1.100.1 |
| `crossbeam-deque 0.8.8` | MIT OR Apache-2.0; MSRV 1.61 | Compatível com toolchain da Capri |
| `rayon 1.12.0` | MIT OR Apache-2.0; MSRV 1.80 | Compatível com toolchain da Capri |
| `proc-macro2 1.0.113`, `quote 1.0.47` | MIT OR Apache-2.0; MSRV 1.71 | Compatível com toolchain da Capri |
| `either 1.19.0` | MIT OR Apache-2.0; MSRV 1.63 | Compatível com toolchain da Capri |
| `libc 0.2.192` | MIT OR Apache-2.0; MSRV 1.65 | Compatível com toolchain da Capri |
| `bitflags 2.13.4` | MIT OR Apache-2.0; MSRV 1.56 | Compatível com toolchain da Capri |
| `redox_syscall 0.9.5` | MIT | Dependência de plataforma, não caminho Windows primário |
| `unicode-ident 1.0.27` | (MIT OR Apache-2.0) AND Unicode-3.0 | Requer preservar também o aviso/licença Unicode |
| Windows projection: `windows-core`, `windows-collections`, `windows-future`, `windows-result`, `windows-interface`, `windows-strings` 0.101.0 | MIT OR Apache-2.0; MSRV 1.85 | Metadados individuais encontrados; projeto upstream microsoft/windows-rs |

**Ainda não verificados por versão exata neste inventário:** `crossbeam-epoch`, `crossbeam-utils`, `lock_api`, `rayon-core`, `scopeguard`, `smallvec 1.16.8`, `syn 2.0.119`, `syn 3.0.15`, `thiserror`, `thiserror-impl`, `windows-implement`, `windows-link` (ambas as versões), `windows-reference`, `windows-threading` e `windows-time`. A pesquisa pública feita para `syn 3.0.15` encontrou páginas para versões 3.0.10/3.0.11, não uma confirmação inequívoca da versão exata do lock gerado; não extrapolar seus metadados para 3.0.15.

## Advisories RustSec encontrados e comparação com o lock

| Advisory | Pacote e problema | Versão resolvida | Intervalo corrigido | Resultado desta comparação |
|---|---|---:|---|---|
| RUSTSEC-2026-0204 | `crossbeam-epoch`: dereference inválido em `fmt::Pointer` de `Atomic`/`Shared` | 0.9.21 | `>=0.9.20` | Acima da versão corrigida |
| RUSTSEC-2021-0093 | `crossbeam-deque`: data race que podia duplicar tarefas e levar a double-free/leak | 0.8.8 | `>=0.8.1` | Acima da versão corrigida |
| RUSTSEC-2022-0041 | `crossbeam-utils`: desalinhamento/data race de `AtomicCell<64>` em alguns targets 32-bit | 0.8.23 | `>=0.8.7` | Acima da versão corrigida |
| RUSTSEC-2020-0070 | `lock_api`: bounds `Send`/`Sync` incorretos em guards específicos | 0.5.0 | `>=0.4.2` | Acima da versão corrigida |

Essas quatro comparações são positivas: as versões do grafo gerado estão no intervalo corrigido indicado pelos advisories. Isso **não equivale** a uma execução completa de `cargo audit`, nem prova ausência de advisories em todos os 34 pacotes. O inventário deve ser refeito contra o lockfile versionado e auditado por ferramenta.

## Lacunas que mantêm R9 aberto

1. Obter e versionar o `Cargo.lock` autêntico gerado por Cargo; validar o mesmo arquivo com `--locked` sem regeneração temporária no workflow (R7).
2. Verificar `license`, `license-file`, origem, repositório, maintainer/proveniência e MSRV para todos os 34 pacotes na versão exata; preservar os arquivos LICENSE/NOTICE exigidos e confirmar a licença Unicode de `unicode-ident`.
3. Executar `cargo audit` contra o lock exato e registrar a saída/versão da ferramenta e data do snapshot RustSec. A documentação de cargo-audit permite apontar o arquivo por `--file`; não usar uma execução que gere silenciosamente outro lock como evidência deste grafo.
4. Executar `cargo deny` (ou ferramenta equivalente aprovada) para política de licenças/fontes/duplicidades e gerar SBOM CycloneDX ou SPDX do grafo exato.
5. Rever manutenção, origem e superfície nativa da dependência `windows-capture`, incluindo o comportamento de resize do FramePool já registrado separadamente em R11/CR-0001.

## Conclusão

**M0013-R9 permanece OPEN — auditoria parcial, sem SBOM e sem execução completa de cargo-audit/cargo-deny.** Os quatro advisories acima têm versões corrigidas no lock gerado; nenhum risco deve ser reclassificado como mitigado globalmente até que as lacunas desta seção sejam fechadas.

## Referências consultadas

- [windows-capture 2.1.0](https://crates.io/crates/windows-capture/2.1.0)
- [parking_lot 0.13.0](https://crates.io/crates/parking_lot/0.13.0) e [parking_lot_core 0.10.0](https://crates.io/crates/parking_lot_core/0.10.0)
- [crossbeam-deque 0.8.8](https://crates.io/crates/crossbeam-deque/0.8.8), [rayon 1.12.0](https://crates.io/crates/rayon/1.12.0), [proc-macro2 1.0.113](https://crates.io/crates/proc-macro2/1.0.113), [quote 1.0.47](https://crates.io/crates/quote/1.0.47), [either 1.19.0](https://crates.io/crates/either/1.19.0), [libc 0.2.192](https://crates.io/crates/libc/0.2.192), [bitflags 2.13.4](https://crates.io/crates/bitflags/2.13.4), [redox_syscall 0.9.5](https://docs.rs/crate/redox_syscall/0.9.5/source/Cargo.toml.orig), [unicode-ident 1.0.27](https://crates.io/crates/unicode-ident/1.0.27)
- Windows projection: [windows-core 0.101.0](https://crates.io/crates/windows-core/0.101.0), [windows-collections 0.101.0](https://crates.io/crates/windows-collections/0.101.0), [windows-future 0.101.0](https://crates.io/crates/windows-future/0.101.0), [windows-result 0.101.0](https://crates.io/crates/windows-result/0.101.0), [windows-interface 0.101.0](https://crates.io/crates/windows-interface/0.101.0), [windows-strings 0.101.0](https://crates.io/crates/windows-strings/0.101.0)
- [RUSTSEC-2026-0204](https://rustsec.org/advisories/RUSTSEC-2026-0204.html), [RUSTSEC-2021-0093](https://rustsec.org/advisories/RUSTSEC-2021-0093.html), [RUSTSEC-2022-0041](https://rustsec.org/advisories/RUSTSEC-2022-0041.html), [RUSTSEC-2020-0070](https://rustsec.org/advisories/RUSTSEC-2020-0070.html)
- [RustSec advisory database](https://rustsec.org/) e [cargo-audit instructions](https://github.com/rustsec/rustsec/blob/main/cargo-audit/README.md)
