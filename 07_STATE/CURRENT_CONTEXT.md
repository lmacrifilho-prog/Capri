# Contexto atual da Capri — M0006 em andamento

**Atualizado:** 2026-12-16 (America/Sao_Paulo)  
**Main base:** `8727a235b442af404482c375938dcc27c04ea7e0`.  
**Missão ativa:** M0006 — Shell, navegação e estrutura visual.  
**Branch de consolidação:** `mission/M0006-shell-navigation-visual-structure`.  
**HEAD candidato:** `24ec39b5d77101a2f23bc4890a6b428714439247`.  
**PR definitiva proposta:** #11 OPEN/Draft.  
**PR concorrente:** #10 OPEN/Draft, não mesclada.  
**Estado:** 0/6 AC PASS; 6 NOT_VERIFIED.

## Consolidação efetuada

A branch #11 recebeu a implementação visual completa de oito áreas e navegação agrupada da #10, mantendo testes de estados, AccessKit, reflow, validação arquitetural e workflow Windows da #11. As duas PRs divergentes não serão integradas em sequência.

## Implementação presente

- Oito rotas: Visão geral, Conversas, Provedores, Ferramentas, Skills, Agentes, Computer Use e Painel operacional.
- Quatro grupos: Workspace, Integrações, Capacidades e Sistema.
- Roles/labels para aplicação, navegação, conteúdo e contexto.
- FocusHandles, Tab/Shift+Tab e ação explícita Enter/Espaço.
- Estados Empty/Loading/Error, com teste de renderização GPUI adicionado.
- Janela inicial 1200×800 e mínimo 760×520.
- Teste GPUI de reflow em janela mínima, grande e escala 1,5×.
- Script de smoke nativo expandido para capturas de resize, foco e seleção, métricas DPI/bounds e fechamento da janela.
- Tokens visuais e teste automatizado de contraste.

## CI do HEAD candidato

- Run #139 push: https://github.com/macrifilho13-netizen/Capri/actions/runs/49802662894 — em andamento na última consulta.
- Run #140 pull_request: https://github.com/macrifilho13-netizen/Capri/actions/runs/49802677238 — em andamento na última consulta.
- O job Windows 11 do #140 havia passado setup, checkout, Rust e configuração do cross-linker; etapa de build/teste ainda em andamento.
- Nenhum resultado final, screenshot ou artefato foi confirmado nesta atualização.

## Próximos passos obrigatórios

1. Obter conclusão do run #140 e do job Windows x64.
2. Corrigir falhas reais e executar novamente no HEAD definitivo.
3. Revisar semântica AccessKit: o item ativo anuncia “página atual”; não usar aria-selected em Role Button.
4. Baixar e inspecionar capturas e métricas reais do runner; registrar dimensões, DPI e limitações.
5. Atualizar cada AC individualmente com evidência do mesmo HEAD.
6. Com 6/6 PASS, tornar PR #11 Ready, mesclar em main, verificar CI pós-merge e fechar #10 sem merge.

M0006 permanece a única missão ativa. Não iniciar M0007 ou backend futuro.
