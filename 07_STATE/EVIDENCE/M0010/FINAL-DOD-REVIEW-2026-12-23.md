# Revisão final do Definition of Done — M0010

**Data:** 2026-12-23 (America/Sao_Paulo)  
**Repo:** https://github.com/lmacrifilho-prog/Capri  
**Branch:** `mission/M0010-skill-system`  
**HEAD de código integrado:** `d35764db7df9d098eccaf7d7222caaf89e03b39f`  
**PR:** #9, aberta/Draft/não mesclada.  
**Resultado:** **IN_REVIEW — DoD não satisfeito; não marcar DONE.**

## Checklist

| Área | Resultado | Evidência / limitação |
|---|---|---|
| Requisitos, comportamento e escopo | PASS | Objetivo, ACs 01–07, importação inativa, manifesto/versionamento, capabilities, revisão humana e revogação estão documentados. |
| Implementação e arquitetura | PASS COM RISCO | Domain/Application/Infrastructure/GPUI separados; Policy Engine central; aprovação vinculada à revisão. M0010-R7 TOCTOU ainda não mitigado. |
| Estado, concorrência e permissões | PASS COM LIMITES | Aprovação única e temporária; restart restaura ImportedInactive; revogação bloqueia novas chamadas; cancelamento cooperativo; B-008 GATED. |
| Testes positivos/negativos/limites | PASS HISTÓRICO; REVALIDAÇÃO INTEGRADA PENDENTE | CI #713 2/2 validou B-009/suite ampliada em a5834c3; CI #716 2/2 validou guarda geométrica na PR #10; CI #730 2/2 validou captura na PR #12. Mudanças integradas em d35764d; CI #733 push ainda estava em execução apenas no Windows x64 e ignora Win11. Falta CI PR 2/2 no HEAD integrado. |
| Formatação, lint, compilação e lockfile | PASS HISTÓRICO; REVALIDAÇÃO INTEGRADA PENDENTE | Rust 1.100.1, fmt, Clippy -D warnings, workspace tests e release build passaram em CIs anteriores; revalidar a combinação integrada no evento PR. |
| Teste visual | PASS SUPLEMENTAR | Artefato #17692207633 inspecionado; PNG 1044×788 mostra painel, metadados, hash, capability, risco, permissão e ambos os botões. PrintWindow no HWND Capri validado; foreground activation não foi concedida. |
| Diff/PR/revisões formais | PARCIAL | PR #9 recebeu as alterações integradas; patches revisados. Não há review formal nem thread inline registrada; descrição da PR deve refletir o HEAD e a validação integrada. |
| Dependências/licenças/lockfile | PASS COM LIMITAÇÃO | serde_json 1.0.157 e sha2 0.11.3 pinados e presentes no Cargo.lock; licenças MIT OR Apache-2.0; Rust 1.100.1 compatível. cargo audit/SBOM não foram executados nesta revisão. |
| Riscos conhecidos | BLOCKED | M0010-R7 TOCTOU permanece OPEN, sem mitigação ou aceitação formal; bloqueia DONE. |

## M0010-R7 — TOCTOU no leitor de diretórios

Em `crates/capri-infrastructure/src/skill_package_directory_reader.rs`, o leitor verifica tipo/canonicalização/metadata e depois abre o caminho por nome com `File::open(path)`. Um processo que controle a pasta selecionada poderia, em princípio, trocar o arquivo entre validação e abertura. A exploração não foi demonstrada nesta revisão, mas a janela concorrente é plausível e não está mitigada.

**Mitigação exigida:** abrir sem seguir symlinks/reparse points e validar tipo, identidade e localização do objeto efetivamente aberto pelo handle; limitar a leitura a partir desse handle. Adicionar regressões para substituição concorrente, symlink/reparse point e escape da raiz nos targets suportados.

## Divergência de privacidade do repositório

A API GitHub retornou `private=false`, `visibility=public` para Capri, enquanto DEC-004 e o playbook registram repositório privado. Nenhuma alteração de visibilidade foi feita. Confirmar a intenção com o responsável antes de qualquer modificação.

## Governança

- Main observada: `4940282a88f95b113654cf379df26d96cdd484f2`, sem alterações nesta sessão.
- Branch M0010 HEAD de código integrado: `d35764db7df9d098eccaf7d7222caaf89e03b39f`.
- CI #733 / run `51409638483`: push em execução no Windows x64; job Windows 11 ignorado por evento push.
- PR #9 Draft/aberta/sem merge; PR #10/#12 também Draft; B-008 GATED; M0011 não iniciada.
- Working tree local do usuário: NOT_VERIFIED.

**Decisão:** não marcar DONE até M0010-R7 ser mitigado ou receber aceitação formal, CI PR 2/2 SUCCESS no HEAD integrado e reconciliação final das evidências/PR.
