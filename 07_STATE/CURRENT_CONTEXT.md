# Contexto atual da Capri — M0006

**Atualizado:** 2026-12-16 (America/Sao_Paulo)  
**Main base:** `8727a235b442af404482c375938dcc27c04ea7e0`  
**Branch:** `mission/M0006-shell-navigation-visual-structure`  
**PR #11:** OPEN/Draft, candidata definitiva. **PR #10:** OPEN/Draft, substituída.  
**M0006:** 6/6 AC PASS com evidência versionada. Consulte o HEAD ativo diretamente na PR #11.

## CI e evidências
- Run #157: https://github.com/macrifilho13-netizen/Capri/actions/runs/49830124298 — SUCCESS nos dois jobs, no HEAD `d1023654b46523f9b865a6da11a110ec9a4814b5`.
- Run #154: https://github.com/macrifilho13-netizen/Capri/actions/runs/49822717531 — SUCCESS nos dois jobs e smoke gráfico completo; artefato `capri-windows11-desktop-49822717531`.
- Cinco PNGs e arquivo `metrics.txt` baixados e inspecionados.
- Bounds: 1040×759 inicial, 811×592 menor, 1019×744 maior; DPI 96→96.
- Captura de foco: foco visual em Painel operacional; captura selecionada: Painel operacional ativa após Enter.
- Métricas registram `ForegroundActivationGranted=False`; smoke envia mensagens Win32 ao HWND, não teclado físico.
- AC-01/04/05 referenciam as capturas do run #154. AC-02/03/06 foram cobertos pela mesma suíte de CI, incluindo testes de arquitetura, estados e tokens.

## Limitações e riscos residuais
Runner gráfico Windows 11 Enterprise ARM64 com binário x64 emulado; Windows x64 nativo e Windows 10 22H2 não comprovados. DPI físico 96 apenas; escala 1,5× simulada. Mensagens Win32 não equivalem a teclado físico ou auditoria de leitor de tela.

## Gate final
O diff consolidado foi revisado. Um commit documental corrige referências antigas de HEAD/estado e descrições de evidência pendente; A validação de CI do HEAD atual deve ser conferida na aba Checks da PR #11, sempre comparando o SHA do run com o SHA atual da branch antes de qualquer merge. Após a integração, confirmar CI pós-merge e encerrar #10 sem merge. Não iniciar M0007 antes de concluir M0006.
