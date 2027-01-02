# Registro de riscos vivo — Capri

**Atualizado:** 2027-01-01 (America/Sao_Paulo)  
**Evidência M0008:** CI #50397034238 — 2/2 jobs SUCCESS, commit `7a8ea66f0666d5a64cf4e0cc8857776fd4d146d0`.

| ID | Risco | Prob. | Impacto | Mitigação | Estado |
|---|---|---|---|---|---|
| R-001 | Working tree local do usuário não observável | Alta | Alto | Não afirmar estado local | OPEN |
| R-002 | Compatibilidade Windows 10 22H2 não demonstrada | Alta | Alto | Não declarar suporte Win10 | OPEN |
| R-003 | GPUI pré-1.0 | Média | Alto | Pins exatos, lockfile e CI | MITIGATED |
| R-004 | Prompt injection futura | Alta | Crítico | Separação instrução/dado e policy | OPEN |
| R-005 | Side effect não autorizado | Média | Crítico | Deny-by-default e aprovação backend | OPEN |
| R-006 | Exposição de credenciais/histórico fora do escopo de auditoria | Média | Crítico | Auditoria M0007 no escopo app; dependências/SO/dumps externos ficam fora | OPEN — residual |
| R-007 | Computer Use atua no alvo errado | Média | Crítico | Resolver target, preview, aprovação e pós-condição | OPEN |
| R-008 | Storage/migração perde dados | Média | Alto | Transação e testes; validar backup/restore futuro | OPEN |
| R-009 | Supply chain/licenças | Média | Alto | Review, lockfile, audit e SBOM futuro | OPEN |
| R-010 | Distribuição não confiável | Média | Alto | Provenance, hash/assinatura e rollback | OPEN |
| M0006-R1..R4 | Limites de ambiente/foco/DPI | Média | Alto/Médio | Documentados nas evidências M0006 | OPEN |
| M0007-R5 | Cancelamento connect/write síncronos não é imediato | Média | Alto | Deadline, background executor, OutcomeUnknown | ACCEPTED WITH RESIDUAL RISK — DEC-015 |
| M0008-R1 | Implementação/validação da exclusão local | Média | Alto | DEC-017; cascade, bloqueio Streaming, rollback/reopen e CI Windows 2/2 | MITIGATED — AC-07 PASS |
| M0008-R2 | Ollama real não exercitado com instalação e modelo efetivos | Média | Médio | CI Windows instalou Ollama oficial, baixou qwen2.5:0.5b, verificou digest e concluiu geração real por /api/chat | MITIGATED — USER MACHINE NOT VERIFIED |
| M0008-R3 | Contexto pode exceder janela de tokens | Média | Médio | Orçamento de entrada 3.072, reserva de resposta/template, truncamento do histórico mais antigo e rejeição da mensagem atual se não couber | MITIGATED — TOKENIZER IS CONSERVATIVE UTF-8 UPPER BOUND |
| M0008-R4 | Composer GPUI não exercitado por interação | Média | Médio | Teste GPUI simula digitação e Ctrl+Enter; validado nos dois runners Windows | MITIGATED — MANUAL UAT / SUCCESSFUL SEND WITH USER PROFILE REMAINS |
| M0008-R5 | Falha de armazenamento durante exclusão | Média | Alto | Teste com falha injetada confirma rollback/reopen; disk-full/power-loss e latência quantitativa não simulados | MITIGATED — LIMITATIONS DOCUMENTED |
| M0008-R6 | SQLite sem criptografia adicional própria | Média | Alto | DEC-017 aceita ACL protegida como controle 1.0; BitLocker opcional; cópias externas fora do alcance | ACCEPTED WITH RESIDUAL RISK — DEC-017 |

## M0008 — conclusão de riscos

CI #50397034238 (https://github.com/lmacrifilho-prog/Capri/actions/runs/50397034238) passou nos dois jobs Windows no commit `7a8ea66f0666d5a64cf4e0cc8857776fd4d146d0`. R2 foi exercitado por instalação do Ollama oficial e inferência real com `qwen2.5:0.5b`. R3 tem orçamento/truncamento conservador implementado e testado. R4 tem teste automatizado GPUI de digitação/atalho; validação manual física e envio bem-sucedido em uma instalação pessoal continuam como UAT pré-release.

R1 e R2/R3/R4 não devem ser interpretados como garantias sobre o computador do usuário. Working tree local continua NOT_VERIFIED. M0008 está DONE na branch, 7/7 AC PASS. PR #7 permanece Draft e não mesclada; `main` permanece em `4940282a88f95b113654cf379df26d96cdd484f2`. M0009 não iniciada.


## M0009 — riscos após CI final #567

| ID | Risco | Prob. | Impacto | Mitigação/evidência | Estado |
|---|---|---|---|---|---|
| M0009-R1 | Schema incompleto ou permissivo permite entrada ambígua | Média | Alto | Subset explícito, limites de profundidade/tamanho e rejeição fail-closed; AC-01 PASS, CI #567 2/2 | MITIGATED |
| M0009-R2 | Aprovação reutilizada em outra operação/alvo/parâmetros | Média | Crítico | Igualdade estrutural, expiração, uso único e burn em mismatch; AC-03 PASS | MITIGATED |
| M0009-R3 | UI contornada por chamada direta ao backend | Média | Crítico | Policy autoritativa, principal fixo Model e revalidação/revogação; AC-04 PASS; bootstrap sem grants | MITIGATED |
| M0009-R4 | Timeout/cancelamento reportado como parada confirmada apesar de efeito incerto | Média | Alto | TimedOutOutcomeUnknown, cancelamento cooperativo e sem retry; AC-05 PASS | MITIGATED |
| M0009-R5 | Audit armazena payload privado ou segredo | Média | Crítico | SQLite metadata-only, reopen e colunas permitidas; AC-07 PASS | MITIGATED |
| M0009-R6 | Ausência de broker/modal GPUI de aprovação humana | Média | Crítico | Sem grants no bootstrap; ausência de port falha fechado. Modal GPUI não conectado; impede habilitação da primeira tool Sensitive/Destructive (B-008) | CONTROLLED — ACTIVATION GATE |
| M0009-R7 | Runtime parcial não composto no bootstrap de produção | Média | Alto | Audit sink e dispatcher compostos no bootstrap Windows; erro mantém runtime fail-closed; CI #567 PASS | MITIGATED |
| M0009-R8 | Validação CI interrompida por commits sucessivos | Alta | Alto | Correções consolidadas; CI #567 concluiu 2/2 SUCCESS no commit 3fb53d9 | RESOLVED |
| M0009-R9 | Limite de quatro workers sem teste de estresse prolongado | Média | Médio | Teste determinístico ocupa quatro slots, rejeita a quinta chamada e confere auditoria; stress prolongado fora do escopo | MITIGATED — RESIDUAL DOCUMENTED |

## Validação final

CI #567 (https://github.com/lmacrifilho-prog/Capri/actions/runs/51148576612) no commit `3fb53d902140a59190c96f5c94623e25872fff2a` terminou SUCCESS 2/2. Foram aprovados Rustfmt, Clippy, 180 testes do workspace por job, release build, smoke real Ollama, janela nativa e Windows 11 GUI. O artefato #17586491309 foi inspecionado. O runner negou foreground activation; a captura utilizou PrintWindow no HWND verificado.

M0009: DONE, 7/7 AC PASS. R6 continua como gate de ativação: não conceder grants nem habilitar ferramenta sensível até conectar broker/modal de aprovação GPUI. Main permanece `4940282a88f95b113654cf379df26d96cdd484f2`; PR #7 e #8 seguem Draft, sem merge.


## M0010 — riscos identificados na implementação inicial

| ID | Risco | Prob. | Impacto | Mitigação/evidência | Estado |
|---|---|---|---|---|---|
| M0010-R1 | Conteúdo de Skill não confiável conter prompt injection, traversal ou script | Alta | Crítico | Manifest allowlist, hash, origem local, validação de paths/Markdown, importação inativa e testes negativos. CI final pendente | MITIGATING |
| M0010-R2 | Ativação sem revisão real das permissions | Média | Crítico | SkillApprovalPort falha fechado; review contém tool/version/risk/permissions. Adapter GPUI não conectado, AC-03 NOT_VERIFIED | OPEN — ACTIVATION DISABLED |
| M0010-R3 | Catálogo em memória perde estado após restart | Média | Médio | Nenhuma persistência ainda; documentar e não afirmar durabilidade; B-009 | OPEN |
| M0010-R4 | Dependência declarada ausente ou revogada durante aprovação | Média | Alto | Exigir dependências ativas antes e revalidar depois da aprovação; teste dedicado; CI final pendente | MITIGATING |
| M0010-R5 | Skill tentar exceder capability ou contornar policy/secret store | Média | Crítico | Manifesto não aceita campos extras; invocação usa capability exata e ToolDispatcher; scripts bloqueados | MITIGATING |


## M0010 — atualização de risco após CI #629 (2026-12-22)

| ID | Risco | Prob. | Impacto | Mitigação/evidência | Estado |
|---|---|---|---|---|---|
| M0010-R1 | Conteúdo de Skill não confiável conter injection, traversal ou script | Alta | Crítico | Manifesto estrito, allowlist Markdown, hash e testes negativos AC-01/02/07; CI #629 2/2 | MITIGATED |
| M0010-R2 | Revisão de permissões sem evidência gráfica dedicada | Média | Alto | Testes GPUI adicionados com cliques simulados reais em Revisar, Aprovar e Negar; CI de revalidação #693/#694 em execução; screenshot dedicada ainda pendente | IN_REVIEW — EVIDÊNCIA PENDENTE |
| M0010-R3 | Persistência/importação do catálogo pode falhar na integração Windows | Média | Médio | SQLite com teste de reopen e conflito; file picker GPUI ligado ao leitor limitado de diretório e catálogo persistente; CI #693/#694 em execução | IN_REVIEW — B-009 |
| M0010-R4 | Dependência declarada ausente/revogada | Média | Alto | Exigir dependências ativas e revalidar após aprovação; teste dedicado passou | MITIGATED — PRÉ-REQUISITO MANUAL |
| M0010-R5 | Tentativa de alterar policy/secrets ou invocar capability não declarada | Média | Crítico | Campos policy/secrets rejeitados; ToolDispatcher/Policy Engine central e capability exata; AC-04 PASS | MITIGATED |
| M0010-R6 | Executor não cooperar com pedido de cancelamento | Média | Médio/Alto | Revogação bloqueia chamadas novas e sinaliza cancelamento; limite cooperativo documentado; AC-06 PASS | ACCEPTED WITH RESIDUAL RISK |


## M0010 — atualização de risco e integração (2026-12-23)

| ID | Risco | Prob. | Impacto | Mitigação/evidência atual | Estado |
|---|---|---|---|---|---|
| M0010-R1 | Conteúdo de Skill não confiável conter injection, traversal ou script | Alta | Crítico | Manifesto estrito e allowlist; leitor filesystem também limita tipos, tamanho e quantidade de arquivos. AC-01/07 têm baseline PASS; revalidação ampliada #706 pendente | MITIGATED — REVALIDAÇÃO PENDENTE |
| M0010-R2 | Revisão de permissões sem evidência verificável da interação | Média | Alto | Testes GPUI clicam em Revisar/Aprovar/Negar, verificam árvore de acessibilidade e estados pós-ação. CI #706 pendente; screenshot dedicada não foi obtida | IN_REVIEW |
| M0010-R3 | Persistência/importação do catálogo falhar após restart ou ACL fraca | Média | Médio/Alto | SQLite, reopen, ACL privada, rejeição de diretório não confiável e teste end-to-end diretório→SQLite→restart→inativo; CI #706 pendente | IN_REVIEW — B-009 |
| M0010-R4 | Dependência declarada ausente/revogada | Média | Alto | Dependências ativas são pré-requisito; ausência bloqueia ativação e é revalidada depois da aprovação | MITIGATED — PRÉ-REQUISITO MANUAL |
| M0010-R5 | Tentativa de alterar policy/secrets ou invocar capability não declarada | Média | Crítico | Campos policy/secrets rejeitados; ToolDispatcher/Policy Engine central e capability exata | MITIGATED |
| M0010-R6 | Executor não cooperar com pedido de cancelamento | Média | Médio/Alto | Revogação bloqueia novas chamadas e sinaliza cancelamento cooperativo; não promete kill forçado | ACCEPTED WITH RESIDUAL RISK |

CI #705 falhou somente em Rustfmt no teste integrado, antes de Clippy/testes/build. O commit `0f7c137` aplicou o formato indicado. A CI #706 (PR run 51326520922) valida o código corrigido em Windows x64 e Windows 11 GUI. Não promover R2/R3 ou B-009 antes de 2/2 SUCCESS.


## M0010 — estado de gates atualizado em 2026-12-23

| ID | Risco | Prob. | Impacto | Evidência atual | Estado |
|---|---|---|---|---|---|
| M0010-R1 | Injection, traversal ou script em Skill não confiável | Alta | Crítico | Manifesto estrito, allowlist Markdown, hash, leitor limitado e testes negativos; CI PR #713 2/2 SUCCESS no HEAD a5834c3 | MITIGATED |
| M0010-R2 | Revisão humana não ficar integralmente visível na UI/captura | Média | Alto | Testes GPUI Revisar/Aprovar/Negar passaram em #713; PR #10 #716 2/2 SUCCESS. Captura dedicada #17661303594 foi inspecionada, mas cortou painel e botões. Correção solicitada na PR #12 | IN_REVIEW — VISUAL GATE OPEN |
| M0010-R3 | Catálogo perder estado ou importação falhar após restart/ACL fraca | Média | Médio/Alto | Diretório→filesystem reader→Domain/Application→SQLite→reopen→ImportedInactive; executor 0; CI #712 x64 SUCCESS e #713 2/2 SUCCESS; bootstrap usa LocalAppData/ACL auditada | MITIGATED — B-009 PASS |
| M0010-R4 | Dependência declarada ausente/revogada | Média | Alto | Dependências ativas são pré-requisito; ausência bloqueia ativação e é revalidada após consentimento | MITIGATED — PRÉ-REQUISITO MANUAL |
| M0010-R5 | Alterar policy/secrets ou invocar capability não declarada | Média | Crítico | Campos policy/secrets rejeitados; ToolDispatcher/Policy Engine e capability exata continuam autoritativos | MITIGATED |
| M0010-R6 | Executor não cooperar com cancelamento | Média | Médio/Alto | Revogação bloqueia novas chamadas e solicita cancelamento cooperativo; sem kill forçado | ACCEPTED WITH RESIDUAL RISK |

B-008 permanece GATED; nenhum grant Sensitive/Destructive foi habilitado. M0010 permanece IN_REVIEW até captura completa da revisão e DoD final. Nenhuma PR foi mesclada.


## M0010 — atualização do resultado PR #12 (2026-12-23)

- PR #12 / CI #722 terminou 2/2 SUCCESS e push #721 terminou SUCCESS no mesmo HEAD 02ae8d3. Build/teste e captura foram executados.
- Inspeção humana do artefato #17661303594 reprovou a evidência visual: painel de revisão e botões Aprovar/Negar estão cortados. A CI técnica PASS não fecha M0010-R2.
- M0010-R2 permanece IN_REVIEW — VISUAL GATE OPEN até nova captura completa. B-009 permanece MITIGATED/PASS. B-008 segue GATED.
## M0010 — atualização após CI #730 (2026-12-23)

| ID | Risco | Prob. | Impacto | Evidência atual | Estado |
|---|---|---|---|---|---|
| M0010-R2 | Revisão humana não ficar integralmente visível na UI/captura | Média | Alto | CI #730 2/2 SUCCESS; artefato #17692207633 inspecionado. Captura 1044×788 mostra painel, metadados, capability, risco, permissão e ambos os botões completos. Evidência `07_STATE/EVIDENCE/M0010/CI-RUN-51403566030-2026-12-23.md` | MITIGATED — VISUAL GATE PASS |

B-008 continua GATED: nenhum grant Sensitive/Destructive foi criado. A inspeção visual fecha somente M0010-R2; M0010 permanece IN_REVIEW até o DoD final. Nenhuma PR foi mesclada.


## M0010 — revisão final do DoD (2026-12-23)

| ID | Risco | Prob. | Impacto | Evidência atual | Estado |
|---|---|---|---|---|---|
| M0010-R7 | TOCTOU no leitor: arquivo/caminho pode ser substituído entre a validação de canonicalização/metadata e `File::open` | Média | Alto | Reader valida por path e depois abre por nome; não valida o handle efetivamente aberto nem garante no-follow de reparse points. Janela plausível, sem exploração demonstrada. | OPEN — BLOQUEIA DONE |

M0010-R2: MITIGATED — VISUAL GATE PASS (CI #730, artefato #17692207633). M0010-R3/B-009: PASS (CI #713 2/2 e teste integrado no HEAD a5834c3).

R-011: GitHub API retornou `private=false`, `visibility=public` em 2026-12-23, embora DEC-004/playbook indiquem repositório privado. Não alterar visibilidade sem confirmação humana.

## R-011 — divergência de visibilidade do repositório (2026-12-23)

| ID | Risco | Prob. | Impacto | Mitigação/evidência | Estado |
|---|---|---|---|---|---|
| R-011 | Repositório Capri público em desacordo com DEC-004/playbook que registram repositório privado | Média | Alto | Consulta direta à GitHub API retornou `private=false` e `visibility=public`. Nenhuma alteração de visibilidade foi feita; confirmar a intenção com o responsável. | OPEN — DECISÃO HUMANA PENDENTE |


## M0010 — atualização técnica do B-010 (2026-12-23)

| ID | Risco | Evidência atual | Estado |
|---|---|---|---|
| M0010-R7 / B-010 | TOCTOU e reparse point no leitor de pacotes | O leitor percorre a árvore por handles de diretório, abre arquivos relativamente ao handle com no-follow, valida o tipo/metadados do handle aberto e lê a partir desse mesmo handle. Regressões cobrem troca de nome após abertura, substituição concorrente por symlink fora da raiz (Unix), symlinks/FIFO (Unix) e symlink/junctions (Windows). | MITIGAÇÃO IMPLEMENTADA — CI PR #752 PENDENTE |

**Hardening adicional:** a enumeração recebe o limite restante e retorna PackageTooLarge antes de acrescentar item acima do máximo. Isso limita a própria lista temporária, não apenas o processamento posterior. O teste reader_bounds_directory_enumeration_before_collecting_all_entries cobre diretório com mais de MAX_IMPORT_ENTRIES.

A validação integrada está em andamento na CI PR #752 / run 51418597310, no código 4f0ab5062309caa0a994d63fcf09ed481bc1ff18: Windows x64 e Windows 11 Enterprise. Não promover para MITIGATED/PASS final até 2/2 SUCCESS e revisão dos logs/artefato.

R-011/B-011 permanece OPEN — decisão humana: a API informa repositório público, em divergência com DEC-004/playbook. Nenhuma mudança de visibilidade foi feita.


## M0010 — resultado de CI #752 e correção do fixture Windows (2026-12-23)

- Run PR #752 / 51418597310, código 4f0ab5062309caa0a994d63fcf09ed481bc1ff18: Windows 11 executou o workspace; os testes Application (78), GPUI/Desktop (28), startup (2), Domain (30) passaram; Infrastructure teve 66 PASS e 1 falha. O teste novo reader_bounds_directory_enumeration_before_collecting_all_entries passou.
- A falha foi localizada em reader_rejects_windows_reparse_points: o fixture falhou ao criar a junction via cmd /C mklink, com erro de sintaxe. O teste não foi ignorado e a asserção do leitor não foi enfraquecida.
- Correção no commit e133c7bf1853bab805dcabf31c56480f75b2e7e2: criação de junction via PowerShell New-Item -ItemType Junction, com os caminhos transmitidos por variáveis de ambiente; mensagens de falha exibem stdout e stderr. O helper qualifica std::process::Command para evitar import inutilizado.
- Nova validação PR #759 / run 51419525858 aberta no commit e133c7b; aguarda os dois jobs Windows. Push #758 é x64-only e não substitui o evento PR.
- Estado M0010-R7/B-010: mitigação de código implementada; PASS final ainda bloqueado até PR #759 2/2 SUCCESS, logs e artefato inspecionados.


## M0010 — fechamento técnico B-010 / CI PR #760 (2026-12-23)

| ID | Risco | Evidência | Estado |
|---|---|---|---|
| M0010-R7 / B-010 | TOCTOU, symlink/reparse point e enumeração excessiva no leitor de pacotes | Handle-relative traversal, no-follow, validação do handle aberto, leitura a partir do mesmo handle; limite aplicado durante a enumeração. CI PR #760 / run 51419749656 **2/2 SUCCESS**; testes Windows `reader_rejects_windows_reparse_points` e `reader_bounds_directory_enumeration_before_collecting_all_entries` passaram nos dois targets. | **MITIGATED — PASS** |

Evidência detalhada: `07_STATE/EVIDENCE/M0010/CI-RUN-51419749656-2026-12-23.md`. A regressão de junction que falhou em #752 passou após a correção do fixture no commit e133c7b. Nenhum teste foi desativado ou enfraquecido.

## R-011 / B-011 — decisão de privacidade autorizada (2026-12-23)

O responsável autorizou explicitamente que Capri seja privado, conforme DEC-004. A API ainda confirma `private=false` / `visibility=public`. A conexão GitHub desta sessão dispõe de leitura de repositório, arquivos e PRs, mas não oferece endpoint de escrita de configurações/visibilidade. Estado: **AUTHORIZED — ACTION PENDING**. Não registrar como concluído até a configuração ser aplicada e a API confirmar `private=true`.


## M0010 — revisão adicional de persistência (2026-12-23)

| ID | Risco | Prob. | Impacto | Evidência atual | Estado |
|---|---|---|---|---|---|
| M0010-R8 / B-012 | O catálogo SQLite não cobria os limites reais do Domain: SkillId até 96 vs SQLite 64, e conteúdo permitido de até 256 KiB podia crescer para ~480 KiB após escape JSON, ultrapassando o antigo limite de files_json de 256 KiB | Média | Médio | Migração versionada v2 amplia `skill_id` para 96 e `files_json` para 1 MiB; preserva a v1 e registros; testes de migração legado, ID máximo e round-trip após escape JSON nos commits `62c20d0`/`68a0dd5`/`bf5ace2`; CI PR #51426948248 pendente | MITIGAÇÃO IMPLEMENTADA — CI PENDENTE |

## R-011 — encerramento por decisão de produto (2026-12-23)

A DEC-019 supersede a exigência de visibilidade privada da DEC-004 para o repositório GitHub Capri. A visibilidade pública está expressamente aceita e não representa risco ou requisito de conclusão. **R-011: CLOSED — NO LONGER APPLICABLE.** Não alterar a configuração de visibilidade.


## M0010-R8 / B-012 — encerramento após CI #51429298118 (2026-12-23)

| ID | Risco | Evidência | Estado |
|---|---|---|---|
| M0010-R8 / B-012 | Limites Domain/SQLite incompatíveis e crescimento de conteúdo após escape JSON | V1/V2 imutáveis; V3 eleva `files_json` a 1 MiB; checksum SHA-256 calculado em runtime; testes de migração V1→V3, V2→V3, ID de 96 caracteres e round-trip JSON escapado passaram em Windows x64 e Windows 11. CI PR #51429298118 **2/2 SUCCESS**. | **MITIGATED — PASS / RESOLVED** |

Evidência: `07_STATE/EVIDENCE/M0010/CI-RUN-51429298118-2026-12-23.md`.

**Estado vigente R-011/B-011:** CLOSED / N/A_APPROVED pela DEC-019. As entradas anteriores de divergência de visibilidade são históricas e foram supersedidas; não alterar visibilidade.

## M0011 — riscos de orquestração (2026-12-23)

| ID | Risco | Prob. | Impacto | Mitigação/evidência atual | Estado |
|---|---|---|---|---|---|
| M0011-R1 | Processo pode encerrar entre flush do audit trail e gravação do checkpoint; os dois stores usam transações SQLite separadas | Média | Alto | OrchestrationSession grava audit antes de checkpoint; eventos são append-only e replay exato é idempotente. Restore/reconciliação de eventos após checkpoint ainda não implementada. | **OPEN — RESIDUAL** |
| M0011-R2 | Scheduler ainda não é reconstruído automaticamente a partir de checkpoint após restart | Média | Alto | Checkpoint e audit possuem leitura durable; decisão de retomada é conservadora e side effects incertos não idempotentes exigem confirmação. Factory/restore completo ainda pendente. | **OPEN** |
| M0011-R3 | Métodos de aprovação existem, mas broker/UI de decisão humana não está conectado | Média | Crítico | Nenhuma tool Sensitive/Destructive ativada; B-008 continua GATED; gateway permanece no ToolDispatcher/Policy Engine. | **MITIGATED BY DISABLED CAPABILITY — OPEN** |
| M0011-R4 | Worker pode não respeitar sinal de cancelamento imediatamente | Média | Alto | Token cooperativo é propagado; Running permanece Cancelling até o worker confirmar terminal. Não alegar interrupção forçada. | **ACCEPTED WITH RESIDUAL RISK** |
| M0011-R5 | CI atual ainda não concluiu validação 2/2 no HEAD da PR #13 | Média | Alto | CI PR #51445473294 disparada no HEAD `24aefe3437016d62fa49d0b12c142277f0b43a9e`; resultado pendente na última consulta. HEADs anteriores falharam apenas em Rustfmt e foram corrigidos. | **OPEN — VALIDATION PENDING** |
| M0011-R6 | Eventos são metadados sanitizados e não carregam prompts/outputs; investigação semântica de tarefa exige dados fora deste log | Baixa | Médio | Audit guarda sequence, timestamp, TaskId, from/to state e attempts; omite conteúdo e segredos deliberadamente. | **ACCEPTED — DATA MINIMIZATION** |

**Regra vigente:** nenhum AC M0011 deve ser promovido a PASS antes de CI 2/2 no HEAD final, inspeção de logs/artefatos e revisão dos riscos OPEN. B-008 permanece GATED.
## M0011 — revisão de riscos após implementação de restore (2026-12-23)

| ID | Atualização | Estado |
|---|---|---|
| M0011-R1 | Audit e checkpoint continuam em transações separadas; restore reconcilia todos os eventos posteriores ao `audit_sequence` do checkpoint e valida sequência contínua. Risco residual de corrupção/incompletude é mitigado por rejeição fail-closed. | **OPEN — RESIDUAL** |
| M0011-R2 | Restore implementado com checkpoint + audit tail, fingerprint de grafo e budget, timestamp original, tokens e confirmação humana para side effect incerto. Teste end-to-end SQLite adicionado; aguarda CI 2/2 e revisão. | **MITIGATION IMPLEMENTED — VALIDATION PENDING** |
| M0011-R3 | API de nova aprovação após restart existe; broker/UI de decisão humana segue desconectado. | **OPEN — SENSITIVE CAPABILITIES DISABLED** |
| M0011-R4 | Cancelamento do worker continua cooperativo; worker ativo não é marcado terminal até confirmar. | **ACCEPTED WITH RESIDUAL RISK** |
| M0011-R5 | CI do HEAD final precisa concluir Windows x64 + Windows 11 GUI e ter logs/artefatos inspecionados. | **OPEN — VALIDATION PENDING** |
| M0011-R6 | Audit grava apenas metadados sanitizados; prompts, outputs, segredos e argumentos brutos não são persistidos. | **ACCEPTED — DATA MINIMIZATION** |

**Regra:** nenhum AC M0011 é promovido a PASS até CI 2/2 no HEAD validado, inspeção de logs/artefatos e revisão dos riscos OPEN.
## M0011 — reconciliação de riscos para encerramento (2026-12-24)

| ID | Estado atualizado | Evidência / limite residual |
|---|---|---|
| M0011-R1 | **MITIGATED — RESIDUAL FAIL-CLOSED** | Audit e checkpoint continuam em transações SQLite separadas. A sessão restaura o checkpoint e reconcilia todo audit tail sequencial posterior; replay idempotente e validação de lacunas/estados rejeitam dados inválidos. Falha/corrupção permanece bloqueada em vez de iniciar workers. |
| M0011-R2 | **MITIGATION IMPLEMENTED — VALIDATION PENDING** | Bootstrap Windows reabre registro de execução, journal e checkpoint; ApplicationRuntime reconstrói a sessão e classifica side effects. Nenhum worker inicia automaticamente; retomada exige ação humana, perfil e permissões reautorizados. |
| M0011-R3 | **MITIGATED FOR ENABLED CAPABILITIES; B-008 GATED** | ToolDispatcher possui broker de aprovação GPUI com Aprovar/Negar; input preview incompleto desabilita aprovação. Após restart, cada WaitingApproval tem ações individuais aprovar/negar; ambas são auditadas e não iniciam workers. Nenhum grant Sensitive/Destructive foi concedido. |
| M0011-R4 | **ACCEPTED WITH RESIDUAL RISK** | Cancelamento de worker é cooperativo. Estado Cancelling é preservado até confirmação do executor; após crash vira OutcomeUnknown. Não alegar interrupção forçada. |
| M0011-R5 | **OPEN — VALIDATION PENDING** | CI PR #1166 / run 51583259371 no commit de código/evidência 0d66e80f8bf32bb897d56388899c678572e6b778 precisa concluir Windows x64 e Windows 11 2/2; logs e artefato/captura devem ser inspecionados. O run anterior #1155 falhou por uso de Role::Alert não suportado; modifier removido antes do run #1166. |
| M0011-R6 | **ACCEPTED — DATA MINIMIZATION** | Journal/checkpoint persistem apenas IDs/estados/timestamps/tentativas/tokens/fingerprints e metadados de side effect. Prompts, outputs, credenciais e argumentos brutos permanecem excluídos. |

**Regra de encerramento:** AC-M0011-01..07 ficam NOT_VERIFIED até CI 2/2 no HEAD de código final, inspeção de logs e captura Windows 11 e revisão individual de cada evidência. B-008 continua GATED; sua ativação não faz parte desta missão.

## M0011 — reconciliação após CI final (2026-12-24)

| ID | Estado | Evidência / risco residual |
|---|---|---|
| M0011-R1 | **MITIGATED — RESIDUAL FAIL-CLOSED** | Audit e checkpoint são stores SQLite separados. A sessão persiste audit antes do checkpoint; o restore reproduz o audit tail sequencial com replay idempotente e rejeita lacunas/estados inválidos. Risco residual transacional documentado. |
| M0011-R2 | **CLOSED — EVIDENCE COMPLETE** | CI PR #1188 / run 51588540255 2/2 SUCCESS no código d0f2270; logs e artefato Windows 11 17768923162 inspecionados; 7 fichas AC atualizadas para PASS. |
| M0011-R3 | **MITIGATED FOR ENABLED CAPABILITIES; B-008 GATED** | Tool calls passam pelo ToolDispatcher/Policy Engine; UI apresenta decisões humanas. Após restart, cada WaitingApproval tem Aprovar/Negar separados, sem iniciar workers. Nenhum grant Sensitive/Destructive foi criado. |
| M0011-R4 | **ACCEPTED WITH RESIDUAL RISK** | Cancelamento dos workers é cooperativo; estado Cancelling persiste até confirmação do executor. Não alegar interrupção forçada. |
| M0011-R5 | **CLOSED — VALIDATION PASS** | CI #1188 2/2 SUCCESS; Rustfmt, Clippy, workspace tests, Release build e captura Agents Windows 11 concluídos e inspecionados. |
| M0011-R6 | **ACCEPTED — DATA MINIMIZATION** | Journal/checkpoints persistem apenas IDs, estados, timestamps, tentativas, tokens, fingerprints e metadados de side effect; prompts, outputs, credenciais e argumentos brutos permanecem excluídos. |

**Regra vigente:** AC-M0011-01..07 = 7/7 PASS na CI PR #1188. M0011 permanece IN_REVIEW até revisão formal e decisão humana sobre a PR #13. B-008 permanece GATED.

## M0011 — atualização após CI #1203 (2026-12-24)

| ID | Estado atual | Evidência / risco residual |
|---|---|---|
| M0011-R1 | **MITIGATED — RESIDUAL FAIL-CLOSED** | Audit e checkpoint permanecem em stores SQLite separados. A sessão persiste audit antes do checkpoint; restore faz replay idempotente do audit tail e falha fechado diante de lacunas/estados inválidos. A atomicidade entre os dois arquivos segue residual documentado. |
| M0011-R2 | **CLOSED — EVIDENCE COMPLETE** | Restore da sessão, registro de execução, fingerprints, audit tail e classificação de side effects foram revalidados no CI #1203; sem workers ou permissões restaurados automaticamente. |
| M0011-R3 | **MITIGATED FOR ENABLED CAPABILITIES; B-008 GATED** | ToolDispatcher/Policy Engine e broker GPUI controlam chamadas habilitadas; captura atual confirma ações humanas individuais após restart. Nenhum grant Sensitive/Destructive foi concedido. |
| M0011-R4 | **ACCEPTED WITH RESIDUAL RISK** | Cancelamento do worker continua cooperativo. Estado Cancelling só termina após confirmação do executor; após crash, resultado é OutcomeUnknown. |
| M0011-R5 | **CLOSED — VALIDATION PASS** | CI #1203 / run 51597484907 terminou 2/2 SUCCESS no HEAD de código a50d44d; Rustfmt, Clippy, 282 testes por target, Release build, Ollama real e captura Agents Windows 11 inspecionada. |
| M0011-R6 | **ACCEPTED — DATA MINIMIZATION** | Journal/checkpoints mantêm apenas IDs, estados, timestamps, tentativas, tokens, fingerprints e metadados de side effect; prompts, outputs, credenciais e argumentos brutos continuam excluídos. |

**Regra vigente:** AC-M0011-01..07 = 7/7 PASS, revalidados no CI #1203. M0011 permanece IN_REVIEW até revisão formal independente e decisão humana da PR #13. Cancelamento cooperativo e stores SQLite separados permanecem riscos residuais explícitos. B-008 continua GATED.


## M0011 — estado após CI #1220 e inspeção visual (2026-12-24)

| ID | Estado atual | Evidência / risco residual |
|---|---|---|
| M0011-R1 | **MITIGATED — RESIDUAL FAIL-CLOSED** | Audit e checkpoint seguem stores SQLite separados. A sessão persiste audit antes do checkpoint; replay do audit tail é idempotente e restore rejeita lacunas/estados inválidos. Atomicidade entre arquivos permanece residual documentado. |
| M0011-R2 | **CLOSED — EVIDENCE COMPLETE** | Restore, registro persistente, fingerprints, audit tail e side effects validados. Nenhum worker/permissão é restaurado automaticamente; captura #1220 inspecionada. |
| M0011-R3 | **MITIGATED FOR ENABLED CAPABILITIES; B-008 GATED** | Tool calls permanecem no ToolDispatcher/Policy Engine e broker humano. UI expõe aprovação/negação individual após restart. Nenhum grant Sensitive/Destructive foi criado. |
| M0011-R4 | **ACCEPTED WITH RESIDUAL RISK** | Watchdog agora aplica deadline e sinaliza cancelamento; cancelamento do worker ainda é cooperativo. Estado Cancelling só termina após confirmação do executor; após crash vira OutcomeUnknown. Não há kill forçado. |
| M0011-R5 | **CLOSED — VALIDATION PASS** | CI #1220 / run 51604853499 terminou 2/2 SUCCESS no HEAD de código 5638c50; Rustfmt, Clippy, 286 testes por target, Release build, Ollama real e captura Agents Windows 11 inspecionada. |
| M0011-R6 | **ACCEPTED — DATA MINIMIZATION** | Journal/checkpoints mantêm apenas IDs, estados, timestamps, tentativas, tokens, fingerprints e metadados de side effect; prompts, outputs, credenciais e argumentos brutos continuam excluídos. |

**Regra vigente:** AC-M0011-01..07 = 7/7 PASS revalidados no CI #1220. M0011 permanece IN_REVIEW até revisão formal independente e decisão humana da PR #13. B-008 continua GATED.

## M0013 — riscos ativos (2027-01-01)

| ID | Risco | Prob. | Impacto | Mitigação/evidência atual | Estado |
|---|---|---|---|---|---|
| M0013-R1 | UIA implementada no worker, mas sem validação final de build/teste/runtime; captura nativa não implementada | Média | Alto | PR #42 usa uiautomation 0.25.1 com feature input após erro de compilação; CI #1989 ainda em execução e runtime UIA não demonstrado. | OPEN — VALIDATION PENDING |
| M0013-R2 | Evidência estática pode ser confundida com prova de ausência de input/efeitos colaterais | Média | Crítico | Manter todos os AC como NOT_VERIFIED até testes Windows end-to-end, logs e evidência por critério. | OPEN |
| M0013-R3 | Branch original acumulou conteúdo de missões não relacionadas | Média | Alto | Nova branch isolada sobre base M0009; diff de integração deve conter somente M0013. | MITIGATION IN PROGRESS |

Regra de encerramento M0013: não promover AC sem evidência direta. inspect_window e capture_window em estado Unsupported impedem declaração de funcionalidade completa.


## M0013 — atualização de evidências e branch (2027-01-01)

- M0013-R1 permanece OPEN: UIA e captura reais continuam ausentes; sucesso CI não prova essas funções.
- M0013-R2 permanece OPEN: 0/6 AC PASS; 6/6 NOT_VERIFIED até testes Windows end-to-end e evidências por critério.
- M0013-R3: a nova branch `mission/M0013-computer-use-read-only-isolated` elimina o diff acumulado da origem antiga (1 commit/22 arquivos M0013 contra M0009). A PR #37 ainda aponta para a branch antiga e permanece Draft; manter o gate de não merge. Estado: **MITIGATED FOR CLEAN INTEGRATION PATH — LEGACY PR QUARANTINED**.
- CI #1958 é SUCCESS no conteúdo de código idêntico; CI #1960 ainda aguarda sua conclusão independente no branch limpo.


## M0013 — atualização após PR #38/#39 (2027-01-01 — fotografia remota atualizada)

| ID | Risco | Mitigação/evidência | Estado |
|---|---|---|---|
| M0013-R4 | Fila bounded cheia confundida com falha permanente do worker pode desabilitar observação válida sob concorrência. | PR #39 separa `TrySendError::Full` (`Busy`, sem alterar indisponibilidade) de `Disconnected` (`WorkerUnavailable`, marca indisponibilidade) e adiciona testes unitários para ambos. CI #1965 ainda `in_progress`; validar Windows x64/Windows 11 e logs antes de fechar o risco. | MITIGATION IMPLEMENTED — VALIDATION PENDING |

- PR #38 / CI #1964 também permanece em execução. A CI iniciada não é evidência de sucesso.
- M0013-R1 permanece OPEN: UIA/captura reais não implementadas.
- M0013-R2 permanece OPEN: evidência end-to-end de ausência de input/side effects ainda não produzida; 0/6 AC PASS.
- M0013-R3 permanece MITIGATED FOR CLEAN INTEGRATION PATH: PR #38 isolada sobre M0009; PR #37 legada continua Draft e quarantined.


## Reconsulta CI #1964/#1967 — 2027-01-01

- M0013-R4 continua com mitigação de código implementada na PR #39; validação completa da correção depende do run #1967, ainda em andamento nos dois jobs.
- Run #1964 da PR #38: Windows 11 GUI job concluiu SUCCESS com captura/upload; Windows x64 permanece em andamento. CI completa pendente.
- #1965 e #1966 foram canceladas; não são evidência de sucesso.


## M0013 — atualização de riscos após PR #42 (2027-01-01)

| ID | Risco | Mitigação/evidência | Estado |
|---|---|---|---|
| M0013-R1 | UIA integrada ainda precisa de validação final e runtime real; captura permanece ausente. | CI #2006 passou cargo check x64 mas parou em fmt; #2008 falhou no mesmo gate; #2010 valida o HEAD `aa14cb3` e segue em andamento. | OPEN — VALIDATION PENDING |
| M0013-R2 | Evidência estática/CI genérica pode ser confundida com prova de ausência de input/side effects. | Exigir teste em janela real, prova por AC e logs/captura; nenhum AC promovido. | OPEN |
| M0013-R3 | Branch de origem antiga misturava missões. | PR #42 está empilhada na integração limpa sobre M0009; PR #37 antiga permanece fora da linha. | MITIGATED — CLEAN BASE |
| M0013-R4 | Fila cheia pode ser confundida com falha permanente do worker. | #1965 passou 2/2 no SHA `09925182d8a9c901e5a7d517618c2f7bbfbbeba3`; evidência restrita a esse SHA. | VALIDATED AT PINNED SHA |
| M0013-R5 | AutomationId pode expor metadados em controles password. | Revisão estática detectou `get_automation_id()` antes de `is_password()`; avaliar suprimir AutomationId e acrescentar teste. | OPEN — REVIEW FINDING |
| M0013-R6 | Vendor UIA possui internals `unsafe` de COM upstream e exige contenção da API pública read-only. | `vendor/uiautomation 0.25.2` não publica módulos de input/pattern/eventos; 27 métodos mutáveis/foco/eventos estão sob `#[cfg(any())]`; guard de arquitetura foi preparado, aguardando CI. Manter dependência confinada e revisar alterações upstream. | OPEN — REVIEW/TEST PENDING |

**Regra vigente:** M0013 permanece 0/6 AC PASS; nenhum AC pode ser promovido por implementação, mock ou workflow ainda em execução.


## Atualização após correção estrutural do adapter — 2027-01-01

**Código/CI observado:** branch `mission/M0013-uia-read-only-inspection`; código `a1e68a02963f33dc831c06a52119ee69b3044c9e`; HEAD da branch incluindo ajuste do workflow `43a7a9b6f1537dd411b2effa025985563953abcf`. PR #42 permanece aberta e Draft, base `mission/M0013-computer-use-read-only-isolated`. `main` não foi alterada e permanece `4940282a88f95b113654cf379df26d96cdd484f2`.

- CI #1988 / run `53218273215`, no SHA `a2ad3e611dc80e57732e24240ef2fd39512d88f2`, falhou no `cargo check` por 26 erros em `windows_computer_use.rs`: helpers UIA estavam posicionados dentro do `impl ReadOnlyDesktopPort`, criando itens sem correspondência no trait e duplicando `inspect_window`. Esse erro antecede o commit de correção.
- Correção em `a1e68a0`: helpers movidos para escopo de módulo; o impl contém somente os três métodos definidos pelo port. Comentário de topo atualizado para refletir a inspeção UIA implementada e a captura ainda Unsupported.
- Ainda em `a1e68a0`, a leitura de metadados agora consulta `is_password()` antes de AutomationId e Name; em controles password ambos são omitidos, e erro do provider encerra a inspeção sem consultar esses valores.
- Ajuste de workflow em `43a7a9b`: remove a emissão de Base64 grande no log e publica `Cargo.lock` gerado como artefato `capri-generated-cargo-lock-<run_id>` após bootstrap. Não há Cargo.lock versionado confirmado neste snapshot.
- CI #2001 / run `53218800697`, evento pull_request, SHA `43a7a9b`: **in_progress** na última consulta. Windows 11 ARM64 job `164804342574` estava em `Test and build Capri x64 on Windows 11 ARM64`; Windows x64 job `164804343100` estava em `Bootstrap generated Cargo.lock (temporary)`. Conclusões dos jobs: ainda inexistentes. Nenhum artefato havia sido listado.
- CI #2000 / run `53218795182`, evento push, mesmo SHA: job x64 `164804395039` em bootstrap do lockfile; job Windows GUI foi skipped por evento push. Não tratar o run push como validação GUI.
- PR #42 continua Draft. Testes Cargo locais: **NÃO EXECUTADOS**; workspace não está montado. Não declarar testes, compilação ou GUI smoke PASS neste snapshot.
- Errata: a feature upstream `input` nunca foi habilitada. O branch usa vendor 0.25.2 read-only. Risco residual é manter desativadas e testadas as operações mutáveis e explicitar que o código COM interno do vendor contém `unsafe`.
- Estado de M0013: `IN_PROGRESS`, **0/6 AC PASS; 6/6 NOT_VERIFIED**. Não mesclar, não alterar `main`, não promover PR Draft e não reabrir missões concluídas.


## Estado operacional atualizado — CI #2006 a #2010 (2027-01-01)

- HEAD consultado: `aa14cb3ff65a9b2775b74bcb0c5f30564636d9a8`; PR #42 permanece aberta/Draft, base `mission/M0013-computer-use-read-only-isolated`. `main` continua `4940282a88f95b113654cf379df26d96cdd484f2`, sem alteração.
- O vendor atual é `vendor/uiautomation 0.25.2`, path dependency de `capri-infrastructure`, excluído do workspace root. A feature upstream `input` não está declarada nem habilitada; `lib.rs` publica apenas `core`, `errors`, `filters`, `types` e `variants`. 27 métodos mutáveis/foco/eventos permanecem sob `#[cfg(any())]`.
- CI #2006 / run `53219462136`, SHA `5f3d5b8a2a74b92ed0878c8f9a6ad428cd7c7fd2`: `cargo check --workspace --all-targets --locked` passou no Windows x64; o run falhou em `cargo fmt --all -- --check` ao formatar fonte upstream do vendor. Clippy e testes workspace não foram alcançados. Toolchain smoke isolado passou 1/1.
- CI #2008 / run `53220008611`, SHA `09bf32d1141bec084b09fe93beaa1508f4946383`: falhou 2/2 no mesmo `cargo fmt --all`, com diffs em `vendor/uiautomation/src/variants.rs`. O step de GUI/build falhou antes da captura; screenshot não foi gerado.
- Commit `aa14cb3ff65a9b2775b74bcb0c5f30564636d9a8` adicionou `#[rustfmt::skip]` aos módulos do vendor para preservar o formato upstream. CI #2009 (push, run `53220501018`) e #2010 (PR, run `53220506364`) estão em andamento nesse SHA; x64 ainda no bootstrap do Cargo.lock e job GUI instalando toolchain na última consulta.
- Um guard PowerShell de arquitetura está preparado para verificar que módulos de input não sejam exportados e que os 27 métodos mutáveis/foco/eventos continuem compilados fora; a validação do guard depende de commit e CI posterior.
- O vendor contém `unsafe` interno de COM herdado do upstream; os crates Capri mantêm `forbid(unsafe_code)`. Não descrever o repositório inteiro como sem `unsafe`; manter a dependência isolada e revisada.
- Testes Cargo locais NÃO EXECUTADOS; workspace não montado. M0013 continua `IN_PROGRESS`, **0/6 AC PASS, 6/6 NOT_VERIFIED**.

## Atualização M0013 — validação GUI e riscos remanescentes (2027-01-01)

- CI #2016 job GUI Windows 11 SUCCESS, com 311 testes aprovados e smoke nativo de três cenários; evidência em `07_STATE/EVIDENCE/M0013/CI-RUN-2015-2016-WINDOWS-2027-01-01.md`.
- A ativação de primeiro plano foi negada pelo runner; captura do HWND verificado via PrintWindow passou. Não há evidência de falha funcional, mas a limitação ambiental deve permanecer registrada.
- Risco de M0013 ainda não resolvido: a GUI smoke não testa diretamente a capability UIA Computer Use; a captura de janela permanece `Unsupported`; inspeção real UIA por janela externa ainda requer prova end-to-end.
- O job Windows x64 independente permanecia em execução na consulta; CI inteira ainda sem conclusão.
- Manter M0013 `IN_PROGRESS`, 0/6 AC PASS e 6/6 NOT_VERIFIED. Não reduzir o rigor dos ACs nem abrir exceção de política read-only.

## M0013 — revisão dos riscos após commits de privacidade e CI #2033 (2027-01-02)

| ID | Estado revisado | Evidência e risco residual |
|---|---|---|
| M0013-R1 | OPEN — FUNCTIONAL VALIDATION PENDING | UIA read-only entrou no worker MTA; CI #2033 passou no HEAD anterior. Captura nativa do adapter continua `Unsupported`; OCR/composição GPUI e teste de captura transitória ainda ausentes. |
| M0013-R2 | OPEN — END-TO-END EVIDENCE PENDING | CI e testes unitários não provam, isoladamente, ausência de input/efeitos colaterais em cenário externo. Manter AC-01/04 NOT_VERIFIED até evidência direta e relatório sanitizado. |
| M0013-R3 | MITIGATED — CLEAN INTEGRATION PATH | PR #42 permanece empilhada sobre branch M0013 isolada, que deriva da integração limpa M0009. PR #37 legada não deve ser usada como origem. |
| M0013-R4 | VALIDATED AT PINNED CODE SHA | Correção bounded queue/Busy versus WorkerUnavailable está incluída na linha da PR #42; CI #2033 executou os testes no HEAD `bda2a7f`. Não reaplicar a correção da PR #39. |
| M0013-R5 | MITIGATED IN CODE — CI #2037 PENDING | O commit `5be095c` rejeita snapshots password com AutomationId ou Name; `937aa42` garante por contador que getters de labels não sejam chamados para password. A validação deste incremento depende da conclusão #2037; ainda falta fixture real password positiva no smoke de desktop. |
| M0013-R6 | MITIGATED BY ARCHITECTURE GUARD — REVALIDATE CURRENT HEAD | CI #2033 passou no guard de fronteira read-only e nos testes/build no HEAD anterior. Vendor 0.25.2 continua confinado e contém unsafe interno de COM herdado; não alegar ausência global de unsafe. Revalidar guard no #2037. |
| M0013-R7 | OPEN — LOCKFILE OUT OF DATE / RESOLUTION DRIFT | Cargo.lock versionado (163682 bytes, blob 83832c1) não inclui uiautomation. Artefato #2033: 165098 bytes, SHA-256 2b0239f188a874ef5b76ddadf89bb19255db42bc3a2a9e3569ed8089213a8c35; artefato #2037 attempt 1: 165098 bytes, SHA-256 1f8c8e44353e06ecd2c41a4c108aa96f520930acd9a82804be7a69e786635b6c; ambos contêm uiautomation 0.25.2, mas diferem. Estabilizar resolução antes de versionar lock. |

**Regra atual:** M0013 permanece `IN_PROGRESS`, 0/6 AC PASS e 6/6 NOT_VERIFIED. Não encerrar por causa da CI verde anterior, nem tratar o novo teste unitário como substituto do smoke real.
| M0013-R8 | MITIGATED — PATH FILTER CORRECTED / VERIFY NEXT RUN | Commits Markdown aninhados acionavam a CI PR e cancel-in-progress cancelava runs anteriores. Commit 353e402 acrescenta !*.md e !**/*.md a push/PR sem remover validações; verificar que a alteração documental seguinte não gera novo run. |

## M0013 — atualização após introdução de WGC e CI #2050–#2053 (2027-01-02)

| ID | Estado revisado | Evidência e risco residual |
|---|---|---|
| M0013-R1 | OPEN — FUNCTIONAL VALIDATION PENDING | UIA read-only e implementação de captura WGC de um quadro agora existem no código; #2050/#2051 falharam em Rustfmt antes do smoke. #2053 valida `2dc7b60` e ainda estava em andamento. Não chamar a captura de funcional até live smoke Windows 11. |
| M0013-R2 | OPEN — NO-INPUT / SIDE-EFFECT EVIDENCE PENDING | Inspeção estática e CI genérica não provam ausência total de input/efeitos externos. Exigir smoke vivo, logs sanitizados e prova individual por AC. |
| M0013-R3 | MITIGATED — CLEAN INTEGRATION PATH | PR #42 permanece empilhada na branch isolada M0013/M0009. PR #37 legado permanece fora da linha. |
| M0013-R4 | VALIDATED AT PINNED SHA | Busy versus WorkerUnavailable foi entregue na linha anterior e não deve ser reaplicado. |
| M0013-R5 | MITIGATED IN CODE — REVALIDATE CURRENT HEAD | Password status precede leituras de AutomationId/Name e snapshots password são rejeitados quando expõem labels. Revalidar testes no #2053; fixture password real ainda não está demonstrada. |
| M0013-R6 | OPEN — REVALIDATE READ-ONLY BOUNDARY | Vendor UIA contém unsafe interno COM herdado e deve continuar confinado; crates Capri first-party mantêm `forbid(unsafe_code)`. Revalidar guard de API pública/métodos mutáveis no HEAD corrente. |
| M0013-R7 | OPEN — VERSIONED LOCKFILE NOT RECONCILED | O lockfile versionado não foi atualizado para o grafo atual. O artefato #2051 contém a saída Cargo gerada para a captura WGC, mas precisa ser comparado/reproduzido antes de versionar; não editar manualmente checksums ou versões. |
| M0013-R8 | MITIGATED — MARKDOWN PATH FILTER UPDATED | Workflow exclui Markdown dos gatilhos push/PR; #2052/#2053 são execução de código, não das atualizações Markdown-only. Preservar o gate de CI. |
| M0013-R9 | OPEN — NEW DEPENDENCY SUPPLY-CHAIN REVIEW | `windows-capture = 2.1.0` é pinned e declara MIT, mas acrescenta transitivas e bindings Windows `0.101.x`, coexistindo com `0.62.x` e `0.61.x`. Auditoria completa de licença/transitivas/manutenção/advisories/SBOM ainda não foi concluída. |
| M0013-R10 | CLOSED — WGC NO-PADDING COPY PATH | Corrigido por cópia explícita de linhas em pack_bgra_rows, com checked arithmetic, validação de row pitch/buffer e testes tight, padded e truncated. Os testes do workspace e o smoke WGC ao vivo passaram em #2065 no Windows 11. |

**Regra vigente:** M0013 permanece `IN_PROGRESS`, 0/6 AC PASS e 6/6 NOT_VERIFIED. O código WGC, a compilação parcial e a execução de CI em andamento não constituem evidência de aceitação.


## Continuidade M0013 — evidência mais recente (2027-01-02)

- Código SHA validado no Windows 11: `74ff48830147f95ae035d8797f809e66c23f5b4a`; PR #42 Draft, não mesclada; `main` segue `4940282a88f95b113654cf379df26d96cdd484f2`.
- Windows 11 job #2060 SUCCESS. O Windows x64 job nos runs #2059 e #2060 ainda estava in_progress na última consulta. Não declarar CI global completa.
- UIA vivo: 19 elementos no alvo; WGC vivo: 1 frame 1026×752 BGRA8. Ambos os testes ignorados foram explicitamente executados e passaram. Artefato 18468416908.
- R10 corrigido e validado; R2, R7 e R9 permanecem abertos. M0013 permanece 0/6 AC PASS, 6/6 NOT_VERIFIED.
- Próximos gates: terminar os dois jobs x64; revisar logs do guard de arquitetura e do smoke completo; versionar o lockfile gerado por Cargo por meio de mudança controlada; concluir auditoria de dependências; depois elaborar evidência individual AC-M0013-01..06. Não alterar main, não mesclar e não promover Draft.


## M0013 — atualização técnica pós CI #2064/#2065 (2027-01-02)

| ID | Estado atual | Evidência e pendência |
|---|---|---|
| M0013-R1 | OPEN — LIVE CAPTURE VALIDATION PARTIAL | #2065 Windows 11 passou em build, teste e smoke vivo UIA/WGC; UIA observou 19 elementos e WGC devolveu um frame 1026×752 BGRA8 (3.086.208 bytes). #2064/#2065 x64 falharam porque o teste WGC era executado também no Windows Server 2022 e as opções obrigatórias retornaram CaptureOptionUnsupported. A correção preparada separa UIA (Server 2022) de WGC (Windows 11); ainda requer CI posterior. |
| M0013-R2 | OPEN — READ-ONLY PROCESS ISOLATION PENDING | #2065 executou UIA/WGC sem input pelo adapter, mas o mesmo processo de harness executava depois navegação Tab/Enter para screenshots. O workflow revisto separa o processo de observação de screenshots/navegação; ainda precisa executar em CI. |
| M0013-R5 | MITIGATED IN CODE — REAL PASSWORD FIXTURE PENDING | Status password precede getters de AutomationId/Name; domínio recusa snapshots password que exponham labels. Falta fixture real de controle password na janela. |
| M0013-R6 | MITIGATED IN CODE — REVALIDATE NEXT CI | Guard verifica ausência de módulos UIA input e 32 métodos mutáveis/foco/eventos compilados fora. Vendor contém unsafe COM upstream; crates Capri first-party proíbem unsafe. |
| M0013-R7 | OPEN — VERSIONED CARGO.LOCK PENDING | Cinco artefatos Cargo reproduziram 169346 bytes e SHA-256 0a877e3117fa0c1281067745d756dd0fc3057b64feeb80ae45a033417829e267. Cargo.lock versionado ainda não inclui o grafo atual; atualizar e validar --locked. |
| M0013-R9 | OPEN — TRANSITIVE SUPPLY-CHAIN AUDIT INCOMPLETE | windows-capture 2.1.0 declara MIT e não tinha advisory publicado consultado; bindings windows-* 0.101, parking_lot, rayon e thiserror exigem verificação transitiva/licenças e SBOM completos. |
| M0013-R10 | CLOSED — NO-PADDING COPY FIX VALIDATED | Cópia row-by-row com checked arithmetic e testes tight/padded/truncated passou em #2065 Windows 11 e no smoke WGC ao vivo. |
| M0013-R11 | OPEN — INTERNAL WGC FRAME-POOL RESIZE BOUND NOT PROVEN | Preflight de HWND valida dimensões iniciais e o callback limita frame BGRA entregue. A dependência windows-capture 2.1.0 recria internamente o FramePool quando ContentSize muda, antes do callback; resize concorrente pode alocar superfície D3D além do orçamento. Preflight não impõe limite rígido de alocação GPU; exigir teste de resize/controlar a recriação antes de fechar. |

M0013 permanece IN_PROGRESS, 0/6 AC PASS e 6/6 NOT_VERIFIED. CI #2064/#2065: GUI #2065 SUCCESS, x64 dos dois runs FAILURE por opção WGC indisponível no Server 2022. Não classificar falha de ambiente como sucesso; WGC será validado somente no job Windows 11.


## M0013 — reconciliação posterior à CI #2066/#2067 (2027-01-02)

A tabela abaixo supersede os estados M0013 conflitantes dos snapshots anteriores #2064/#2065. Evidência: `07_STATE/EVIDENCE/M0013/CI-RUN-2066-2067-2027-01-02.md`.

| ID | Estado vigente | Base da reconciliação |
|---|---|---|
| M0013-R1 | CLOSED — RUNNER CAPABILITY MATRIX VALIDATED | #2066 Windows x64 UIA passou; #2067 Windows x64 e Windows 11 GUI passaram. WGC live validado no Windows 11; Server 2022 não recebe WGC e continua fail-closed para opções obrigatórias não suportadas. |
| M0013-R2 | CLOSED — OBSERVER PROCESS ISOLATED | Workflow/script executa UIA/WGC no processo observer separado; screenshots, resize/DPI e navegação Tab/Enter em processos Capri distintos. #2067 executou o fluxo. |
| M0013-R5 | MITIGATED IN CODE — LIVE PASSWORD FIXTURE PENDING | Ordem `is_password()` antes de AutomationId/Name; unitários e domínio rejeitam labels em password. Falta fixture real de controle password na janela. |
| M0013-R6 | CLOSED — VENDOR INPUT SURFACE GUARD REVALIDATED | #2067 passou guard: módulos input não exportados e 32 métodos mutáveis/foco/eventos compilados fora; crates first-party mantêm `forbid(unsafe_code)`. Vendor upstream permanece isolado. |
| M0013-R7 | OPEN — VERSIONED CARGO.LOCK PENDING | Cargo produziu lock idêntico nos runs #2066/#2067: 169.346 bytes, SHA-256 `0a877e3117fa0c1281067745d756dd0fc3057b64feeb80ae45a033417829e267`. Ainda falta versionar exatamente esse arquivo e validar CI `--locked`. |
| M0013-R9 | OPEN — TRANSITIVE SUPPLY-CHAIN AUDIT INCOMPLETE | Revisão de licenças, advisories, manutenção e SBOM das dependências transitivas ainda não foi concluída. |
| M0013-R10 | CLOSED — NO-PADDING COPY FIX VALIDATED | Correção row-by-row, checked arithmetic, testes tight/padded/truncated e WGC live já passaram. |
| M0013-R11 | OPEN — INTERNAL WGC FRAME-POOL RESIZE BOUND NOT PROVEN | `windows-capture 2.1.0` compara ContentSize e recria o FramePool antes do callback. A revisão do xcap 0.11.0 encontrou fluxo manual, mas também aceita novo ContentSize e cria outro pool sem pré-limite; além disso, cursor-disable é best-effort, portanto não é substituto pronto. Evidência: `07_STATE/EVIDENCE/M0013/R11-BOUNDED-WGC-FRAMEPOOL-RESEARCH-2027-01-02.md`. Exigir validação de `item.Size()` antes do pool inicial e de cada `ContentSize` antes de qualquer recriação; excedentes devem parar com erro explícito/fail-closed. O teto deve limitar dimensões/bytes nominais solicitados ao pool; não alegar controle físico do overhead interno do driver. Não relaxar opções WGC. |

M0013 continua IN_PROGRESS. AC-M0013-01..06 permanecem 0/6 PASS e 6/6 NOT_VERIFIED até revisão e evidência individual. R11, R7 e R9 impedem o encerramento técnico por ora.


## M0013 — revisão individual dos ACs (2027-01-02)

- AC-02, AC-03, AC-05 e AC-06: PASS com fichas individuais e suporte de CI #2067.
- AC-01: NOT_VERIFIED; falta comparar estado externo da fixture antes/depois e instrumentar eventos de input/mutação.
- AC-04: NOT_VERIFIED; falta comprovar o ciclo de vida efêmero, ausência de persistência/egress e handoff GPUI/model.
- Resultado atual: 4/6 PASS, 0 FAIL, 2 NOT_VERIFIED; M0013 segue IN_PROGRESS.
- R5 (fixture password), R7 (Cargo.lock), R9 (auditoria transitiva/SBOM) e R11 (FramePool resize bound) seguem abertos.
- Fichas: `07_STATE/EVIDENCE/M0013/AC-M0013-01.md` a `07_STATE/EVIDENCE/M0013/AC-M0013-06.md`.


## M0013 — governança da CR-0001 e CI #2077 (2027-01-02)

- R11 permanece OPEN. A proposta CR-0001 documenta o controle do tamanho inicial e de cada ContentSize antes de recriar o FramePool, mantendo fail-closed e sem trocar para uma API de captura que relaxe privacidade.
- CR-0001 está isolada na branch `change/CR-0001-bounded-wgc-framepool` (commit `6f26c79c715b01c7a4b566d6ca6fcac97b1b8071`); é proposta documental, aguarda aprovação humana e não foi implementada nem mesclada.
- CI #2077 / run `53312682477`, HEAD `948c5399d2d3add9b92cae9b7f4b55ab4a09bb9e`, estava `in_progress` na consulta de 14:46:20 UTC. Não interpretar como PASS/FAIL até conclusão.
- Não atualizar o estado de R11 sem implementação aprovada, validação de resize antes de alocação e testes negativos.


## Errata operacional — reconciliação CI #2077/#2078 e prompt (2027-01-02)

- Consulta remota após o commit documental `3a6c3286f9207c187236a1545420d935adff3d9d`: branch M0013 avançou apenas em `09_PROMPTS/M0013_NEXT_SESSION_PROMPT.md`; último código validado continua `d9eb02b087f00cc87e6946ae8254b692e7a89b9b`. Compare confirma que os commits desde esse SHA são somente Markdown/evidências.
- `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`. PR #42 continua aberta, Draft, sem merge, base `mission/M0013-computer-use-read-only-isolated`.
- CI #2077 / run `53312682477` (HEAD `948c539`) terminou CANCELLED antes do smoke UIA/WGC final; não é evidência PASS. CI #2078 / run `53313570815` (HEAD `ebc1903`) foi observada IN_PROGRESS às 14:54:32 UTC; reconsultar resultado e jobs antes de concluir. O prompt de continuidade foi corrigido para refletir essa diferença.
- M0013 permanece `IN_PROGRESS`, 4/6 AC PASS, 0 FAIL, 2 NOT_VERIFIED (AC-01 e AC-04). R5, R7, R9 e R11 permanecem abertos.
- CR-0001 permanece PROPOSED e aguarda aprovação humana. Não implementar vendor/fork nem alterar dependência WGC antes dessa aprovação. Em particular, a validação da Capri no callback não intercepta a chamada upstream `FramePool::Recreate` que precede o callback.
- Esta errata é documental. Não alterou código, Cargo manifests/lock, workflow, permissões, branch protection, `main` ou estado Draft; não reabriu missões concluídas.

## M0013 — inventário preliminar R9 (2027-01-02)

- Evidência adicionada: `07_STATE/EVIDENCE/M0013/SUPPLY-CHAIN-INVENTORY-WINDOWS-CAPTURE-2.1.0-2027-01-02.md`.
- Grafo alcançável de `windows-capture 2.1.0`: 34 pacotes/versões, reconstruído do lock gerado pelo Cargo 1.100.1; SHA-256 do lock `0a877e3117fa0c1281067745d756dd0fc3057b64feeb80ae45a033417829e267`. Esse arquivo ainda não está versionado; R7 continua OPEN.
- Quatro advisories RustSec foram comparados com as versões resolvidas: crossbeam-epoch 0.9.21 (RUSTSEC-2026-0204, patched >=0.9.20); crossbeam-deque 0.8.8 (RUSTSEC-2021-0093, patched >=0.8.1); crossbeam-utils 0.8.23 (RUSTSEC-2022-0041, patched >=0.8.7); lock_api 0.5.0 (RUSTSEC-2020-0070, patched >=0.4.2). Todas as quatro versões estão acima dos limites corrigidos publicados.
- Metadados públicos de licença/MSRV confirmados somente para um subconjunto. Permanecem pacotes sem verificação de metadados de versão exata, incluindo syn 3.0.15 (resultado público encontrado foi 3.0.11), thiserror, smallvec 1.16.8 e parte da família windows-rs.
- `cargo audit`, `cargo deny`, SBOM e revisão formal de manutenção/proveniência não foram executados/concluídos. A evidência não prova ausência de outros advisories.
- **Estado permanece OPEN — AUDITORIA PARCIAL.** Não promover a PASS até versionar o lockfile, verificar as 34 entradas exatas, executar auditoria de advisory/licença/fontes e gerar SBOM.


## Errata — conclusão da CI #2078 (2027-01-02)

- A consulta final ao GitHub confirmou que PR CI #2078 / run `53313570815`, no HEAD `ebc190314e58fa2b5d05981c1ec83b263809aca8`, terminou **CANCELLED** em 14:56:46 UTC.
- Windows x64 foi cancelado durante o bootstrap temporário do Cargo.lock; a validação posterior de workspace/lifecycle foi pulada. Windows 11 foi cancelado durante build/test; o smoke UIA/WGC foi **skipped**. O erro de upload do screenshot é consequência de o artefato não ter sido produzido; não classificar o run como falha de código nem como sucesso.
- #2077 também permanece CANCELLED. A última CI completa 2/2 continua sendo #2067 / run `53309162611`, SHA de código `d9eb02b087f00cc87e6946ae8254b692e7a89b9b`.
- Estado remoto desta errata: branch M0013 em `93f7f6809ba8d738fab5dc06fe84d8ecda5da7c6`; `main` em `4940282a88f95b113654cf379df26d96cdd484f2`; PR #42 aberta/Draft, sem merge. Commits após `d9eb02b` são apenas Markdown/evidências; o código validado permanece idêntico, mas é necessária nova CI completa para confirmar o HEAD de PR depois da sequência de cancelamentos.
- M0013 continua `IN_PROGRESS`, 4/6 AC PASS, 0 FAIL, 2 NOT_VERIFIED. CR-0001 continua PROPOSED, sem aprovação; R5/R7/R9/R11 permanecem abertos.
- Nenhum código, dependência, workflow, acesso, branch protection, `main` ou estado Draft foi alterado por esta errata.


## M0013 — atualização após fixture password e CI #2136–#2139 (2027-01-02)

| Risco | Estado atualizado |
|---|---|
| M0013-R5 | MITIGATED — REAL WIN32 PASSWORD FIXTURE VALIDATED. Run #2139 Windows 11 observou um controle nativo EDIT ES_PASSWORD, suprimiu AutomationId/nome acessível e verificou fingerprint inalterado + zero mensagens na lista monitorada. WGC também foi exercitado na mesma fixture (446×173 BGRA). Limite: monitor finito, sem calibração positiva, e não cobre todos os canais de retenção/egress. |
| M0013-R7 | OPEN — VERSIONED CARGO.LOCK NOT RECONCILED. Cargo gerou 169.346 bytes, 668 pacotes, SHA-256 b2beb757ebcde383dbd0c20362083458217e9b3bf53b3ddc7c970ba72fd1bad5; lock versionado permanece antigo (163.682 bytes, blob 83832c1fe15e560e3afb21d27687bde8863abc75). O workflow ainda gera lock temporário antes de --locked. |
| M0013-R9 | OPEN — SUPPLY-CHAIN AUDIT INCOMPLETE. #44 passou em Windows x64/Windows 11 para o SBOM limitado ao grafo windows-capture 2.1.0; auditoria workspace-wide permanece ausente. |
| M0013-R11 | OPEN — INTERNAL WGC FRAMEPOOL RESIZE BOUND NOT PROVEN. A evidência de WGC live não demonstra teto prévio antes do FramePool::Recreate interno. CR-0001 segue PROPOSED e sem aprovação. |

- Run #2139 / PR #42 / HEAD 895fc1a14d29e31bee701795b117f96b78de29bf: Windows 11 SUCCESS; Windows x64 ainda em andamento nesta fotografia.
- Run #2136 / PR #43: Windows 11 SUCCESS, x64 em andamento; #2135 push x64 SUCCESS.
- Run #2137 / PR #44: Windows x64 e Windows 11 SUCCESS.
- M0013 permanece IN_PROGRESS, 4/6 PASS, 0 FAIL, 2 NOT_VERIFIED (AC-01/AC-04). Ver CI-RUN-2136-2139-AND-OBSERVER-FINGERPRINT-2027-01-02.md.
