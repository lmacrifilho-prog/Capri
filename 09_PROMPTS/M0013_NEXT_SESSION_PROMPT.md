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
- O SHA `a2ad3e6` habilita a feature `input` para resolver esse defeito e usa `cargo generate-lockfile` + `cargo check --locked`. CI #1988 (push) e #1989 (PR) estavam em execução; consultar o estado final antes de mudar código.
- A feature `input` habilita APIs de teclado/mouse na dependência. O adapter atual não contém chamadas de input e não as reexporta; tratar a superfície extra como risco aberto e investigar patch upstream/local que elimine a feature sem enfraquecer read-only.
- Revisão estática pendente: `get_automation_id()` é chamado antes de `is_password()`; decidir supressão de AutomationId em controles password. Corrigir comentário obsoleto que diz UIA Unsupported.
- `capture_window` continua Unsupported; OCR, composição GPUI e prova em janela real sem side effects ainda ausentes.
- Evidência: `07_STATE/EVIDENCE/M0013/CI-RUN-1986-AND-1989-STATUS-2027-01-01.md`.

## Próximos passos obrigatórios

1. Consultar PR #42 e runs #1988/#1989 no HEAD atual. Examinar logs, checks, testes e artefatos; não usar resultados de runs em SHAs anteriores como evidência do HEAD atual.
2. Se a feature `input` continuar necessária, avaliar solução de dependência controlada/patch para manter teclado/mouse ausentes do build. Não chamar nem reexportar essas APIs. Criar teste/checagem estática para o caminho OBSERVE.
3. Incorporar exatamente o Cargo.lock gerado pelo Cargo e remover o bootstrap temporário; executar CI locked 2/2 no HEAD final.
4. Rever AutomationId em password controls, comentário do adapter, stale HWND, provider failure/null boundary, limites, timeout/cancelamento e runtime UIA real. Planejar captura limitada só após UIA estável.
5. Atualizar evidências por AC e documentos de estado, sempre com SHA/run/target real.

## Restrições

Preservar Rust + GPUI, Domain/Application/Infrastructure/Desktop, `#![forbid(unsafe_code)]`, Policy Engine deny-by-default e fail-closed. Não adicionar foco/clique/teclado/mouse/Invoke/Select/SetValue ao modo OBSERVE; não executar scripts; não ampliar para missões posteriores. Não alterar `main`, não mesclar, não mover PR Draft para Ready e não reabrir missões concluídas. Cargo local não foi executado nesta sessão porque o workspace local não está montado. Não promover AC por mocks, diffs ou CI incompleta.


## Última atualização de execução (2027-01-01)

Antes de qualquer mudança, consulte novamente PR #42 e CI #2001 (`53218800697`) no HEAD `43a7a9b6f1537dd411b2effa025985563953abcf`. Na última consulta, Windows 11 ARM64 estava em teste/build x64 e Windows x64 ainda executava o bootstrap de Cargo.lock; sem conclusão final ou artefato. CI #2000 é evento push e sua etapa GUI é skipped. A correção de código em `a1e68a0` colocou helpers UIA fora do impl do port e passou a omitir AutomationId/Name em password controls. A execução #1988 falhou antes dessa correção por 26 erros de posicionamento/duplicidade no adapter. O workflow #43a7 publica Cargo.lock como artefato e remove Base64 volumoso do log. Obtenha o lockfile autêntico do artefato após a conclusão e versione-o; não edite manualmente. Mantenha feature `input` como risco de segurança aberto, sem promover AC-05/06. Testes locais não foram executados; workspace não montado.
