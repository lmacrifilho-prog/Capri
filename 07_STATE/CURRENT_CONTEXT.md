# Contexto atual da Capri

Atualizado em 2026-12-23 (America/Sao_Paulo). Repositório: https://github.com/lmacrifilho-prog/Capri

## Snapshot operacional
- Missão ativa: M0010 — Sistema de Skills; estado IN_REVIEW, não DONE.
- Branch de trabalho: mission/M0010-skill-system.
- Último commit de código desta rodada: 4f0ab5062309caa0a994d63fcf09ed481bc1ff18 (hardening do limite de enumeração Unix/Windows). Um commit anterior removeu o drop(limited) redundante que causava Clippy drop_non_drop.
- Main observada: 4940282a88f95b113654cf379df26d96cdd484f2; não alterada.
- PR #9 está aberta, Draft e sem merge. PR #10/#12 também permanecem Draft; suas evidências históricas foram integradas na branch M0010.
- Outros agentes podem atuar em paralelo: antes de editar qualquer arquivo, refazer fetch e usar o blob SHA atual; não sobrescrever alterações concorrentes.

## Correções técnicas executadas
- M0010-R7/B-010: leitor de pacotes convertido para traversal por handles de diretório, abertura relativa ao handle, sem seguir symlinks/reparse points, validação do handle efetivamente aberto e leitura limitada pelo mesmo handle.
- Regressões cobrem substituição por nome após abertura, corrida de symlink fora da raiz em Unix, symlinks/FIFO em Unix e symlink/junction em Windows.
- Novo hardening: read_names aplica o limite de entradas durante a enumeração antes de acumular a lista; teste reader_bounds_directory_enumeration_before_collecting_all_entries cobre pasta acima do limite.
- Corrigido Clippy drop_non_drop removendo drop(limited); o empréstimo termina por NLL.

## CI vigente
- PR #752 / run 51418597310 no código 4f0ab5062309caa0a994d63fcf09ed481bc1ff18: Windows x64 e Windows 11 Enterprise GUI ainda em execução na última consulta. Sem conclusão e sem artefato disponível.
- Push #751 / run 51418584783 no mesmo código: x64 em execução; job Windows 11 é ignorado no evento push. Não substitui PR #752.
- PR #748 / run 51417961073 foi cancelada por atualização posterior e não conta como validação.
- O erro anterior do Clippy #746 era clippy::drop_non_drop; foi corrigido antes do hardening de enumeração.
- A captura dedicada da revisão teve aprovação visual histórica na PR #12 / CI #730, artefato #17692207633 (1044×788; painel e ações completos). A execução #752 deve produzir nova evidência do estado atual quando concluir.

## Gates e bloqueios
- AC-M0010-01..07 e B-009 têm evidências históricas PASS (PR #713/#716/#730); revalidar a combinação atual no run #752 antes de encerrar a missão.
- B-010: mitigação implementada; validação CI pendente. Não declarar PASS final antes de 2/2 SUCCESS.
- M0010-R2: visual gate PASS histórico pela inspeção do artefato #17692207633; revalidar captura atual se publicada.
- M0010-R6: cancelamento é cooperativo, limite registrado como risco residual aceito.
- B-008 permanece GATED; nenhum grant Sensitive/Destructive e nenhuma tool sensível ativa.
- R-011/B-011: GitHub API retornou private=false / visibility=public, enquanto DEC-004/playbook descrevem repositório privado. Não alterar visibilidade sem decisão humana explícita.
- cargo audit e SBOM não foram executados nesta revisão; não registrar como aprovados.

## Política de continuidade
Concluir a revalidação da CI PR #752, inspecionar logs e captura, corrigir falhas comprovadas e sincronizar evidências/DoD/descrição do PR. Manter PR #9 Draft, não fazer merge, não alterar main, não alterar visibilidade e não iniciar M0011.
