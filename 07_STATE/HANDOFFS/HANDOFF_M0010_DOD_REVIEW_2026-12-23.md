# HANDOFF — M0010 DoD review incompleta — 2026-12-23

**Tipo:** MISSION_INCOMPLETE / IN_REVIEW  
**Repo:** https://github.com/lmacrifilho-prog/Capri  
**Branch:** `mission/M0010-skill-system`  
**HEAD de código integrado:** `d35764db7df9d098eccaf7d7222caaf89e03b39f`  
**Main observada:** `4940282a88f95b113654cf379df26d96cdd484f2`  
**PR principal:** #9, aberta/Draft/não mesclada.

## Resultado
M0010 não atende ainda às condições de DONE. ACs 01–07 têm PASS histórico; B-009 está PASS; gate visual R2 passou na CI #730 2/2 e o artefato #17692207633 foi inspecionado. A tela completa de revisão e ambos os botões estão visíveis.

## Trabalho integrado nesta sessão
- Integrei na branch M0010 as cinco mudanças da PR #12: workflow/feature opt-in de captura, fixture inativa, Skills na inicialização do smoke, layout review-first e script de captura dedicado.
- Integrei a pré-condição geométrica da PR #10: botão Negar com dimensões positivas e totalmente dentro do viewport antes do clique simulado.
- Commit de código: `d35764db7df9d098eccaf7d7222caaf89e03b39f`; parent `de5fc1b55485c85c4b47cb38682fc82bcfd237e3`.
- Push CI #733 / run `51409638483`: Windows x64 em execução; Windows 11 ignorado porque evento push. CI PR 2/2 no HEAD integrado ainda pendente.

## Bloqueio M0010-R7 / B-010
TOCTOU em `crates/capri-infrastructure/src/skill_package_directory_reader.rs`: valida tipo/canonical path/metadata e depois abre por nome. Um processo que controle o diretório poderia trocar o objeto entre validação e abertura. A exploração não foi demonstrada, mas a janela é plausível e não está mitigada.

**Próxima ação:** implementar leitura segura por handle sem seguir symlinks/reparse points, validar tipo/identidade/localização do objeto aberto e limitar bytes pelo handle. Adicionar regressões para substituição concorrente, reparse point e escape da raiz. Não aceitar risco sem decisão humana explícita.

## Risco R-011 / B-011
GitHub API retornou `private=false`, `visibility=public`, embora DEC-004/playbook indiquem repositório privado. Visibilidade não foi alterada; requer confirmação do responsável.

## Segurança e governança
- B-008 GATED; nenhum grant Sensitive/Destructive.
- Fixture da captura permanece ImportedInactive; nenhum botão Aprovar/Negar foi clicado, nenhum executor chamado.
- PR #9/#10/#12 abertas Draft; nenhuma merge foi feita. Main inalterada.
- Working tree local do usuário NOT_VERIFIED.
- M0011 não iniciada.

## Primeiro passo do próximo chat
Reconciliar HEAD/PRs/CI e retomar M0010 em B-010. Depois executar CI pull_request 2/2 no HEAD final, inspecionar a captura, atualizar DoD e reavaliar R-011/B-011.
