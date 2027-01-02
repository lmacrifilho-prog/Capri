# Auditoria de dependências — WGC / M0013 — 2027-01-02

## Escopo e baseline

Auditoria comparativa do `Cargo.lock` gerado pelo Cargo em duas execuções independentes:

- PR run #2051 artifact `18466528838`.
- PR run #2053 artifact `18467710810`.
- Ambos os `Cargo.lock` extraídos têm 169.346 bytes e são idênticos byte a byte, SHA-256 `0a877e3117fa0c1281067745d756dd0fc3057b64feeb80ae45a033417829e267`.
- Baseline anterior sem WGC: artefato #2036, SHA-256 `1f8c8e44353e06ecd2c41a4c108aa96f520930acd9a82804be7a69e786635b6c`, 653 pacotes.
- Lock com WGC: 668 pacotes. Diferença exata: **15 pacotes adicionados, zero removidos**.
- Este é um lockfile gerado e testado em CI; ele ainda não foi incorporado à branch funcional. Não editar manualmente.

## 15 pacotes adicionais e checksums

| Pacote | Versão | SHA-256 do pacote (Cargo checksum) |
|---|---:|---|
| `lock_api` | 0.5.0 | `65d91b22da179613dcf4d6ec8349563f52a363f6849e03b00dd0a185ec4a59af` |
| `parking_lot` | 0.13.0 | `a9cf937ca4e1d0b7578784559063422fc39ae7c5a00f02471f2614d5486fd226` |
| `parking_lot_core` | 0.10.0 | `9cfff060068cc18aa7815010fcaf80c68c7fb9e85fc7f5c0f9bf142c21d19826` |
| `redox_syscall` | 0.9.5 | `580c875845b41ecb1564ad1ae4703044cef774145e3d7a94dc2b3fa7c97868fd` |
| `windows-capture` | 2.1.0 | `2914cd22715cda73e261ef136959fe93f9272a41d53d1700a93d91ade8cd3114` |
| `windows-collections` | 0.101.0 | `c988c3f56b2a0cf740d2837950f25c43539ea6c004a5244085ce6749e1c61f29` |
| `windows-core` | 0.101.0 | `27abecb0bac0f1602c4e0d0c885aca58e9a2a25d852135b96e4d0f9daf989aac` |
| `windows-future` | 0.101.0 | `6c1de418ec955682054a08c9a2925719c76af9408397fd89fc7c2418bd3b2551` |
| `windows-implement` | 0.101.0 | `33a7f9008fbe08b219a4d9b2db1ceff71b9ed7f0e02472a3bf2046a2b258f933` |
| `windows-interface` | 0.101.0 | `67d1b654cf5aa8120c8c796fe6c88f0e0407512c341e83ea7bb65b933b596474` |
| `windows-reference` | 0.101.0 | `f0a017bb8eab108f37103deaa4eaad24ce324c30c6f72628a59250be24c87466` |
| `windows-result` | 0.101.0 | `a02baed928b12dbc90e3a37d1504af179d275e13427510f6bcded0607c9251a7` |
| `windows-strings` | 0.101.0 | `3301e29c2a308301e0e84fe4242684b1310864f3e15aba65b4ae41f1a44f7f95` |
| `windows-threading` | 0.101.0 | `4e1e41d72a0564ebe2cbb9487ed918acfc71d541683b84816a424dc3c7939592` |
| `windows-time` | 0.101.0 | `186ef23b1710095987bf5281bd19e3669934d4353946f24cbdcfd0ed4f2deff6` |

## Relações de dependência

O package `windows-capture 2.1.0` depende diretamente no lock de:

- `parking_lot 0.13.0`
- `rayon` (já presente no baseline)
- `thiserror 2.0.32` (versão já adicionada por deriva anterior de resolução; não é pacote novo do WGC em #2053)
- `windows-collections/core/future/reference/time 0.101.0`

A família Microsoft `windows-rs 0.101.0` contém dez crates novos no lock. O source `Cargo.toml` de cada um foi lido no repositório upstream:
https://github.com/microsoft/windows-rs/tree/master/crates/libs

Os dez manifests declaram uniformemente:
- version `0.101.0`
- edition `2024`
- `rust-version = "1.85"`
- `license = "MIT OR Apache-2.0"`

A toolchain Capri fixada em Rust `1.100.1` satisfaz esse MSRV.

O package `parking_lot 0.13.0`, `parking_lot_core 0.10.0` e `lock_api 0.5.0` têm manifestos upstream em https://github.com/Amanieu/parking_lot/tree/master. Eles declaram MIT OR Apache-2.0 e `rust-version = "1.95"`, também compatível com Rust 1.100.1.

`redox_syscall 0.9.5` (MIT) aparece porque `parking_lot_core 0.10.0` declara essa dependência sob `target_os = "redox"`; ela fica no lockfile multiplataforma, mas não é compilada pelo target Windows x64/ARM64 da Capri.

`windows-capture 2.1.0` é o wrapper MIT sobre Windows Graphics Capture; a versão exata e o checksum estão fixados no Cargo.lock. Documentação da versão: https://docs.rs/crate/windows-capture/2.1.0. Upstream: https://github.com/NiiightmareXD/windows-capture. A biblioteca contém internals `unsafe` para D3D/WinRT; mantê-la confinada a Infrastructure e nunca alegar ausência global de unsafe em dependências externas.

## Advisories consultados — estado parcial, não substitui cargo-audit

- Página de segurança do crate `windows-capture`: https://crates.io/crates/windows-capture/security — a página consultada não listava advisories para o crate no momento da revisão.
- `lock_api`: crates.io lista RUSTSEC-2020-0070, relacionado a bounds Send/Sync de guards; as versões afetadas são anteriores a 0.4.2. O lock fixa `lock_api 0.5.0`, fora do intervalo afetado.
- Não foi executado `cargo audit` nem um scanner completo do grafo de dependências nesta sessão. Portanto, este documento não é uma declaração de “zero vulnerabilidades” para os 668 pacotes. Acrescentar `cargo audit`/scanner de advisory à CI é uma ação de governança separada, com política de falha definida, antes de declarar a auditoria de segurança completa.

Fontes consultadas:
- https://crates.io/crates/lock_api/security
- https://crates.io/crates/windows-capture/security
- https://crates.io/crates/parking_lot/0.13.0
- https://crates.io/crates/parking_lot_core
- https://docs.rs/crate/redox_syscall/0.9.5/source/Cargo.toml.orig
- https://github.com/microsoft/windows-rs/tree/master/crates/libs
- https://github.com/Amanieu/parking_lot/tree/master

## Estado e gates

- O lock reproduzível foi observado em duas execuções independentes (#2051 e #2053), mas ainda deve ser revalidado no HEAD atual e incorporado sem edição manual.
- CI #2059 (push) e #2060 (PR) no SHA `74ff4883` ainda estavam em execução na última consulta.
- Só versionar o Cargo.lock autêntico depois de as execuções atuais encerrarem. Depois, retirar bootstrap temporário e validar `--locked`.
- A captura WGC ainda tem riscos técnicos registrados na revisão de implementação: validar `row_pitch × height <= depth_pitch` antes de `as_raw_buffer()`, cancelamento cooperativo na espera e leitura de linhas, e shutdown do thread nativo sem bloquear o worker UIA.
- M0013 permanece `IN_PROGRESS`, 0/6 AC PASS e 6/6 NOT_VERIFIED.
