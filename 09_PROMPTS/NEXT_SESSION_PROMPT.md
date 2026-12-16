# PROMPT DE CONTINUIDADE — CAPRI / M0006

Repo: https://github.com/macrifilho13-netizen/Capri  
Main base: `8727a235b442af404482c375938dcc27c04ea7e0`  
Branch: `mission/M0006-shell-navigation-visual-structure`  
PR #11: https://github.com/macrifilho13-netizen/Capri/pull/11 (OPEN/Draft).  
PR #10: https://github.com/macrifilho13-netizen/Capri/pull/10 (OPEN/Draft; não mesclar).  
M0006: 6/6 AC PASS; aguardando CI verde no HEAD documental mais recente e integração autorizada.

## Evidência concluída
Run #157 SUCCESS nos dois jobs, no HEAD anterior `d1023654b46523f9b865a6da11a110ec9a4814b5`. Run #154 SUCCESS no código e smoke Windows 11. Artefato `capri-windows11-desktop-49822717531` contém cinco PNGs e `metrics.txt`, todos inspecionados. Bounds 1040×759, 811×592 e 1019×744; DPI 96. Capturas mostram shell inicial, resize, foco em Painel operacional e rota ativa após Enter.

## Limites
Runner Windows 11 Enterprise ARM64 com binário x64 emulado. Windows 10 22H2 e hardware x64 nativo não comprovados. DPI físico 96; 1,5× simulado. `ForegroundActivationGranted=False`; smoke usa mensagens Win32 ao HWND, não teclado físico ou auditoria completa com leitor de tela.

## Próximas ações
1. Consultar o último workflow pull_request da PR #11 e confirmar ambos os jobs SUCCESS no SHA exato do HEAD.
2. Revisar o diff completo contra a main `8727a235b442af404482c375938dcc27c04ea7e0` e confirmar 6/6 evidências e limitações.
3. Se CI e revisão estiverem aprovados, converter #11 de Draft para Ready e mesclar usando o SHA esperado.
4. Confirmar CI pós-merge na main; somente então encerrar #10 sem merge.
5. Não iniciar M0007 antes de concluir a integração M0006.

Não afirmar working tree local inspecionada. Não mascarar limitações. Se CI ou revisão falhar, manter a PR aberta e corrigir o problema antes do merge.
