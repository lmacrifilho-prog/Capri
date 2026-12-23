# Contexto atual da Capri

Atualizado em 2026-12-23 (America/Sao_Paulo). Repositório: https://github.com/lmacrifilho-prog/Capri

## Snapshot operacional vigente
- Missão ativa: **M0011 — Orquestração de agentes e tarefas** (`IN_PROGRESS`).
- M0010: **DONE — 100%, 7/7 AC PASS**; PR #9 merged no destino `mission/M0009-controlled-tool-execution` em 2026-12-23; merge commit `d8e39f2d8d917e51c3e9d94e2aceb7a38fa22c43`.
- M0011 branch: `mission/M0011-agent-orchestration`; PR #13 Draft, base `mission/M0009-controlled-tool-execution`.
- HEAD M0011: reconciliar pelo novo chat antes de qualquer escrita; commits de implementação e documentação foram enviados durante esta sessão.
- M0009 branch atual inclui M0010 pelo merge commit acima; PR #8 permanece Draft/não mesclada. PR #7 (M0008) também permanece Draft/não mesclada.
- `main`: `4940282a88f95b113654cf379df26d96cdd484f2`, inalterada.
- PR #9 fechada/merged. CI PR do HEAD documental M0010 #51433059000: 2/2 SUCCESS (Windows x64 e Windows 11 GUI).
- CI M0011: primeiro push #51442832476 falhou apenas em Rustfmt; correções de formatação aplicadas em commits posteriores. Execuções de revalidação foram disparadas; não declarar PASS até o run mais recente do HEAD atual concluir.
- Implementação inicial M0011: Domain `tasks.rs`; Application `agent_orchestration.rs`; scheduler com DAG/dependencies, gates de parent/dependencies, budgets, concurrency, iteration cap, deadline, cancelamento em cascata, partial outcome e checkpoint sanitizado.
- M0011 ACs: 0/7 PASS; 7 NOT_VERIFIED. Testes iniciais escritos para AC-01/02/03/04/05/07, mas pendentes de CI. AC-06 precisa de adapter SQLite e teste de recuperação persistente.
- Próxima execução: verificar HEAD/CI PR #13, corrigir erros de fmt/Clippy/compilação/testes; então implementar adapter SQLite atomic checkpoint e delegated tool gateway que chama somente o ToolDispatcher/Policy Engine.
- B-008 continua GATED: nenhum grant Sensitive/Destructive; nenhuma tool sensível ativa.
- Working tree local NOT_VERIFIED; alterações desta sessão foram feitas pela integração GitHub na branch remota.

## Evidência técnica decisiva
- CI PR #760 / run 51419749656: **2/2 SUCCESS** em Windows x64 MSVC e Windows 11 Enterprise (host ARM64, target x64).
- Ambos os targets passaram Rust 1.100.1, Rustfmt, Clippy workspace -D warnings, testes --all-targets --locked e Release build --locked.
- Contagens por target: Application 78/78; Desktop/GPUI 28/28; Startup 2/2; Domain 30/30; Infrastructure 67/67; skill_catalog_import 1/1.
- B-009: integração de diretório real → reader → SQLite → reopen → ImportedInactive; executor zero, PASS.
- B-010/M0010-R7: handle-relative traversal, no-follow, validação do handle aberto, leitura pelo mesmo handle, limite durante enumeração. Testes de handle substituído, symlink race Unix, symlink/FIFO Unix, symlink/junction Windows e limite passaram. PASS.
- M0010-R2: captura inspecionada no artefato #17701510294. Screenshot 1044×788, SHA-256 e50c307b91e325ccffa5afa466c4731060accef280d1464fa8e41ff9c43a6418; painel de revisão e os botões Aprovar/Negar aparecem integralmente; fixture ImportedInactive.
- Evidência consolidada: 07_STATE/EVIDENCE/M0010/CI-RUN-51419749656-2026-12-23.md; fichas AC-M0010-01..07 atualizadas; DoD atualizado.

## Pendências autorizadas e limites
- **B-011/R-011:** encerrados pela DEC-019. A visibilidade pública está aceita, não é requisito e não bloqueia a missão. Não alterar a configuração.
- PR #9 segue Draft, aberta, sem merge; revisão formal de prontidão não registrada.
- B-008 segue GATED; nenhum grant Sensitive/Destructive e nenhuma tool sensível ativa.
- Cancelamento do executor é cooperativo; risco residual aceito.
- cargo audit/SBOM não foram executados; não declarar PASS.

## Governança
- Main inalterada; não mesclar PR #9 nesta etapa.
- Gates técnicos AC-M0010-01..07 PASS; B-011 N/A_APPROVED pela DEC-019. M0010 permanece **IN_REVIEW** por B-012 (migração SQLite v2 ainda em CI) e revisão formal humana do PR #9.
- Não iniciar M0011 antes de fechar essas pendências.


## Atualização vigente — 2026-12-23, após DEC-019 e correção B-012

- Branch M0010: `mission/M0010-skill-system`; HEAD: `62c20d0aa83f6b32156d4897d43e9cbbd766f29e`.
- PR #9 continua aberta, Draft, não mesclada; head `62c20d0aa83f6b32156d4897d43e9cbbd766f29e`; base `mission/M0009-controlled-tool-execution`.
- DEC-019 supersede a obrigação de repositório privado da DEC-004 para este repositório. B-011 = N/A_APPROVED; R-011 = CLOSED. Não alterar visibilidade.
- AC-M0010-01..07 permanecem PASS na CI #760 (2/2). B-009 PASS e B-010 PASS.
- B-012/M0010-R8: migração SQLite v2 implementada para alinhar persistência ao limite Domain de 96 caracteres; teste de migração v1 com dados preexistentes e gravação de ID máximo. CI #51425758599 (pull_request) e #51425747105 (push) foram disparadas no commit atual; resultado ainda pendente neste snapshot.
- B-008 segue GATED: não conceder permissões Sensitive/Destructive e não ativar tools sensíveis.
- `cargo audit` e SBOM permanecem no gate M0017, conforme decisão registrada; não são declarados executados ou PASS nesta missão.
- Não fazer merge, não alterar `main` e não iniciar M0011 neste estágio. Revisão formal independente do PR #9 ainda não registrada.


## Snapshot vigente — após CI PR #51429298118 (2026-12-23)

- Missão: M0010 — Sistema de Skills; estado **IN_REVIEW — gates técnicos completos, decisão formal de PR pendente**.
- Branch `mission/M0010-skill-system`; HEAD de código validado: `8ff51caf297c1dd12580e220d85225abfbebd47d`.
- PR #9: aberta, Draft, não mesclada; head SHA idêntico ao código validado; base `mission/M0009-controlled-tool-execution`.
- CI pull_request #51429298118 e push #51429280224: ambos **SUCCESS**; PR CI 2/2 SUCCESS (Windows x64 + Windows 11 GUI).
- Por target: Application 78/78; Desktop/GPUI 28/28; Startup 2/2; Domain 30/30; Infrastructure 71/71; skill_catalog_import 1/1. Rustfmt, Clippy -D warnings, workspace tests e Release build passaram.
- B-012/M0010-R8 = RESOLVED/PASS; migrações SQLite V1/V2 imutáveis; V3 aceita JSON até 1 MiB; quatro regressões de migração/checksum/round-trip passaram. Evidência em `CI-RUN-51429298118-2026-12-23.md`.
- AC-M0010-01..07 = 7/7 PASS; B-009 PASS; B-010/M0010-R7 PASS; M0010-R2 PASS.
- Artefato #17704905129 inspecionado: PNG 1044×788, DPI 96, SHA-256 `e50c307b91e325ccffa5afa466c4731060accef280d1464fa8e41ff9c43a6418`; painel e botões Aprovar/Negar completos. Fixture inativa; nenhum clique de decisão, grant ou execução.
- DEC-019: visibilidade pública aceita; B-011 N/A_APPROVED; R-011 CLOSED.
- Main permanece `4940282a88f95b113654cf379df26d96cdd484f2`; não houve merge nem alteração.
- B-008 continua GATED; nenhum grant Sensitive/Destructive. `cargo audit`/SBOM continuam atribuídos ao gate M0017, não executados aqui.
- PR #9 ainda não tem review formal independente. Não converter Draft para Ready, não mesclar e não iniciar M0011 sem decisão explícita.

## Handoff operacional atual — M0011

- M0010 foi encerrada por merge autorizado da PR #9. Não repetir o merge nem alterar main.
- M0011 está ativa, branch `mission/M0011-agent-orchestration`, PR #13 Draft.
- Preserve trabalho concorrente: confirme HEAD e arquivos antes de editar. Nunca sobrescreva commits de outros agentes.
- O primeiro incremento ainda não está aprovado: a CI inicial falhou em Rustfmt. Não promova ACs antes de CI 2/2 e inspeção de evidência.
- Arquivos criados/alterados: `crates/capri-domain/src/tasks.rs`, `crates/capri-application/src/agent_orchestration.rs`, `crates/capri-domain/src/lib.rs`, `crates/capri-application/src/lib.rs`, missão M0011, board, project state e este contexto.
