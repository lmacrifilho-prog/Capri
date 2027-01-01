# Evidência M0013 — adapter Windows de observação read-only (revisão estática)

**Data:** 2027-01-01 (America/Sao_Paulo)  
**Repositório:** https://github.com/lmacrifilho-prog/Capri  
**Branch:** `mission/M0013-computer-use-read-only-independent-base`  
**Commit de código inspecionado:** `088af664af0162c779b98f5b041696924f798e24`  
**Base da missão:** `mission/M0009-controlled-tool-execution` (`5284c50a5e525fe2db7d963769384f17390ed964`)  
**Estado:** revisão de código; execução CI ainda pendente; nenhum AC promovido a PASS.

## Alterações observadas

- `crates/capri-infrastructure/src/windows_computer_use.rs` adiciona adapter Windows sob `cfg(windows)`, com `#![forbid(unsafe_code)]`.
- O adapter cria worker dedicado `capri-observe-mta`, inicializa COM como MTA e mantém a fila limitada a uma mensagem.
- A enumeração consulta somente janelas visíveis, coleta HWND/PID/TID e horário de criação do processo, obtém bounds e produz IDs opacos. HWND e registros nativos permanecem privados dentro do worker.
- A revalidação verifica existência do HWND, PID/TID e horário de criação do processo para rejeitar alvo stale/reutilizado.
- Espera da resposta é limitada por deadline e polling de 50 ms. Timeout, fila indisponível ou desconexão deixam a instância indisponível; não há retry automático nem criação de worker substituto.
- O adapter não implementa ainda UI Automation/árvore de acessibilidade nem captura gráfica: `inspect_window` e `capture_window` retornam `Unsupported`. Não há OCR nem ligação à composition root GPUI observada neste incremento.
- O port público da Application oferece somente enumeração, inspeção e captura. Não há métodos de clique, teclado, Invoke, Select ou SetValue neste contrato.
- A dependência Windows `winsafe = "=0.0.29"` está fixada em `Cargo.toml` e `Cargo.lock`; o lock registra checksum `9ef0ffc427f045c0cc9ebffd6f4f91153dcd2a1547b5c3c29ee3f541e16e95c6`. A metadata upstream consultada identifica licença MIT, edição 2024 e Rust mínimo 1.87. Fonte: https://docs.rs/crate/winsafe/0.0.29/source/Cargo.toml.orig e https://docs.rs/winsafe/0.0.29/.
- A arquitetura continua organizada em quatro crates: Domain, Application, Infrastructure e Desktop/GPUI. Não foi observada inclusão de código `unsafe` no adapter revisado.

## Validação observada

- Run Windows CI #1956: https://github.com/lmacrifilho-prog/Capri/actions/runs/53209345943
- Run ID: `53209345943`; HEAD: `088af664af0162c779b98f5b041696924f798e24`; evento: `push`.
- Na última consulta em 2027-01-01 19:29 BRT, o job Windows x64 MSVC / Rust 1.100.1 estava `in_progress`; o step de validação de toolchain/workspace/lifecycle também estava `in_progress`.
- O job Windows 11 GUI estava `skipped` porque o workflow só o executa em `pull_request`. A missão registra que, após o gate x64 SUCCESS, deve ser aberta uma Draft PR para `mission/M0009-controlled-tool-execution`, sem merge, para disparar o job GUI.
- Run #1809 (`52887567191`) no commit anterior `f91727b...` foi cancelado; não é evidência de sucesso.
- Esta sessão não executou `cargo fmt`, `cargo clippy`, `cargo test` nem build em checkout local. Nenhum resultado de CI ainda foi declarado como aprovado.

## Estado dos critérios de aceitação

| Critério | Estado | Justificativa atual |
|---|---|---|
| AC-M0013-01 — OBSERVE não envia input nem altera estado externo | NOT_VERIFIED | Revisão estática do port não substitui teste Windows de ausência de side effect. |
| AC-M0013-02 — alvo/janela identificados por evidência atual | NOT_VERIFIED | Enumeração e revalidação estão implementadas; aguardam CI e teste de integração que exercite HWND/process identity. |
| AC-M0013-03 — falha UIA/captura é explícita | NOT_VERIFIED | UIA e captura ainda retornam Unsupported; falhas reais de UIA/WGC não foram exercitadas. |
| AC-M0013-04 — dados minimizados e sem persistência indevida | NOT_VERIFIED | IDs opacos e handles privados observados; ciclo completo de buffers/captura ainda não existe em runtime. |
| AC-M0013-05 — capability read-only sem API de mutação | NOT_VERIFIED | O port observado só expõe três operações de leitura; falta revisão/teste de toda a fronteira nativa e integração. |
| AC-M0013-06 — testes provam inacessibilidade de mutação | NOT_VERIFIED | Testes do contrato e dois testes de FILETIME existem; a CI atual ainda não terminou e não há teste integrado de ausência de input. |

## Próximo passo autorizado pelo handoff

1. Consultar novamente o run #1956 e seu job Windows x64.
2. Se o job x64 concluir SUCCESS no HEAD exato, abrir uma Draft PR desta branch para `mission/M0009-controlled-tool-execution`, sem merge, para ativar o gate Windows 11 GUI.
3. Inspecionar logs e artefato GUI; só depois atualizar critérios com evidência específica.
4. Se a CI falhar, corrigir apenas a falha observada e preservar todas as restrições read-only/fail-closed.

**Conclusão:** incremento parcial de enumeração de janelas foi observado no código. A missão permanece IN_PROGRESS; 0/6 AC PASS e 6/6 NOT_VERIFIED.
