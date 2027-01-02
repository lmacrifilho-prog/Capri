# Prompt de continuidade — M0013

Trabalhe exclusivamente em https://github.com/lmacrifilho-prog/Capri. Não use `macrifilho13-netizen/Capri` como repositório de trabalho.

## Estado verificado em 2027-01-01

- Missão ativa única: M0013 — Computer Use — inspeção somente leitura; `IN_PROGRESS`, 0/6 AC PASS e 6/6 NOT_VERIFIED.
- `main`: `4940282a88f95b113654cf379df26d96cdd484f2`, inalterada.
- Branch: `mission/M0013-uia-read-only-inspection`. Código HEAD observado pela CI #1989: `a2ad3e611dc80e57732e24240ef2fd39512d88f2`; commit documental `bf7244db80292ae43623307396090ec5a6556db0`.
- PR #42 aberta/Draft, base `mission/M0013-computer-use-read-only-isolated`. PR #38/#39 permanecem Draft; #41 é uma tentativa paralela com CI falha e não deve ser adotada como branch de trabalho.
- M0003, M0004 e M0009 são dependências concluídas; M0012 não é dependência e não deve ser reaberta.

## Código e evidência atuais

- A PR #42 contém worker COM MTA e inspeção UIA limitada com `uiautomation 0.25.1`; objetos COM/UIA não atravessam a fronteira Application.
- CI #1986 falhou 2/2 no SHA `695ffeb`, no primeiro `cargo check`, com `E0432 unresolved import crate::inputs` da dependência. A suíte do workspace, Clippy e captura não foram executados nesse run.
- Errata: `input` não foi habilitada. A integração atual usa `vendor/uiautomation 0.25.2` como subset read-only, sem módulo `inputs`; consultar #2010 e seus jobs antes de continuar.
- A feature upstream `input` permanece desabilitada. O vendor não publica `inputs`; métodos mutáveis/foco/eventos foram compilados fora e a estrutura do vendor usa `#[rustfmt::skip]` para preservar a fonte upstream.
- Revisão estática pendente: `get_automation_id()` é chamado antes de `is_password()`; decidir supressão de AutomationId em controles password. Corrigir comentário obsoleto que diz UIA Unsupported.
- `capture_window` continua Unsupported; OCR, composição GPUI e prova em janela real sem side effects ainda ausentes.
- Evidência: `07_STATE/EVIDENCE/M0013/CI-RUN-1986-AND-1989-STATUS-2027-01-01.md`.

## Próximos passos obrigatórios

1. Consultar PR #42 e runs #1988/#1989 no HEAD atual. Examinar logs, checks, testes e artefatos; não usar resultados de runs em SHAs anteriores como evidência do HEAD atual.
2. Manter o vendor read-only; revisar o novo commit `aa14cb3` e validar CI #2010. Adicionar/validar guard de arquitetura para exigir módulos e métodos mutáveis desativados.
3. Incorporar exatamente o Cargo.lock gerado pelo Cargo e remover o bootstrap temporário; executar CI locked 2/2 no HEAD final.
4. Rever AutomationId em password controls, comentário do adapter, stale HWND, provider failure/null boundary, limites, timeout/cancelamento e runtime UIA real. Planejar captura limitada só após UIA estável.
5. Atualizar evidências por AC e documentos de estado, sempre com SHA/run/target real.

## Restrições

Preservar Rust + GPUI, Domain/Application/Infrastructure/Desktop, `#![forbid(unsafe_code)]`, Policy Engine deny-by-default e fail-closed. Não adicionar foco/clique/teclado/mouse/Invoke/Select/SetValue ao modo OBSERVE; não executar scripts; não ampliar para missões posteriores. Não alterar `main`, não mesclar, não mover PR Draft para Ready e não reabrir missões concluídas. Cargo local não foi executado nesta sessão porque o workspace local não está montado. Não promover AC por mocks, diffs ou CI incompleta.


## Última atualização de execução (2027-01-01)

Antes de qualquer mudança, consulte novamente PR #42 e CI #2001 (`53218800697`) no HEAD `43a7a9b6f1537dd411b2effa025985563953abcf`. Na última consulta, Windows 11 ARM64 estava em teste/build x64 e Windows x64 ainda executava o bootstrap de Cargo.lock; sem conclusão final ou artefato. CI #2000 é evento push e sua etapa GUI é skipped. A correção de código em `a1e68a0` colocou helpers UIA fora do impl do port e passou a omitir AutomationId/Name em password controls. A execução #1988 falhou antes dessa correção por 26 erros de posicionamento/duplicidade no adapter. O workflow #43a7 publica Cargo.lock como artefato e remove Base64 volumoso do log. Obtenha o lockfile autêntico do artefato após a conclusão e versione-o; não edite manualmente. Mantenha feature `input` como risco de segurança aberto, sem promover AC-05/06. Testes locais não foram executados; workspace não montado.


## Errata e estado atual — vendor read-only / CI #2006 a #2010 (2027-01-01)

- A afirmação anterior de que o SHA `a2ad3e6` habilitou a feature `input` é incorreta. A dependência 0.25.1 permaneceu com `default-features = false`; a CI #2001 confirmou o import upstream incondicional `crate::inputs`.
- A implementação atual usa `vendor/uiautomation 0.25.2`, baseada no upstream v0.25.2, path dependency e excluída do workspace root. A feature `input` não existe no manifesto local; `lib.rs` não publica `inputs`, `patterns`, `events`, `clipboards`, `screenshots`, `controls`, `actions`, `processes` ou `dialogs`.
- 27 métodos de input/foco/context menu/event handlers/mutação de pattern/cache estão precedidos por `#[cfg(any())]`. Um guard em `test-architecture-boundaries.ps1` foi preparado para validar essa condição e a ausência dos módulos exportados.
- O vendor contém unsafe interno de COM herdado do upstream; os crates Capri proíbem unsafe no código first-party. A superfície vendorizada permanece isolada e requer revisão contínua.
- CI #2006 / SHA `5f3d5b8`: `cargo check --workspace --all-targets --locked` passou em Windows x64, mas `cargo fmt --all -- --check` falhou incluindo fonte vendorizada; Clippy/testes do workspace e captura GUI não foram alcançados. Toolchain smoke isolado passou 1/1.
- CI #2008 / SHA `09bf32d`: falhou 2/2 no mesmo `cargo fmt --all`, com diffs em `vendor/uiautomation/src/variants.rs`; o job GUI não chegou à captura de screenshot.
- Commit `aa14cb3ff65a9b2775b74bcb0c5f30564636d9a8` adicionou `#[rustfmt::skip]` aos módulos do vendor para preservar o conteúdo upstream. CI #2009 (push, run `53220501018`) e #2010 (PR, run `53220506364`) estavam em andamento nesse SHA; os jobs ainda não haviam concluído.
- Estado permanece `IN_PROGRESS`, 0/6 AC PASS, 6/6 NOT_VERIFIED. Testes Cargo locais não executados; workspace não montado.