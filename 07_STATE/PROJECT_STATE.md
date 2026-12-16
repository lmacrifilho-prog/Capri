# Estado persistente do projeto Capri

**Atualizado:** 2026-12-16  
**Fase:** P02 — Shell e navegação.  
**Main base:** `8727a235b442af404482c375938dcc27c04ea7e0`.  
**M0005:** DONE — 6/6 PASS, PR #9 integrada.  
**M0006:** IN_PROGRESS — 0/6 PASS, 6 NOT_VERIFIED.  
**Branch:** `mission/M0006-shell-navigation-visual-structure`.  
**HEAD candidato:** `24ec39b5d77101a2f23bc4890a6b428714439247`.  
**PR #11:** OPEN/Draft, candidata final após consolidação.  
**PR #10:** OPEN/Draft, concorrente não integrada.

## Estado técnico

| Área | Estado atual |
|---|---|
| Workspace | Domain, Application, Infrastructure e Desktop |
| GPUI | 0.3.0 fixado; Rust 1.100.1; Cargo.lock versionado |
| Apresentação | Shell com oito rotas e quatro grupos |
| Acessibilidade | Landmarks, roles, labels, FocusHandles e atalhos |
| Teclado | Tab/Shift+Tab e ação Enter/Espaço; testes aguardando CI |
| Estados | Empty/Loading/Error; teste de renderização adicionado |
| Janela | Inicial 1200×800; mínimo 760×520 |
| Reflow | Teste GPUI em mínimo, grande e escala simulada 1,5× |
| Arquitetura | Script de fronteiras, cargo tree e forbid unsafe_code |
| Contraste | Teste de pares WCAG e cálculo documental; inspeção visual pendente |
| Smoke Windows | Capturas inicial, dois resizes, foco e seleção configuradas |
| Screenshot | Aguardando artefato do run #140 e inspeção |
| Windows 10 22H2 | Não executado |
| Windows x64 nativo | Não comprovado; runner gráfico é ARM64 com app x64 emulado |

## CI e histórico

- Run #130: falhou em dois testes GPUI no código anterior; motivou correção da ativação e da verificação da árvore.
- Runs #132–#138: falhas/cancelamentos intermediários de formatação ou substituição de HEAD.
- HEAD candidato atual: `24ec39b5d77101a2f23bc4890a6b428714439247`.
- Run #139 (push): https://github.com/macrifilho13-netizen/Capri/actions/runs/49802662894.
- Run #140 (pull_request, inclui job Windows 11): https://github.com/macrifilho13-netizen/Capri/actions/runs/49802677238.
- Último estado observado: os dois workflows ainda estavam em execução; nenhuma aprovação final atribuída.

## Integração prevista

Após 6/6 AC PASS, tornar PR #11 pronta, verificar o diff contra main, mesclar por merge commit, validar o CI pós-merge e encerrar PR #10 sem merge, conforme autorização do usuário.
