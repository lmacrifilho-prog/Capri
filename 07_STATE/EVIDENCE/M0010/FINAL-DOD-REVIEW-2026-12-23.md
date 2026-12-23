# Revisão final do Definition of Done — M0010

**Data:** 2026-12-23 (America/Sao_Paulo)  
**Repo:** https://github.com/lmacrifilho-prog/Capri  
**Branch:** mission/M0010-skill-system  
**Código submetido à revalidação:** 4f0ab5062309caa0a994d63fcf09ed481bc1ff18  
**PR:** #9, aberta/Draft/não mesclada.  
**Resultado:** **IN_REVIEW — validação integrada ainda em andamento; não marcar DONE.**

## Checklist

| Área | Resultado | Evidência / limitação |
|---|---|---|
| Requisitos, comportamento e escopo | PASS histórico | ACs 01–07, importação inativa, manifesto/versionamento, capabilities, revisão humana e revogação têm evidências anteriores. |
| Implementação e arquitetura | PASS COM VALIDAÇÃO PENDENTE | Domain/Application/Infrastructure/GPUI separados; Policy Engine central; aprovação vinculada à revisão. Mitigação B-010 entrou no código atual, ainda sem CI 2/2. |
| Estado, concorrência e permissões | PASS COM LIMITES | Aprovação única e temporária; restart restaura ImportedInactive; revogação bloqueia novas chamadas; cancelamento cooperativo; B-008 GATED. |
| Testes positivos/negativos/limites | REVALIDAÇÃO PENDENTE | PR #713 2/2 validou B-009 no código anterior; PR #716 2/2 validou o limite geométrico; PR #730 2/2 validou a captura dedicada. O código atual inclui abertura por handles e enumeração limitada; PR #752 ainda executa em Windows x64 e Windows 11. |
| Formatação, lint, compilação e lockfile | REVALIDAÇÃO PENDENTE | O erro Clippy drop_non_drop da CI #746 foi corrigido. A CI #748 foi cancelada por commit posterior. PR #752 é a primeira validação completa do código atual. |
| Teste visual | PASS HISTÓRICO; RECAPTURA PENDENTE | Artefato #17692207633 inspecionado; PNG 1044×788 mostra painel, metadados, hash, capability, risco, permissão e botões completos. A CI #752 deverá gerar captura atualizada se o job Windows 11 completar. |
| Diff/PR/revisões formais | PARCIAL | Patches de código foram revisados. PR #9 permanece Draft; não há review formal nem thread inline registrada nesta revisão. |
| Dependências/licenças/lockfile | PASS COM LIMITAÇÃO | fs_at e rustix foram adicionados como dependências específicas por plataforma; CI atual ainda precisa confirmar build/teste com lockfile. cargo audit/SBOM não executados. |
| Riscos conhecidos | BLOQUEADO ATÉ CI | B-010 foi mitigado no código por traversal relativo a handles e limites de enumeração; aguarda CI 2/2. R-011/B-011 requer decisão humana sobre visibilidade pública vs. documentação privada. |

## M0010-R7 / B-010 — TOCTOU e reparse points

O leitor foi refeito para abrir diretórios/arquivos relativamente a handles, usando no-follow (NOFOLLOW no Unix e follow(false) via fs_at no Windows), validar tipo e atributos do handle aberto e ler do próprio handle. Isso evita depender de nova resolução do nome após a verificação inicial.

Regressões cobrem:
- conteúdo do handle aberto continua sendo o original após troca do nome;
- corrida de substituição por symlink apontando para fora da raiz (Unix);
- symlink de arquivo/diretório e FIFO não bloqueante (Unix);
- symlink de arquivo, junction interna e junction na raiz (Windows).

Hardening adicional evita alocação não limitada: read_names recebe o máximo restante e interrompe a enumeração antes de acumular entradas acima de MAX_IMPORT_ENTRIES. O teste reader_bounds_directory_enumeration_before_collecting_all_entries cobre o excesso.

**Estado:** mitigação implementada; **CI PR #752 / run 51418597310 pendente** no código 4f0ab5062309caa0a994d63fcf09ed481bc1ff18. Não promover B-010 para PASS final até 2/2 SUCCESS, análise dos logs e inspeção do artefato Windows 11.

## Evidência visual M0010-R2

O gate visual anterior passou na PR #12 / CI #730; artefato #17692207633, captura capri-skills-review-windows11-arm64.png, 1044×788, com painel completo e ambos os botões visíveis. A fixture permaneceu ImportedInactive e nenhum grant/execução foi acionado. A CI #752 deve confirmar captura atualizada no código integrado.

## Divergência de privacidade do repositório

A API GitHub retornou private=false, visibility=public para Capri, enquanto DEC-004/playbook registram repositório privado. Nenhuma alteração de visibilidade foi feita. **R-011/B-011 continua decisão humana pendente**; não mudar a configuração sem autorização explícita.

## Governança

- Main observada: 4940282a88f95b113654cf379df26d96cdd484f2; sem alterações.
- CI PR #752: [run 51418597310](https://github.com/lmacrifilho-prog/Capri/actions/runs/51418597310), Windows x64 + Windows 11; última consulta: em execução, sem artefato.
- CI push #751: [run 51418584783](https://github.com/lmacrifilho-prog/Capri/actions/runs/51418584783), validação x64 apenas; não substitui a PR.
- PR #9 Draft/aberta/sem merge; B-008 GATED; M0011 não iniciada.
- cargo audit/SBOM e review formal não foram executados/concluídos nesta revisão.

**Decisão:** manter M0010 **IN_REVIEW** até a CI PR #752 2/2, inspeção da captura e reconciliação final dos critérios. B-011 não pode ser encerrado sem decisão explícita sobre a visibilidade do repositório.
