# PROMPT DE CONTINUIDADE — CAPRI / PREPARAÇÃO FINAL DE M0007

Repo: https://github.com/lmacrifilho-prog/Capri  
Main: 215d5e761eddf0e38ccab12f35755905bec025b1 (não alterar sem aprovação).  
Branch: fix/M0007-connect-error-and-profile-lifecycle.  
HEAD atual: 3a7b05a647b5d0cec593c81d6a3a524e001f186d.  
PR #6: https://github.com/lmacrifilho-prog/Capri/pull/6 (Draft, aberta, não mesclada).  
M0007: 6/6 AC PASS; CI #423 e #425 verdes; missão ainda IN_PROGRESS por decisão pendente sobre M0007-R5.

## Evidências de validação

- CI #423: https://github.com/lmacrifilho-prog/Capri/actions/runs/50291432430 — 2/2 SUCCESS, código funcional c7e78a2e576440c482e3ecfebc5071e87b670ff5.
- CI #425: https://github.com/lmacrifilho-prog/Capri/actions/runs/50293771857 — 2/2 SUCCESS, HEAD final 3a7b05a647b5d0cec593c81d6a3a524e001f186d.
- Cada runner na #425: 33 Application, 18 Desktop/GPUI, 2 Desktop startup, 15 Domain, 34 Infrastructure = 102 testes, todos PASS; Rustfmt, Clippy -D warnings, build release e janela nativa PASS.
- Os testes individuais de AC-02/03 foram identificados nos logs x64 e Win11. Artefato Win11 #425 ID 17225577600; janela fechou com ExitCode 0 também no x64.
- AC-01 a AC-06: PASS. Fichas e matriz persistente atualizadas.
- DEC-014 resolveu B-006: persistência LocalMachine aprovada; isso não liga o SecretStore ao Ollama atual nem habilita provider autenticado.

## Último gate de encerramento — M0007-R5

A view despacha gateway.test_connection no background_executor; portanto o I/O não bloqueia a thread de renderização GPUI. A semântica de cancelamento, porém, ainda é parcial:
- O token é consultado antes de I/O e durante a leitura da resposta (poll aproximado de 100 ms).
- TcpStream::connect_timeout e write_all com set_write_timeout são síncronos. Um pedido de cancelamento não os interrompe no meio; o worker pode permanecer ocupado até a chamada retornar ou o deadline expirar.
- O serviço evita promover sucesso tardio: cancelamento durante o teste resulta em OutcomeUnknown.
- O timeout do perfil aceita 1–600 segundos; assim, a demora máxima de connect/write pode ser longa até o deadline.

Não declarar M0007 DONE antes de uma decisão humana. Há duas rotas:
1. Aceitar formalmente esta limitação para o escopo M0007/1.0, mantendo-a como risco residual documentado e colocando melhoria de cancelamento imediato no backlog; ou
2. Autorizar uma implementação de transporte não bloqueante/cancelável para connect, write e read, com testes Windows e nova CI. A alternativa técnica a avaliar é Mio (já presente transitivamente no lockfile; confirmar versão/features e adicioná-la como dependência direta só após review), com testes de cancelamento de connect/write/read, deadlines, shutdown e recuperação de erro.

Não criar aprovação em nome do usuário. Registrar a decisão apenas depois de confirmação explícita. Se a segunda rota for escolhida, manter M0007 em progresso, implementar e validar antes do fechamento.

## Outros limites residuais documentados

- O teste de LocalMachine usa uma segunda instância do cofre no mesmo contexto de usuário; não faz logoff/login físico ou reboot.
- Não houve smoke com uma instalação real Ollama fornecida pelo usuário.
- Windows 10 22H2 e Windows x64 gráfico nativo não foram testados; GUI foi Windows 11 ARM64 com executável x64, DPI 96.
- Auditoria AC-03 cobre os arquivos do aplicativo e os caminhos implementados, não logs internos de dependências, logs do SO, tools externas de dump ou memória residual após crash.
- Não há export/import/backup de credenciais/crash dump próprio em runtime neste escopo.
- O review de dependências foi manual/focado, não um cargo audit, cargo deny ou SBOM completo; executar auditoria automatizada ampla no gate M0017.

## Tarefas imediatas

1. Ler 01_GOVERNANCE/DEFINITION_OF_DONE.md, HUMAN_APPROVALS.md, RISK_REGISTER.md, a missão M0007, as fichas AC e os relatórios de CI/dependências.
2. Consultar estado atualizado da CI, branch e PR; não assumir HEAD antigo.
3. Perguntar ao usuário qual rota aprova para R5 (aceitar limite ou implementar cancelamento não bloqueante); não confundir esta decisão com autorização de merge.
4. Depois da decisão, atualizar DoD, M0007-R5, Mission Board, Project State, Current Context e PR body.
5. Se a rota 1 for escolhida, marcar o risco como formalmente ACEITO (com quem/data/escopo) e avaliar se todos os itens aplicáveis do DoD ficam atendidos. Se a rota 2 for escolhida, implementar e validar.
6. Preparar PR #6 para revisão humana. Merge continua exigindo autorização separada; não atualizar main automaticamente.
7. Só marcar missão DONE quando o DoD estiver completo, riscos críticos mitigados/aceitos, PR revisada e todos os AC obrigatórios PASS. Não iniciar M0008 antes dos gates da DAG e do fechamento formal de M0007.

## Regra de integridade

Distinguir explicitamente código testado, documentação e HEAD final. Não afirmar smoke Ollama real, Windows 10, logoff/login físico, auditoria completa de dependências ou cancelamento imediato de connect/write sem evidência. Não fazer merge, release ou publicação sem autorização humana específica.
