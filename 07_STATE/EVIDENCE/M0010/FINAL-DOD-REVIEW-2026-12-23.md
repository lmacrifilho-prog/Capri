# Revisão final do Definition of Done — M0010

**Data:** 2026-12-23 (America/Sao_Paulo)  
**Repo:** https://github.com/lmacrifilho-prog/Capri  
**Branch:** mission/M0010-skill-system  
**Código submetido à revalidação:** e133c7bf1853bab805dcabf31c56480f75b2e7e2  
**PR:** #9, aberta/Draft/não mesclada.  
**Resultado:** **IN_REVIEW — validação integrada pendente; não marcar DONE.**

## Checklist

| Área | Resultado | Evidência / limitação |
|---|---|---|
| Requisitos e arquitetura | PASS histórico | Camadas Domain/Application/Infrastructure/GPUI e Policy Engine central; ACs 01–07 têm evidências anteriores. |
| Importação e persistência B-009 | PASS histórico | PR #713 2/2 no commit a5834c3; importação diretório real → reader → SQLite → reopen → ImportedInactive; executor zero. |
| Interação e revisão visual | PASS histórico | PR #716 2/2 para clique/viewport; PR #730 2/2 e artefato #17692207633 inspecionado (1044×788, painel e botões completos). |
| Hardening M0010-R7/B-010 | IMPLEMENTADO; CI PENDENTE | Handles relativos, no-follow, validação do handle e leitura pelo mesmo handle; regressões Unix/Windows e limite de enumeração. |
| CI do código atual | PENDENTE | PR #752 no SHA 4f0ab falhou apenas no fixture de criação da junction Windows; PR #759 no SHA e133c7b é a revalidação. |
| Formatação, lint, build e lockfile | REVALIDAÇÃO PENDENTE | Clippy drop_non_drop corrigido; PR #759 ainda precisa concluir fmt/Clippy/testes/build nos dois ambientes. |
| Diff/PR/revisões formais | PARCIAL | Revisão de patches efetuada; PR #9 segue Draft; não há review formal nem thread inline registrada nesta revisão. |
| Dependências/licenças | PASS COM LIMITAÇÃO | fs_at e rustix são dependências por plataforma; PR #759 valida --locked. cargo audit/SBOM não executados. |
| Riscos conhecidos | BLOQUEADO ATÉ CI | B-010 aguarda PR #759 2/2 e inspeção do artefato; R-011/B-011 depende de decisão humana sobre visibilidade. |

## M0010-R7 / B-010 — TOCTOU e reparse points

O leitor percorre a árvore por handles de diretório, abre entradas relativamente ao handle com no-follow (NOFOLLOW no Unix e follow(false) via fs_at no Windows), valida o tipo/atributos do handle aberto e lê do mesmo handle.

Regressões cobrem:
- conteúdo do handle aberto permanece o original após troca do nome;
- corrida de substituição por symlink apontando para fora da raiz (Unix);
- symlink de arquivo/diretório e FIFO não bloqueante (Unix);
- symlink de arquivo, junction interna e junction na raiz (Windows).

Hardening adicional limita a própria enumeração: read_names recebe o máximo restante e interrompe antes de acumular entradas além de MAX_IMPORT_ENTRIES. O teste reader_bounds_directory_enumeration_before_collecting_all_entries passou no Windows 11 durante a CI #752.

### Resultado da CI #752

No run PR #752 / 51418597310, o Windows 11 executou os testes Application (78), Desktop/GPUI (28), startup (2), Domain (30) e 66 testes de Infrastructure com sucesso. A regressão de enumeração limitada passou. A única falha foi reader_rejects_windows_reparse_points ao criar o fixture de junction via cmd /C mklink; o erro foi de sintaxe do comando. A captura foi pulada; nenhum artefato visual foi produzido. O job x64 foi cancelado antes de concluir, portanto o run não é PASS.

O fixture foi corrigido no commit e133c7bf1853bab805dcabf31c56480f75b2e7e2: criação via PowerShell New-Item -ItemType Junction com caminhos transmitidos por variáveis de ambiente e diagnóstico de stdout/stderr.

**Estado:** mitigação de código implementada; **CI PR #759 / run 51419525858 pendente**. Não promover B-010 para PASS final até 2/2 SUCCESS, análise dos logs e inspeção do artefato Windows 11.

## Divergência de privacidade do repositório

A API GitHub retornou private=false, visibility=public para Capri, enquanto DEC-004/playbook registram repositório privado. Nenhuma alteração de visibilidade foi feita. **R-011/B-011 continua decisão humana pendente**.

## Governança

- Main observada: 4940282a88f95b113654cf379df26d96cdd484f2; sem alterações.
- CI PR #759: [run 51419525858](https://github.com/lmacrifilho-prog/Capri/actions/runs/51419525858), Windows x64 + Windows 11.
- CI push #758: [run 51419507624](https://github.com/lmacrifilho-prog/Capri/actions/runs/51419507624), x64-only; não substitui PR.
- PR #9 Draft/aberta/sem merge; B-008 GATED; M0011 não iniciada.
- cargo audit/SBOM e review formal não foram executados/concluídos nesta revisão.

**Decisão:** manter M0010 **IN_REVIEW** até PR #759 2/2, inspeção da captura e reconciliação final dos critérios. B-011 exige decisão explícita sobre a visibilidade do repositório.
