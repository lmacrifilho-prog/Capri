# M0009 — Abertura e primeira entrega de contratos

**Data:** 2026-12-22  
**Estado:** IN_PROGRESS — evidência de abertura; não promove critérios de aceitação.

## Estado do repositório

- Repositório: lmacrifilho-prog/Capri.
- Branch de missão: mission/M0009-controlled-tool-execution.
- Base inicial: 33010bb3da264a47e8fe7f4fe561cd3f95c86992, HEAD documental da branch M0008.
- PR #7: aberta, Draft, não mesclada.
- main: 4940282a88f95b113654cf379df26d96cdd484f2; nenhuma alteração feita nela.
- CI #50460977467: os dois jobs (Windows 11 GUI e Windows x64 MSVC) concluíram success.

## Dependências

M0003 e M0008 foram verificadas como concluídas por evidências existentes. M0008 possui 7/7 AC PASS; a CI documental #50460977467 validou o commit 33010bb3da264a47e8fe7f4fe561cd3f95c86992.

## Inspeção arquitetural inicial

- Workspace modular com capri-domain, capri-application, capri-infrastructure e capri-desktop.
- Domain permanece sem dependência de UI, rede ou sistema operacional.
- Application contém use cases e ports; Infrastructure contém adapters concretos.
- Antes desta missão não havia módulo de ferramentas no Domain/Application.
- SECURITY_RULES.md exige deny-by-default, policy autoritativa no backend, approval para Sensitive/Destructive, schemas/limites e audit sanitizada.
- HUMAN_APPROVALS.md mantém ações destrutivas, externas e privilegiadas sujeitas a confirmação específica.

## Primeira implementação

Criado crates/capri-domain/src/tools.rs e exportado por crates/capri-domain/src/lib.rs.

O contrato inicial contém:
- identificador canônico de ferramenta;
- versão semântica explícita;
- classificação de risco e permissões declaradas;
- origem da ferramenta;
- valores de entrada/saída tipados;
- schema recursivo restrito, com required fields, tipos, limites de string/array, intervalos numéricos e política de propriedades adicionais;
- manifesto com timeout, limites de payload e suporte declarado a cancelamento;
- validações para impedir manifesto ReadOnly com permissões de mutação e manifesto sensível sem permissões explícitas;
- testes unitários de identificadores, schemas inválidos, required fields, tipos, profundidade, limites e manifestos inconsistentes.

## Validação e limites

- Código foi escrito na branch de missão via GitHub Contents API.
- Não foi executado localmente cargo fmt, cargo test, cargo clippy ou build; o workspace local não está disponível nesta sessão.
- A CI do novo commit ainda precisa ser consultada. Até existir resultado observado, os testes adicionados são NOT_VERIFIED.
- Nenhum executor, dispatcher, approval ledger, policy runtime, audit persistence ou integração GPUI foi implementado nesta primeira etapa.
- AC-M0009-01..07 permanecem NOT_VERIFIED. Esta entrega de contratos não equivale ao cumprimento de qualquer AC completo.

## Próximos passos

1. Confirmar CI disparada pela primeira entrega e corrigir falhas de compilação/formatação.
2. Implementar registry determinístico e dispatcher na Application.
3. Introduzir autorização deny-by-default e approval vinculada a uma invocation imutável, com consumo único e expiração.
4. Cobrir backend recheck, replay, approval expirado, parâmetros/alvo divergentes e chamadas concorrentes.
5. Só então implementar adapters de demonstração não destrutivos, limites de execução, cancelamento/outcome unknown e audit sanitizada.


## CI inicial e correção

- Run #51138211275 executou o commit `8936ab9976008bd66026f6604b1b9b990d948d0c` no Windows x64 MSVC. O job falhou em `cargo fmt --all -- --check` por diferenças de formatação em `tools.rs`; a execução parou antes de Clippy, testes do workspace e build da Capri. O job Windows 11 foi skipped porque a execução foi push, não pull_request.
- Correção aplicada em `tools.rs` no commit `2ede38bc9c016a952279f06338df6995eca39f46`, seguindo o diff de Rustfmt observado nos logs.
- Ainda não há CI observada para o commit corrigido `2ede38b...`; formatação, compilação e testes continuam NOT_VERIFIED.
- A falha foi de formatação, não há evidência ainda sobre compilação ou comportamento dos novos testes.

- Run #51138458205 verificou o commit `2ede38bc9c016a952279f06338df6995eca39f46` e ainda falhou somente em `cargo fmt --check`, apontando diferenças adicionais em ToolVersion, variantes ToolSchema, ramo String e argumentos de teste. Correções adicionais aplicadas no commit `2933cfb0a42bd33ebba21e72572d78d9c3a8107d`. Nova CI para esse commit ainda não observada; não declarar fmt/test/build PASS.
