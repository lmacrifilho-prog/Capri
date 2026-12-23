# Contexto atual da Capri

Atualizado em 2026-12-23 (America/Sao_Paulo). Repositório: https://github.com/lmacrifilho-prog/Capri

## Snapshot operacional
- Missão ativa: M0010 — Sistema de Skills; estado IN_REVIEW, não DONE.
- Branch de trabalho: mission/M0010-skill-system.
- Último commit de código desta rodada: e133c7bf1853bab805dcabf31c56480f75b2e7e2.
- Main observada: 4940282a88f95b113654cf379df26d96cdd484f2; não alterada.
- PR #9 está aberta, Draft e sem merge; base mission/M0009-controlled-tool-execution. Não alterar main nem mesclar.
- Outros agentes podem atuar em paralelo: antes de editar qualquer arquivo, refazer fetch e usar o blob SHA atual; não sobrescrever alterações concorrentes.

## Correções técnicas executadas
- M0010-R7/B-010: leitor de pacotes convertido para traversal por handles de diretório, abertura relativa ao handle, sem seguir symlinks/reparse points, validação do handle efetivamente aberto e leitura limitada pelo mesmo handle.
- Regressões cobrem substituição por nome após abertura, corrida de symlink fora da raiz em Unix, symlinks/FIFO em Unix e symlink/junction em Windows.
- Novo hardening: read_names aplica o limite de entradas durante a enumeração antes de acumular a lista; reader_bounds_directory_enumeration_before_collecting_all_entries cobre diretório acima do limite.
- Corrigido Clippy drop_non_drop removendo drop(limited); o empréstimo termina por NLL.
- CI #752 encontrou falha apenas no fixture que cria a junction Windows: cmd /C mklink recebeu quoting inválido. A correção no commit e133c7b usa PowerShell New-Item -ItemType Junction com os caminhos em variáveis de ambiente e exibe stdout/stderr se falhar.

## CI vigente
- **PR #759 / run 51419525858** no código e133c7bf1853bab805dcabf31c56480f75b2e7e2: validação Windows x64 e Windows 11; na última consulta o run estava pending e ainda sem jobs/artifacts retornados.
- **Push #758 / run 51419507624** no mesmo código: x64 em execução; Windows 11 é ignorado no evento push. Não substitui PR #759.
- PR #752 / run 51418597310: Windows 11 falhou no fixture de junction; os 66 outros testes de Infrastructure passaram, inclusive a regressão de limite de enumeração. A captura foi pulada e não existe artefato.
- PR #748 / run 51417961073 foi cancelada por atualização posterior e não conta como validação.
- Erro Clippy drop_non_drop da CI #746 foi corrigido antes das execuções atuais.

## Gates e bloqueios
- AC-M0010-01..07 e B-009 têm evidências históricas PASS (PR #713/#716/#730); revalidar a combinação atual na PR #759 antes de encerrar a missão.
- B-010: mitigação implementada; validação CI pendente. Não declarar PASS final antes de 2/2 SUCCESS.
- M0010-R2: visual gate PASS histórico na PR #12 / CI #730 / artefato #17692207633 (1044×788); inspecionar a recaptura atual quando publicada.
- M0010-R6: cancelamento é cooperativo, limite registrado como risco residual aceito.
- B-008 permanece GATED; nenhum grant Sensitive/Destructive e nenhuma tool sensível ativa.
- R-011/B-011: GitHub API retornou private=false / visibility=public, enquanto DEC-004/playbook descrevem repositório privado. Não alterar visibilidade sem decisão humana explícita.
- cargo audit e SBOM não foram executados nesta revisão; não registrar como aprovados.

## Política de continuidade
Concluir PR #759, inspecionar logs e captura, corrigir falhas comprovadas e sincronizar evidências/DoD/descrição do PR. Manter PR #9 Draft, não fazer merge, não alterar main, não alterar visibilidade e não iniciar M0011.
