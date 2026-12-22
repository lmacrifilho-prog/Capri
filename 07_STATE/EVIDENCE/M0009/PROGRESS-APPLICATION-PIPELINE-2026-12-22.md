# M0009 — Pipeline de aplicação e infraestrutura

**Data:** 2026-12-22  
**Branch:** `mission/M0009-controlled-tool-execution`  
**PR:** #8 — Draft, empilhada sobre `mission/M0008-conversation-context-history`; não mesclada.  
**Estado:** evidência de implementação parcial; não promove ACs.

## Implementação observada

- `crates/capri-domain/src/tools.rs`: identificadores e versões tipados, risco, permissões, origem, valores, schemas e manifesto com limites.
- `crates/capri-application/src/tools.rs`: registry determinístico; policy sem grants implícitos; serviço de solicitação de aprovação; ledger de aprovação com expiração e consumo único; dispatcher com validação de input/output, revalidação de policy, timeout, cancelamento e limite de quatro workers.
- Aprovação é vinculada por igualdade estrutural à invocação exata (tool ID, versão, alvo e parâmetros), e não por digest. Tentativa divergente consome a aprovação, evitando replay.
- Principal da chamada de tool é fixado como `Model` no dispatcher; o chamador/UI não escolhe o principal. A decisão humana é um port separado (`ToolApprovalPort`), não um sinal emitido pelo modelo.
- `crates/capri-application/src/lib.rs`: `ApplicationRuntime::with_tool_dispatcher` injeta o dispatcher e `dispatch_tool` falha fechado se ele não estiver configurado.
- `crates/capri-infrastructure/src/sqlite_tool_audit_sink.rs`: auditoria SQLite versionada com metadados e sem colunas para input, output, alvo, conteúdo ou segredo.
- `crates/capri-infrastructure/src/builtin_tool_executor.rs`: ferramenta `text-metrics`, limitada e read-only; factory cria dispatcher, mas a permissão `ReadConversation` precisa ser concedida explicitamente pelo chamador.
- Testes cobrem schema inválido, tool desconhecida, negação por padrão, aprovação única, parâmetros divergentes, revogação de permissão, output inválido/excessivo, timeout e ausência de dispatcher no runtime.

## CI observada

- Run #51141657561 / CI #542 falhou na compilação do Windows x64:
  - implementação manual de `Debug` em `ToolAuditEvent` conflitou com derive;
  - `AtomicUsize::fetch_update` está obsoleto na toolchain 1.100.1.
- Correções aplicadas no commit `11440f045789ad9f23a90cee67331fb6a5bd74a5`.
- Run #51142862506 / CI #544: `cargo fmt --all -- --check` passou; execução chegou a Clippy, mas foi cancelada por commits subsequentes antes do resultado de Clippy/testes/build.
- Runs #51142922241 (#545) e #51142940964 (#546) foram canceladas por pushes posteriores durante a preparação/validação.
- Não há ainda execução completa concluída para o HEAD da PR #8 (`733a4f252cb101701ed15acc5d6b03e6a1dc14f1`). Não declarar fmt/Clippy/testes/build PASS no HEAD atual.
- O job de GUI Windows 11 ainda não forneceu evidência de execução para M0009.

## Limitações e próximos passos

1. Obter uma execução CI não cancelada para o HEAD atual e corrigir os diagnósticos reais de Clippy/compilação/testes.
2. Implementar o adaptador de aprovação humana conectado ao fluxo de UI; o port existe, mas não há modal/broker desktop operacional.
3. Compor o factory `text_metrics_dispatcher` no bootstrap de infraestrutura/desktop com auditoria persistente e grants explícitos, e exercitar a chamada através do `ApplicationRuntime`.
4. Validar a trilha SQLite em arquivo real, reopen e falhas de persistência; os testes atuais cobrem principalmente SQLite in-memory.
5. Executar CI PR com smoke GUI no Windows 11 e revisar capturas/artefatos.
6. Criar evidência individual e só promover AC após satisfazer integralmente o critério.

## Estado dos ACs

AC-M0009-01..07 permanecem `NOT_VERIFIED`. Implementação parcial não é evidência suficiente de aceitação. `main` permanece inalterada; PR #7 e PR #8 não foram mescladas.
