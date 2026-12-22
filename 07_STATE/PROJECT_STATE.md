# Estado persistente do projeto Capri

**Atualizado:** 2026-12-22 (America/Sao_Paulo)  
**Repositório:** https://github.com/lmacrifilho-prog/Capri  
**Main:** `4940282a88f95b113654cf379df26d96cdd484f2` (inalterada). **Branch ativa:** `mission/M0010-skill-system`.  
**Branch M0008:** `mission/M0008-conversation-context-history`; commit funcional validado `7a8ea66f0666d5a64cf4e0cc8857776fd4d146d0`.  
**PR #7:** Draft e aberta, não mesclada.  
**Working tree local:** `NOT_VERIFIED`.

## Estado das missões

- M0003: DONE.
- M0004: DONE.
- M0005: DONE, 6/6 PASS.
- M0006: DONE, 6/6 PASS.
- M0007: DONE, 6/6 PASS; PR #6 integrada.
- **M0008: DONE na branch, 7/7 AC PASS; CI #50397034238 2/2 SUCCESS.**
- **M0009: DONE na branch**, 7/7 AC PASS; CI #567 2/2 SUCCESS no commit de código `3fb53d902140a59190c96f5c94623e25872fff2a`.

## Fechamento de M0008

- AC-01..07 PASS. Fichas individuais em `07_STATE/EVIDENCE/M0008/`.
- CI #50397034238: https://github.com/lmacrifilho-prog/Capri/actions/runs/50397034238.
- Windows x64 job `155489637026`: 150 testes do workspace, smoke real Ollama (1 pass), fmt, Clippy e release build.
- Windows 11 GUI job `155489637597`: suíte do workspace, build, smoke de janela/resize/focus e captura.
- Artefato GUI: https://github.com/lmacrifilho-prog/Capri/actions/runs/50397034238/artifacts/17272580938.
- DEC-017 resolveu B-002; DEC-018 resolveu B-007.
- Renomeação em `FEATURE-M0008-CONVERSATION-RENAME.md`.
- R2/R3/R4 mitigados com resíduos descritos em `RISK-M0008-R2-R3-R4.md`: usuário não teve sua própria instalação Ollama verificada; orçamento não é tokenizer exato; teste GPUI não é UAT físico com perfil pessoal.
- R5 mitigado com limitações; R6 aceito com risco residual.
- `main` continua em `4940282a88f95b113654cf379df26d96cdd484f2`; PR #7 requer revisão e aprovação humana específica antes de merge.


## Abertura da M0009 — 2026-12-22

- Branch: `mission/M0009-controlled-tool-execution`.
- Base: `33010bb3da264a47e8fe7f4fe561cd3f95c86992`; CI #50460977467 com 2/2 jobs SUCCESS.
- Dependências M0003/M0008 verificadas por evidência. M0008: 7/7 AC PASS.
- PR #7 permanece Draft e sem merge; `main` permanece inalterada. Working tree local continua `NOT_VERIFIED`.
- Inspeção de arquitetura: modular monolith de quatro crates. Criado `capri_domain::tools` com ToolId, ToolVersion, ToolRisk, ToolPermission, ToolOrigin, ToolValue, ToolSchema e ToolManifest; testes adicionados. Runtime de execução ainda ausente.
- CI #51138211275 falhou em `cargo fmt --check` no commit `8936ab9976008bd66026f6604b1b9b990d948d0c`; correções adicionais aplicadas no commit `2933cfb0a42bd33ebba21e72572d78d9c3a8107d`, após a CI #51138458205 ainda apontar diferenças de Rustfmt no commit `2ede38b...`. CI do HEAD atual ainda não observada; Clippy, testes e build não foram alcançados. AC-M0009-01..07: `NOT_VERIFIED`.

## M0009 — estado atualizado em 2026-12-22

- Estado: IN_PROGRESS. Implementação do pipeline presente na branch mission/M0009-controlled-tool-execution.
- Último commit de código: 618f277dc733672e04b84eea8ec855709c0bc732. Commits seguintes adicionam evidências/documentação, sem alterar código.
- HEAD documental ao iniciar esta atualização: 8c04517d7c7d9daf86cf51183b67515ce453a724.
- PR #8: Draft, aberta, head branch M0009, base mission/M0008-conversation-context-history. PR #7 segue Draft. Nenhuma mesclada.
- Main permanece 4940282a88f95b113654cf379df26d96cdd484f2.
- Entrega: contratos Domain; registry/policy/approval ledger/dispatcher em Application; executor text-metrics; audit SQLite; persistência em diretório protegido; dispatcher e audit sink ligados no bootstrap Windows.
- A política no bootstrap permanece vazia. Nenhum grant implícito existe; ferramenta de demonstração não fica habilitada por padrão.
- ToolApprovalPort e testes de aprovação/negação existem. Modal/broker GPUI não está conectado; manter tools sensíveis bloqueadas até existir broker visual e grants explícitos.
- Sete fichas de AC criadas em 07_STATE/EVIDENCE/M0009/; todas NOT_VERIFIED.
- CI #558/#559/#562 identificaram erros de Rustfmt corrigidos até 618f277. CI #564 (run ID 51147020392) última consulta IN_PROGRESS, sem artefato GUI.
- ACs: 0/7 PASS, 0 FAIL, 7 NOT_VERIFIED. Não declarar CI verde enquanto os dois jobs e inspeção da captura não terminarem.
- Working tree local do usuário: NOT_VERIFIED.


## M0009 — encerramento em 2026-12-22

- Estado: **DONE**, 7/7 AC PASS, na branch `mission/M0009-controlled-tool-execution`.
- Commit de código validado: `3fb53d902140a59190c96f5c94623e25872fff2a`; commits seguintes são documentação/evidência.
- CI #567: https://github.com/lmacrifilho-prog/Capri/actions/runs/51148576612 — Windows x64 e Windows 11 Enterprise GUI, 2/2 SUCCESS.
- Os cinco crates reportaram 180 testes aprovados por job, zero falhas. Rustfmt, Clippy, build release, smoke real Ollama e GUI smoke passaram.
- Captura GUI (artefato #17586491309) inspecionada; janela, Provedores, foco, seleção, resize e encerramento limpo verificados. O runner negou foreground activation e o script usou PrintWindow no HWND validado.
- Evidências: `07_STATE/EVIDENCE/M0009/AC-M0009-01.md` a `AC-M0009-07.md`, todas PASS; relatório de CI em `CI-RUN-51148576612-2026-12-22.md`.
- Limitação/gate: broker/modal GPUI não conectado. Bootstrap não concede grants, e tools sensíveis ficam desabilitadas. B-008/M0009-R6 deve ser resolvido antes da primeira tool Sensitive/Destructive.
- PR #8 Draft sobre M0008; PR #7 Draft. Nenhuma mesclada. Main permanece `4940282a88f95b113654cf379df26d96cdd484f2`.
- Working tree local do usuário: `NOT_VERIFIED`.


## M0010 — abertura e implementação inicial (2026-12-22)

- Estado: **IN_PROGRESS**. Dependência M0009 verificada DONE, 7/7 AC PASS, CI #567 2/2 SUCCESS.
- Branch: `mission/M0010-skill-system`; HEAD de código: `85f7eb0eb849f5699d51748d3def81e7b59817c3`.
- PR #9: Draft, aberta e não mesclada, base `mission/M0009-controlled-tool-execution`. Main continua em `4940282a88f95b113654cf379df26d96cdd484f2`.
- Implementação inicial: parser de Skill versionado com hash SHA-256 e allowlist; importação inativa de Markdown; serviço de catálogo; capabilities exatas no registry; revisão de risco/permissões; aprovação fail-closed; dependências devem estar ativas; invocação pelo ToolDispatcher; revogação com cancelamento cooperativo; página Skills no desktop.
- CI push #51162032475 e PR #51162043108 estão IN_PROGRESS no HEAD acima. Tentativa anterior #51160640269 falhou em um teste de validação do pacote sem SKILL.md; correção aplicada em `85f7eb0`. Ver relatório e fichas individuais em `07_STATE/EVIDENCE/M0010/`.
- ACs: 0/7 PASS oficialmente registrados; 7 NOT_VERIFIED até validação final. AC-03 ainda tem lacuna do adapter GPUI de aprovação e file picker.
- Limitações: catálogo somente em memória; importação file picker e UI de aprovação não conectadas; dependências precisam estar previamente ativas; scripts não executam. B-008 mantém a trava para tools Sensitive/Destructive.
- PRs #7 e #8 permanecem Draft e não mescladas; PR #9 também Draft. Nenhum merge ou concessão de grants executado.
