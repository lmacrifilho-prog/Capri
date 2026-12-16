# PROMPT DE CONTINUIDADE — CAPRI / M0006

Repo: https://github.com/macrifilho13-netizen/Capri  
Main base: `8727a235b442af404482c375938dcc27c04ea7e0`  
Branch: `mission/M0006-shell-navigation-visual-structure`  
HEAD candidato observado: `24ec39b5d77101a2f23bc4890a6b428714439247`  
PR #11: https://github.com/macrifilho13-netizen/Capri/pull/11 (OPEN/Draft).  
PR #10: https://github.com/macrifilho13-netizen/Capri/pull/10 (OPEN/Draft; branch concorrente a encerrar depois do merge da #11).  
ACs: 0/6 PASS; 6 NOT_VERIFIED.  
Working tree local: NOT_VERIFIED.

## Contexto

A autorização explícita do usuário para consolidar #10/#11, mesclar a PR única após 6/6 AC PASS e encerrar a PR substituída sem merge foi concedida em 2026-12-16. Não pedir autorização novamente. Não mesclar enquanto qualquer AC estiver NOT_VERIFIED ou houver CI/artefato pendente.

A branch #11 foi escolhida como candidata final porque agrega testes por AC, fronteiras arquiteturais, workflow Windows e evidência; o código visual de oito rotas e o documento de navegação da #10 foram incorporados.

## Primeira tarefa

1. Consultar os runs #139 e #140 para o HEAD `24ec39b5d77101a2f23bc4890a6b428714439247` e verificar o estado real de cada job.
2. Abrir logs completos; confirmar rustfmt, Clippy, architecture boundary script, testes GPUI, build Release, lifecycle e execução GUI Windows 11.
3. Corrigir falhas reais na branch, sem contornar gates. Depois de cada alteração de código, reexecutar CI no novo HEAD.
4. Baixar o artefato do run de pull_request; inspecionar cada PNG e o arquivo `metrics.txt`. Confirmar bounds inicial/pequeno/grande, DPI e capturas focus/selected. Não marcar AC05 PASS sem inspeção visual.
5. Revisar semântica AccessKit: rota atual no nome acessível “página atual”; não aplicar aria-selected a Role Button. Verificar role, labels e shortcut no dump.
6. Validar os seis ACs individualmente e anexar evidência ao mesmo commit.
7. Revisar diff completo, changelog/estado e riscos. Se 6/6 PASS, tornar PR #11 Ready, mesclar na main, confirmar CI pós-merge e fechar PR #10 sem merge.
8. Atualizar o estado persistente após a integração.

## Escopo

Executar somente M0006. Não iniciar M0007 nem implementar serviços de providers, conversas, ferramentas, Skills, agentes, Browser/MCP, Computer Use ou painel operacional. Preservar Domain/Application sem GPUI, sem I/O no render path e sem policy em presentation.

Rust 1.100.1, GPUI/gpui_platform 0.3.0 fixados; Cargo.lock obrigatório. Windows 11 ARM64 com aplicação x64 emulada não comprova hardware x64 nativo. Windows 10 22H2 não foi exercitado. Mensagens Win32 ao HWND não são equivalentes a teclado físico nem a teste completo com leitor de tela.

## Critério terminal

Concluir somente com 6/6 AC PASS e evidência reproduzível no HEAD final: CI verde, fronteiras arquiteturais, navegação e ativação, renderização de estados, imagens reais inspecionadas, resize/DPI/bounds e tokens/documentação consistentes. Caso contrário, manter IN_PROGRESS/BLOCKED e registrar o próximo passo concreto.
