# PROMPT DE CONTINUIDADE — CAPRI / M0010

Repo: https://github.com/lmacrifilho-prog/Capri  
Main: `4940282a88f95b113654cf379df26d96cdd484f2` (inalterada).  
Branch ativa: `mission/M0010-skill-system`.  
Último HEAD de código validado: `9a3ed2e887d7736fc2c02f2b6a84f04a54db1fd7`.  
PR #9: https://github.com/lmacrifilho-prog/Capri/pull/9 — Draft, aberta, base M0009, não mesclada. PRs #7 e #8 também Draft e não mescladas.  
Working tree local do usuário: NOT_VERIFIED.

## Estado
- M0009 DONE, 7/7 AC PASS, CI #567 2/2 SUCCESS.
- M0010 IN_REVIEW; ACs 01-07 aprovados em CI anterior. B-009 implementado na branch; CI #693/#694 no HEAD `2f88a305` pendente.
- CI: https://github.com/lmacrifilho-prog/Capri/actions/runs/51219487550
- Artefato GUI: https://github.com/lmacrifilho-prog/Capri/actions/runs/51219487550/artifacts/17616425367
- Main permanece inalterada. Não fazer merge e não iniciar M0011.

## Evidências aprovadas
- AC-01: import/list não executa conteúdo — teste de injeção manteve executor em zero.
- AC-02: schema/origem/campos/capabilities inválidos falham fechados.
- AC-03: GPUI review mostra ferramenta, versão, risco e permissões antes de Aprovar/Negar; port de aprovação única testado.
- AC-04: policy e secrets são campos rejeitados; invocação passa pelo ToolDispatcher/Policy Engine.
- AC-05: nova versão com capabilities alteradas precisa aprovação independente.
- AC-06: revogação impede novas chamadas e sinaliza cancelamento cooperativo.
- AC-07: testes negativos de injection, path traversal, hash e scripts.
- Fichas oficiais: `07_STATE/EVIDENCE/M0010/AC-M0010-01.md` a `AC-M0010-07.md`.
- Relatório CI: `07_STATE/EVIDENCE/M0010/CI-RUN-51219487550-2026-12-22.md`.

## Limitações residuais
- Testes GPUI de clique em Revisar/Aprovar/Negar adicionados (`skills_activation_review_and_approval_are_reachable_through_real_ui_clicks`, `skills_activation_review_can_be_denied_through_real_ui_clicks`); CI #693/#694 ainda precisa confirmar. Captura gráfica dedicada continua pendente.
- B-009: SQLite + seletor GPUI + leitor restritivo de diretório implementados; validar CI e fluxo integrado antes de fechar.
- Dependências precisam estar previamente ativas.
- Cancelamento cooperativo não equivale a kill forçado.
- B-008 segue GATED; nenhuma tool Sensitive/Destructive/grant ativado.

## Próximas ações

1. Inspecionar a [CI #706](https://github.com/lmacrifilho-prog/Capri/actions/runs/51326520922), head de código `0f7c13755f585d65dd13f91e227ecf9104c88d38`; exigir Windows x64 e Windows 11 GUI 2/2 SUCCESS.
2. Se falhar, baixar logs dos jobs concluídos e corrigir somente causas demonstradas; consolidar as alterações para evitar reexecuções desnecessárias.
3. Se passar, inspecionar o artefato do Windows 11 e promover as evidências de AC-01/03/07 e B-009. Atualizar R2 conforme o comportamento dos testes GPUI e reconhecer que a captura atual não é uma screenshot dedicada da revisão.
4. Finalizar relatório de CI, fichas AC, Board, Project State, Risk Register e Backlog; executar Definition of Done integral.
5. Manter M0010 IN_REVIEW enquanto qualquer AC obrigatório ou item DoD estiver pendente. PR #9 permanece Draft e não mesclada; não iniciar M0011 sem encerramento e autorização.
