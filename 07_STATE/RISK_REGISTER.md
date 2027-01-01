# Registro de riscos vivo — Capri

**Atualizado:** 2026-12-22 (America/Sao_Paulo)  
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


## M0012 — riscos iniciais de integração externa (2026-12-24)

| ID | Risco | Prob. | Impacto | Mitigação/controle inicial | Estado |
|---|---|---|---|---|---|
| M0012-R1 | Prompt injection/tool poisoning de servidor ou página remota | Alta | Crítico | Conteúdo externo como dado; tool/schema snapshot revisável; policy backend obrigatória | OPEN |
| M0012-R2 | SSRF, DNS rebinding, redirects e validação TLS insuficiente | Média | Crítico | HTTPS, origin allowlist, bloqueio de IP privado por padrão, redirects desabilitados, timeout e limite de corpo | OPEN |
| M0012-R3 | Roubo/pass-through de token ou confused deputy OAuth | Média | Crítico | Token por servidor/audience, validação resource/issuer, sem token passthrough, credencial no SO | OPEN |
| M0012-R4 | STDIO inicia executável local com privilégios Capri | Média | Crítico | Fora do primeiro slice; comando exato, proveniência, consentimento e sandbox exigidos | MITIGATED BY SCOPE |
| M0012-R5 | Dependência MCP amplia runtime ou introduz crate não mantido | Média | Alto | Auditar rmcp feature graph, Tokio, chrono/OAuth, MSRV, licenças e advisories | OPEN |
| M0012-R6 | Integração herda cookies/sessão do browser pessoal | Média | Crítico | Perfil dedicado e vazio; sem senha/extensão/cookies/downloads por padrão | OPEN |
| M0012-R7 | Mudança remota de schema reaproveita approval antigo | Média | Alto | Snapshot hash/schema/version; invalidar catálogo e approvals na mudança | OPEN |

Fonte inicial: `07_STATE/EVIDENCE/M0012/SCOPE-AND-THREAT-REVIEW-2026-12-24.md`. Os riscos ainda não foram validados por implementação/testes.


## M0012 — revisão dos riscos após registry local (2026-12-24)

- O primeiro slice persiste apenas metadados Disabled/Revoked sob ACL privada existente; tokens/schemas/results não são persistidos.
- M0012-R2 permanece OPEN: parser de URL não resolve DNS e não impede destino HTTPS que resolva para loopback/privado/link-local; nenhuma conexão existe. O futuro transporte deve resolver/revalidar IP, origin, redirects e TLS antes de enviar qualquer request.
- M0012-R3 permanece OPEN: OAuth/segredos ainda não implementados; nenhum token é armazenado ou enviado.
- M0012-R6 permanece OPEN: browser/isolated profile não implementados.
- R1/R7 permanecem OPEN: não há catálogo remoto, snapshot de capabilities/schema nem mecanismo de invalidar approvals por mudança remota.


## M0012 — validação CI #1228 (2026-12-24)

A CI #1228 / run `51631009468` terminou 2/2 SUCCESS no HEAD `5277ef69fd32baa4185a94e1cd94e35c0c317a58`; logs e artefato gráfico foram inspecionados. Isso valida o primeiro slice de registry local e o smoke geral da aplicação, não os riscos de conexão remota. **M0012-R1, R2, R3, R5, R6 e R7 permanecem OPEN; R4 permanece MITIGATED BY SCOPE.** Não alterar severidade/estado apenas por CI verde. Relatório: `07_STATE/EVIDENCE/M0012/CI-RUN-51631009468-2026-12-24.md`.

## M0012 — atualização após seleção de Streamable HTTP (2026-12-24)

- M0012-R2 permanece OPEN. Agora existe helper de política que rejeita DNS vazio, conjuntos mistos e endereços privados/especiais, mas não há resolver/conector ligado ao helper. O requisito de segurança é validar todos os IPs e fixar os mesmos endereços no socket (resolve_to_addrs); DNS rebinding ainda não está mitigado ponta a ponta.
- M0012-R5 permanece OPEN. RMCP 3.17.0 e seu feature set mínimo foram pesquisados na documentação oficial; ainda faltam lockfile regenerado, grafo transitivo real, validação MSRV/licenças/advisories na CI da Capri.
- M0012-R1/R7 permanecem OPEN. Catálogo remoto, revisão humana, snapshot e invalidação de approval ainda não foram implementados. Conteúdo remoto não pode influir em policy.
- M0012-R3 permanece OPEN: OAuth/segredos não implementados; nenhuma credencial será usada no primeiro protótipo.
- M0012-R6 permanece OPEN: browser isolado não implementado; perfil pessoal está fora de escopo.
- M0012-R8 — runtime Tokio versus ciclo de vida GPUI: runtime/threads podem bloquear UI, vazar worker ou não encerrar conexões corretamente. Mitigação: runtime de backend único e gerenciado, cancelamento/shutdown testados; sem runtime por chamada; nenhuma rede no render thread. Estado OPEN.


## M0012 — reavaliação após CI #1565 (2026-12-25)

| ID | Estado | Evidência / residual |
|---|---|---|
| M0012-R1 | MITIGATED FOR MCP METADATA ONLY | Prompt injection em descrição permanece Pending/inutilizável; schemas remotos são limitados/fail-closed. Browser e execução remota seguem fora do slice. |
| M0012-R2 | MITIGATED WITH RESIDUAL | DNS validado/pinado, Host preservado, redirects/proxies off, TLS e timeouts testados. Não há simulação completa de autoridade DNS maliciosa. Resolver ToSocketAddrs bloqueante não é abortável à força; gate global limita a uma vaga. |
| M0012-R3 | MITIGATED BY SCOPE — AUTH NOT IMPLEMENTED | DEC-020 não permite OAuth/bearer/credenciais. 401 falha sem pass-through. Auth futura exige decisão e lifecycle/secrets tests próprios. |
| M0012-R4 | MITIGATED BY SCOPE | STDIO/child process fora do primeiro slice. |
| M0012-R5 | **OPEN — AUDIT BLOCKED** | CI #1588 gerou/validou 4 SBOMs CycloneDX 1.6, mas `cargo audit --deny warnings` negou RUSTSEC-2024-0436 (`paste 1.0.15`, unmaintained) e RUSTSEC-2026-0192 (`ttf-parser 0.25.1`, unmaintained). 25 ocorrências de metadados transitivos sem expressão SPDX e 4 crates Capri sem licença declarada; grafo efetivo Windows e notices ainda pendentes. Evidência: `07_STATE/EVIDENCE/M0012/CI-RUN-51857840875-SUPPLY-CHAIN-2026-12-25.md`. Nenhum advisory foi ignorado; licença do produto não presumida. |
| M0012-R6 | OPEN — BROWSER NOT IMPLEMENTED | Perfil dedicado ainda não existe; nunca usar sessão pessoal. |
| M0012-R7 | MITIGATED WITH EVIDENCE | Fingerprint/revisão invalidam approval e policy após refresh/alteração/revogação; integração final ToolDispatcher pendente (AC-02). |
| M0012-R8 | PARTIALLY MITIGATED — RESIDUAL | Runtime único, I/O fora do render thread, DNS deadline 5 s, gate uma vaga, shutdown 250 ms. Resolver bloqueante pode continuar até retornar; não afirmar cancelamento forçado. |

CI #1565 / run `51790390208` terminou 2/2 SUCCESS no HEAD `cc17f9a96cab2f7c22298982a71eb0877ff44a04`; relatório em `07_STATE/EVIDENCE/M0012/CI-RUN-51790390208-2026-12-25.md`. ACs M0012: 5/7 PASS; AC-02 e AC-07 permanecem NOT_VERIFIED. Missão IN_PROGRESS.


## M0012 — reavaliação após CI #1572 e registro guardado no Dispatcher (2026-12-25)

| ID | Estado atual | Evidência / residual |
|---|---|---|
| M0012-R1 | **MITIGATED FOR MCP METADATA ONLY** | Descrições hostis continuam Pending/inutilizáveis; schema remoto segue subset fechado. Browser e execução remota não existem. |
| M0012-R2 | **MITIGATED WITH RESIDUAL** | DNS validado/pinado ao socket, Host preservado, redirect/proxy off, TLS e timeouts testados no CI. Sem teste end-to-end de autoridade DNS maliciosa; resolver bloqueante do SO não pode ser abortado à força; gate global limita a uma vaga. |
| M0012-R3 | **MITIGATED BY SCOPE — AUTH NOT IMPLEMENTED** | DEC-020 exclui OAuth/bearer/credenciais; HTTP 401 falha sem pass-through. Não há tokens/segredos. Auth futura exige decisão e testes de expiração/refresh. |
| M0012-R4 | **MITIGATED BY SCOPE** | STDIO/child process não está habilitado. |
| M0012-R5 | **OPEN — SUPPLY-CHAIN REVIEW PENDING** | Lockfile e feature graph por package inspecionados na CI, mas auditoria formal completa de licenças, advisories e SBOM ainda pendente. |
| M0012-R6 | **OPEN — BROWSER NOT IMPLEMENTED** | Perfil dedicado não existe; sessão pessoal permanece fora de escopo. |
| M0012-R7 | **MITIGATED WITH DISPATCHER GUARD** | Approval/fingerprint/revisão + policy local são validados para construir manifest; ToolRegistry comum bloqueia MCP; guard revalida no dispatch e rejeita stale/revogado antes do executor. Execução MCP continua desabilitada. |
| M0012-R8 | **PARTIALLY MITIGATED — RESIDUAL** | Runtime gerenciado, I/O fora do render thread, DNS deadline 5 s, gate de uma vaga e shutdown 250 ms. Resolver bloqueante pode continuar até retornar; sem cancelamento forçado. |

CI #1572 / run `51827529052` terminou 2/2 SUCCESS no HEAD `06cfc2c2df8701a7c1723a9dec16895aeda48f8a`; relatório `07_STATE/EVIDENCE/M0012/CI-RUN-51827529052-2026-12-25.md`. ACs M0012: **6/7 PASS**, AC-07 NOT_VERIFIED. Missão IN_PROGRESS.


## M0012 — reavaliação após CI #1577 e AC-07 (2026-12-25)

| ID | Estado atual | Evidência / residual |
|---|---|---|
| M0012-R1 | **MITIGATED FOR MCP METADATA ONLY** | Prompt injection em descrição permanece Pending/inutilizável; schemas remotos seguem subset fechado. Browser e execução remota não existem. Teste de injection revalidado no CI #1577. |
| M0012-R2 | **MITIGATED WITH RESIDUAL** | DNS validado/pinado ao socket, Host preservado, redirect/proxy off, TLS e timeouts testados. Resolver bloqueante do SO não pode ser abortado à força; gate global limita a uma vaga. |
| M0012-R3 | **MITIGATED BY SCOPE + EXPIRED-CHALLENGE NEGATIVE TEST** | DEC-020 exclui OAuth/bearer/credenciais. CI #1577 valida 401 com desafio Bearer `invalid_token`/token expirado; cliente falha fechado sem Authorization/Cookie e sem retry/refresh. Nenhum token real é enviado; lifecycle de autenticação continua não implementado e exige decisão própria. |
| M0012-R4 | **MITIGATED BY SCOPE** | STDIO/child process não está habilitado. |
| M0012-R5 | **OPEN — SUPPLY-CHAIN REVIEW PENDING** | Lockfile e feature graph por package inspecionados na CI, mas auditoria formal completa de licenças, advisories e SBOM ainda pendente. |
| M0012-R6 | **OPEN — BROWSER NOT IMPLEMENTED** | Perfil dedicado não existe; sessão pessoal permanece fora de escopo. |
| M0012-R7 | **MITIGATED WITH DISPATCHER GUARD** | Approval/fingerprint/revisão + policy local são validados para construir manifest; ToolRegistry comum bloqueia MCP; guard revalida no dispatch e rejeita stale/revogado antes do executor. Execução MCP continua desabilitada. |
| M0012-R8 | **PARTIALLY MITIGATED — RESIDUAL** | Runtime gerenciado, I/O fora do render thread, DNS deadline 5 s, gate de uma vaga e shutdown 250 ms. Resolver bloqueante pode continuar até retornar; sem cancelamento forçado. |

- CI #1577 / run `51832659455`: **2/2 SUCCESS**, HEAD `1a0a82943f717a9d26d911eafe9f09683620265c`; 361 testes workspace por target, Rustfmt, Clippy `-D warnings`, Release, smoke Ollama real x64 e artefato GUI Windows 11 inspecionado.
- AC-M0012-01..07: **7/7 PASS**. AC-07 é limitado ao tratamento fail-closed do desafio de token expirado; não implica OAuth/token lifecycle.
- M0012 permanece `IN_PROGRESS`; browser, execução remota e auditoria formal de supply chain continuam pendentes. B-008 permanece GATED.


## M0012 — revisão de prontidão de encerramento (2026-12-25)

- R1: mitigado apenas para metadados MCP; browser e conteúdo de página não cobertos.
- R2/R8: mitigados parcialmente; resolver OS bloqueante não pode ser cancelado à força. Deadline DNS 5 s, gate global de uma vaga e shutdown bounded limitam impacto; restante exige decisão de mitigação/aceitação explícita antes de `DONE`.
- R3: OAuth/bearer/credentials permanecem fora do primeiro slice por DEC-020; não alegar lifecycle de token.
- R4: STDIO/child process fora do escopo, não habilitado.
- R5: permanece OPEN até auditoria reproduzível de dependências transitivas, licenças/obrigações, advisories e SBOM.
- R6: permanece OPEN; browser isolado ausente. CR-0001 propõe transferir a entrega (não o requisito Must) para missão futura, aguardando aprovação.
- R7: mitigado para review/fingerprint/policy + guard Dispatcher; execução MCP continua negada.
- B-008 continua GATED; nenhum Sensitive/Destructive.

Relatório de saída: `07_STATE/EVIDENCE/M0012/CLOSEOUT-READINESS-2026-12-25.md`. Não declarar risco aceito por inferência.


## M0012 — atualização dos riscos após CI #1594 (2026-12-25)

| ID | Estado atual | Evidência / residual |
|---|---|---|
| M0012-R1 | **MITIGATED FOR MCP METADATA ONLY** | Metadados remotos continuam não confiáveis/Pending até revisão; a captura GUI confirma que o fixture permanece Disabled e sem conexão. Browser e conteúdo de página não estão cobertos. |
| M0012-R2 | **MITIGATED WITH RESIDUAL** | DNS validado/pinado, Host preservado, redirects/proxies off, TLS/timeouts testados. Resolver do SO via `ToSocketAddrs` continua bloqueante e não pode ser abortado à força; timeout 5 s, uma vaga global e shutdown 250 ms apenas limitam o impacto. |
| M0012-R3 | **MITIGATED BY SCOPE — AUTH NOT IMPLEMENTED** | DEC-020 exclui OAuth/bearer/credenciais reais. Teste 401 com desafio `invalid_token` falha fechado, sem Authorization/Cookie e sem retry/refresh; lifecycle de auth continua fora do escopo. |
| M0012-R4 | **MITIGATED BY SCOPE** | STDIO/child process não está habilitado. |
| M0012-R5 | **OPEN — AUDIT BLOCKED** | CI #1594: SBOMs CycloneDX 1.6 e upload PASS; `cargo audit --deny warnings` FAIL por RUSTSEC-2024-0436 (`paste 1.0.15`) e RUSTSEC-2026-0192 (`ttf-parser 0.25.1`). `paste` ausente do grafo normal/build Windows x64, mas continua no scan global Cargo.lock; `ttf-parser` aparece no grafo de produção. 25 metadados transitivos não-SPDX e quatro crates próprias sem `license` declarado mantêm revisão jurídica/licenças aberta. |
| M0012-R6 | **OPEN — BROWSER NOT IMPLEMENTED** | Perfil Browser dedicado isolado ainda não existe; sessão/cookies pessoais não podem ser usados. FR-014 segue Must; CR-0001 aguarda decisão. |
| M0012-R7 | **MITIGATED WITH DISPATCHER GUARD** | Approval/fingerprint/revisão + policy local são validados; guard revalida no dispatch e rejeita stale/revogado antes do executor. Execução MCP permanece desabilitada. |
| M0012-R8 | **PARTIALLY MITIGATED — RESIDUAL** | Runtime gerenciado, I/O fora do render thread, DNS deadline 5 s, gate de uma vaga e shutdown 250 ms. Resolver bloqueante pode continuar até retornar; não afirmar cancelamento forçado. |

- CI #1594 / run `51859224284`: Windows x64 e GUI **SUCCESS**; supply-chain **FAIL**. Evidência detalhada em `07_STATE/EVIDENCE/M0012/CI-RUN-51859224284-SUPPLY-CHAIN-2026-12-25.md`.
- Nenhum advisory foi ignorado ou aceito. Nenhuma licença foi atribuída ao produto por inferência. B-008 permanece GATED.

## M0012 — reavaliação do Browser e do runtime WebView2 (2026-12-28)

| ID | Estado atual | Evidência / residual |
|---|---|---|
| M0012-R2 | **MITIGATED WITH RESIDUAL** | Proxy HTTPS CONNECT com DNS pinning, validação de todos os endereços, rejeição de respostas mistas e socket conectado ao IP aprovado passaram nos testes integrados. Resolver do SO continua bloqueante e não pode ser abortado à força; deadline/gate global limitam o impacto, sem alegar cancelamento forçado. |
| M0012-R5 | **OPEN — LICENSE REVIEW** | CI #1714 passou RustSec audit e gerou quatro SBOMs CycloneDX 1.6; isso não fecha revisão de licenças/obrigações. Metadados de licença ausentes em crates Capri internos e expressões não normalizadas ainda exigem decisão/revisão. |
| M0012-R6 | **OPEN — FILE CHOOSER BLOCKS BROWSER NAVIGATION** | Perfil isolado, proxy, WebView2 real e cleanup foram exercitados. Porém WebView2 Evergreen 159.0.4402.78 emite evento legado `Page.fileChooserOpened` com `backendNodeId`, sem `type`; não comprova `mode: "cancel"` browser-process necessário para cobrir File System Access pickers. O runtime falha fechado e não navega. Evidência: `07_STATE/EVIDENCE/M0012/WEBVIEW2-FILE-CHOOSER-RUNTIME-BLOCKER-2026-12-28.md`, artefato CI #1714. |
| M0012-R8 | **PARTIALLY MITIGATED — RESIDUAL** | Runtime gerenciado, I/O fora do render thread, DNS deadline 5 s, gate global de uma vaga e shutdown 250 ms. Resolver bloqueante pode continuar até retornar; sem cancelamento forçado. |

CI #1714 / run `52326132352` no HEAD `c824fc218de9559fc01488f39286efad427ec3da`: Windows x64 SUCCESS; RustSec/SBOM SUCCESS; Windows 11 GUI FAILURE no gate de file chooser, com navegação bloqueada fail-closed. Não promover R6 nem a conclusão da M0012. PR #32 permanece Draft; main inalterada.


## M0012 — investigação de capability CDP e DNS nativo Windows (2026-12-28)

| ID | Estado | Evidência / residual |
|---|---|---|
| M0012-R2 | **PARTIALLY MITIGATED — RESIDUAL** | Resolver atual `ToSocketAddrs` continua bloqueante e não pode ser abortado à força. `rama-dns 0.5.0` foi avaliado como candidato nativo Windows `DnsQueryEx`, com `DnsCancelQuery`, timeout, limite de concorrência/rajada e testes de corrida. Não foi integrado: o grafo de dependências é substancial, os defaults são ilimitados e o parser interno coleta registros antes de expor a stream. `BoundedDnsResolver` não limita a alocação interna. Exigir revisão do lock/audit e limite real antes de adoção. |
| M0012-R6 | **OPEN — FILE CHOOSER CAPABILITY UNVERIFIED** | O runtime testado `159.0.4402.78` era o Stable mais recente em 21/12/2026. O evento da CI #1714 foi legado, mas não se pode atribuir causa ao número da versão: `cdproto v0.161.4` é binding Go, não versão Chromium. Commit `706995e` acrescenta handshake CDP que exige erro InvalidParams para `mode` inválido enviado com `enabled=false`, antes de ativação. A CI Windows ainda deve validar o handshake e o evento moderno. |
| M0012-R8 | **PARTIALLY MITIGATED — RESIDUAL** | A alternativa `DnsQueryEx` mostra lifecycle cancelável por callback, mas não foi integrada nem validada com NRPT/VPN/split DNS. Mantém-se o bloqueio do resolver atual e a necessidade de prova de shutdown/recursos. |

Evidências:
- `07_STATE/EVIDENCE/M0012/WEBVIEW2-FILE-CHOOSER-RUNTIME-BLOCKER-2026-12-28.md` — interpretação corrigida; runtime 159 Stable; handshake CDP em CI pendente.
- `07_STATE/EVIDENCE/M0012/WINDOWS-NATIVE-DNS-RESOLVER-REVIEW-2026-12-28.md` — avaliação fonte/versão/licença/API/dependências/cancelamento Rama DNS.

Não promover R2/R8 por leitura de upstream sem integração e testes Capri. Não promover R6 até o handshake e o evento real passarem nos dois ambientes Windows pertinentes. M0012 permanece IN_PROGRESS; PR #32 Draft; `main` inalterada.


## Atualização factual — Canary 162 / CI #52383561174 (2026-12-28)

- Branch de pesquisa isolada: `research/M0012-webview2-mode-handshake`; commit validado `6426ced30758ae7819e60ce1625ca05a8f3cc01d`.
- Runner Windows Server 2022 x64: Rust 1.100.1, MSVC x64 e Microsoft Edge Canary / WebView2 Preview Runtime `162.0.4482.0` instalados; assinatura Authenticode Microsoft validada. `cargo fmt --check`, Clippy `-D warnings`, testes do workspace e build Release passaram.
- O diagnóstico foi simplificado: não usa mais handshake com parâmetro inválido; envia o comando real `Page.setInterceptFileChooserDialog {"enabled":true,"mode":"cancel"}` e aciona um `input[type=file]` sintético.
- Marcador de capability: `page-enable=accepted`, `mode-cancel=accepted`, `probe=triggered`. Isso prova somente aceitação do comando e disparo do probe, não a aplicação do modo.
- Evento observado: `{"backendNodeId":2,"frameId":"AFDE141D3B49CC34A54A4E2FADD611CA","mode":"selectSingle"}`. O evento não contém `type` nem `requestId`, e contém `backendNodeId`; portanto permanece renderer/legado e não prova interceptação browser-process.
- Policy marker: `enabled=false`; trigger: `triggered=true`. O harness falhou deliberadamente em `scripts/dev/test-window-lifecycle.ps1:542`, encerrou o processo e não iniciou navegação ao destino. O screenshot mostra a shell Capri; o proxy só registrou tráfego de configuração `config.edge.skype.com:443`.
- Artefato CI: [capri-browser-mode-handshake-canary162 #18087646814](https://github.com/lmacrifilho-prog/Capri/actions/runs/52383561174/artifacts/18087646814), SHA-256 `d5be5e57113d369c1b1c43d6d2b1a4197f7d9a97b1ab5b245aa9d3acfd12f44c`.
- Conclusão: R6/FR-014-BROWSER continua OPEN/BLOCKED. Não inferir que o runtime suporta o modo a partir da resposta vazia do comando. Não habilitar navegação nem relaxar as asserções.
- Escopo restante: mesmo uma futura prova browser-process para HTML `input[type=file]` não fechará FSA sem probes individuais de `showOpenFilePicker`, `showSaveFilePicker` e `showDirectoryPicker` em contexto seguro e com user gesture.
- O branch integrado e a PR #32 não receberam código experimental. PR #32 permanece Draft/open/não mesclada; `main` continua `4940282a88f95b113654cf379df26d96cdd484f2`.

## Pesquisa DNS independente — estado de validação

- Branch: `research/M0012-dns-worker-bound`; código `b1728bfce958111599375fceb2043ca401586faa`; workflow dedicado acrescentado no commit `31bd78238628d3fa59d7686db24899c6a5aac2dc`.
- A alteração extrai o helper `run_bounded_dns_lookup` e acrescenta teste determinístico para verificar que um timeout do waiter não libera o único permit enquanto o worker `spawn_blocking` continua ativo; uma segunda resolução não inicia e a vaga só volta após o worker terminar.
- CI Windows x64 run `52384996971` estava em execução no último registro; não promover resultado nem reduzir R2/R8 até fmt/Clippy/test/build passarem e os testes serem inspecionados.
- O teste não afirma cancelamento do resolvedor do SO. O resolvedor atual continua sem cancelamento forçado; o objetivo é provar contenção de workers e evitar fan-out após timeout.

 
## Evidência complementar — contenção do worker DNS após timeout (2026-12-28)

- CI Windows x64: [run #52391503285](https://github.com/lmacrifilho-prog/Capri/actions/runs/52391503285), commit experimental 85abf345134205ac97d771bdbb39352a8ac170b6; conclusão **SUCCESS**.
- Rustfmt, Clippy com -D warnings, testes do workspace e Release build passaram com Rust 1.100.1/MSVC x64. A suíte de capri-infrastructure passou **136/136** testes; o caso novo dns_timeout_keeps_the_single_worker_permit_until_the_os_lookup_exits passou.
- O teste determinístico manteve o único permit ocupado enquanto o worker spawn_blocking aguardava liberação; uma segunda resolução não iniciou, o waiter expirou e, depois da liberação do primeiro worker, uma terceira chamada completou e o permit retornou ao estado disponível.
- A primeira execução [#52384996971](https://github.com/lmacrifilho-prog/Capri/actions/runs/52384996971) falhou apenas porque o worker bloqueante não iniciou dentro da janela curta do teste. A janela do sinal de inicialização foi ampliada para 10 s; a segunda execução passou.
- **Limite:** o teste usa um worker controlado por fixture. Ele comprova a posse do permit e evita fan-out de workers após timeout; não demonstra cancelamento de ToSocketAddrs, não força a interrupção do resolvedor do Windows e não substitui testes NRPT/VPN/split DNS ou de travamento real do resolver.
- Código permanece na branch isolada research/M0012-dns-worker-bound; nada dessa pesquisa foi integrado à PR #32. R2/R8 permanecem **PARTIALLY MITIGATED / RESIDUAL** até validação mais ampla e decisão sobre resolver cancelável.
- Evidência detalhada: 07_STATE/EVIDENCE/M0012/DNS-WORKER-BOUND-PROOF-2026-12-28.md.


## Atualização M0012 — 2026-12-29

- A contenção DNS após timeout foi testada isoladamente em Windows x64 (CI #52391503285) e integrada à PR #32 no commit `f41fdf669ec8fdd0480bdb1e4eec29b6e609cd49`. O teste mantém o único permit dentro do worker, impede um segundo worker enquanto o primeiro permanece ativo e demonstra recuperação após liberação. Limite mantido: não cancela `ToSocketAddrs` à força.
- Evidência: `07_STATE/EVIDENCE/M0012/DNS-WORKER-BOUND-2026-12-29.md`.
- CI integrada atual #52527845417 e feature graph #52527845515 ainda em andamento na última consulta. Nenhum risco foi fechado com base apenas no teste isolado.
- R2 permanece `MITIGATED WITH RESIDUAL`; R8 `PARTIALLY MITIGATED — RESIDUAL`; R5 `OPEN` pela licença dos quatro pacotes Capri; R6/Browser `OPEN/BLOCKED`.


## M0012 — atualização dos riscos após CI Canary 162 / #52565732733 (2026-12-29)

| ID | Estado | Evidência / residual |
|---|---|---|
| M0012-R2 | **MITIGATED WITH RESIDUAL** | `run_bounded_dns_lookup` mantém o permit único dentro do worker bloqueante após timeout, impede fan-out e libera a vaga após retorno do worker. `ToSocketAddrs` ainda não pode ser cancelado à força. |
| M0012-R5 | **OPEN — LICENSE DECISION PENDING** | RustSec/SBOM passam; faltam decisões explícitas do titular para `capri-desktop`, `capri-domain`, `capri-application` e `capri-infrastructure`. Não inferir licenças. |
| M0012-R6 | **OPEN — STABLE / WINDOWS 11 VALIDATION BLOCKED** | Canary/WebView2 Preview 162.0.4494.0 em Windows Server 2022 x64 emitiu evento browser-process `type=openFile`, sem IDs de renderer, e cancelou os três FSA pickers (`AbortError`). CI #52565732733. A CI integrada #1752 ainda falha no Windows 11 ARM64 com Evergreen (`enabled=false`). Falta validar Preview x64 em Windows 11 ARM64 e comprovar caminho seguro para Evergreen/Stable de produção. |
| M0012-R8 | **PARTIALLY MITIGATED — RESIDUAL** | Deadline DNS, permit único, shutdown limitado e contenção do worker reduzem impacto/fan-out. O resolver do sistema pode permanecer bloqueado até retornar; sem cancelamento forçado e sem prova NRPT/VPN/split DNS. |

Evidência: `07_STATE/EVIDENCE/M0012/CI-RUN-52565732733-CANARY162-FSA-PICKERS-2026-12-29.md`, artifact #18165615174. R6 permanece OPEN; nenhum gate foi afrouxado. CR-0001 DRAFT/AWAITING HUMAN DECISION; FR-014 Must; B-008 GATED. PR #32 Draft; `main` inalterada.

## M0012 — atualização runtime WebView2 / DNS answer bound (2026-12-30)

| ID | Estado atual | Evidência / residual |
|---|---|---|
| M0012-R2 | MITIGATED WITH RESIDUAL | PR #32 inclui limite de 32 respostas DNS únicas antes da construção do cliente MCP. CI isolada #52578593773 passou fmt, Clippy, workspace tests e Release; o job x64 integrado também passou. O resolver do SO continua síncrono/bloqueante; a alteração não prova cancelamento de ToSocketAddrs, NRPT/VPN/split DNS ou ausência de travamento real. |
| M0012-R5 | OPEN — LICENSE DECISION PENDING | RustSec/SBOM passaram na CI integrada #52580734603; quatro crates Capri permanecem sem license declarado. Nenhuma licença foi atribuída por inferência. |
| M0012-R6 | OPEN — PRODUCTION RUNTIME BLOCKED | Stable 159.0.4402.78 (x64 em Windows Server 2022 e x64 em host Windows 11 ARM64) e Beta 160.0.4443.35 ARM64 não anunciam mode no schema CDP incorporado. Dev 161/Canary 162 anunciam mode=cancel; os primeiros FSA probes exigiram revalidação porque o observador também configurava o modo. CIs app-owned #52841866580 (Stable legacy cancel) e #52842141250 (Dev 161 modern) estavam QUEUED; nenhum PASS de produção. A CI integrada #52580734603 falhou fechada em enabled=false e não iniciou navegação. |
| M0012-R8 | PARTIALLY MITIGATED — RESIDUAL | Limite de respostas DNS, deadline, gate de worker e shutdown limitado reduzem alocação/fan-out. Não interrompem o resolver do sistema; sem cancelamento forçado e sem validação NRPT/VPN/split DNS. |

Evidência consolidada: 07_STATE/EVIDENCE/M0012/WEBVIEW2-RUNTIME-MATRIX-AND-FSA-EVIDENCE-2026-12-30.md. Não promover R6, R2, R5 ou R8 além dos estados descritos. PR #32 Draft/open/não mesclada; CR-0001 continua aguardando decisão humana; main inalterada.


## Atualização M0012 — DNS compartilhado e revalidação WebView2 / 2026-12-30

| ID | Estado atual | Evidência / residual |
|---|---|---|
| M0012-R2 | **MITIGATED WITH RESIDUAL** | Browser proxy e MCP Streamable HTTP usam o mesmo singleton DNS com um permit por processo. O worker bloqueante retém o permit após timeout; teste global cobre exclusão mútua entre consumidores e testes Browser cobrem vazio/dedup/32/33. O resolvedor do SO não pode ser cancelado à força e o limite 32 é aplicado depois da chamada nativa; um worker preso retém o slot. CI do HEAD #52870521707 ainda em execução. |
| M0012-R5 | **OPEN — LICENSE DECISION PENDING** | RustSec cargo audit --deny warnings e quatro SBOMs CycloneDX 1.6 passaram no snapshot com zbus 6.11.1; Windows x64/AVIF ainda em validação para o mesmo lockfile. Quatro crates Capri continuam sem license; nenhuma licença foi presumida. |
| M0012-R6 | **OPEN — PRODUCTION RUNTIME BLOCKED** | Canary/Preview 162 passou no Windows 11 ARM64 nativo #52853293665, mas Stable 159 não expõe mode no schema observado. Experimento Stable cancel=true anterior #52852566002 não atingiu o probe devido a Rustfmt; revalidação #52870849641 em execução. Chromium upstream documenta a separação entre legacy renderer cancel e mode=cancel browser-process; compatibilidade precisa ser provada no runtime efetivo. |
| M0012-R8 | **PARTIALLY MITIGATED — RESIDUAL** | Gate global evita fan-out de resoluções e limita a concorrência a um worker. Isso pode causar starvation enquanto um resolver nativo estiver preso; não há cancelamento forçado nem prova NRPT/VPN/split DNS. |

Referências: CI #52870521707 (PR head 64885e35), feature graph #52870521647, Canary ARM64 #52853293665, zbus remediation #52869045330. Não promover R2/R5/R6/R8 para PASS sem evidência adicional e decisão aplicável.
# Registro de riscos vivo — Capri

**Atualizado:** 2026-12-22 (America/Sao_Paulo)  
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


## M0012 — riscos iniciais de integração externa (2026-12-24)

| ID | Risco | Prob. | Impacto | Mitigação/controle inicial | Estado |
|---|---|---|---|---|---|
| M0012-R1 | Prompt injection/tool poisoning de servidor ou página remota | Alta | Crítico | Conteúdo externo como dado; tool/schema snapshot revisável; policy backend obrigatória | OPEN |
| M0012-R2 | SSRF, DNS rebinding, redirects e validação TLS insuficiente | Média | Crítico | HTTPS, origin allowlist, bloqueio de IP privado por padrão, redirects desabilitados, timeout e limite de corpo | OPEN |
| M0012-R3 | Roubo/pass-through de token ou confused deputy OAuth | Média | Crítico | Token por servidor/audience, validação resource/issuer, sem token passthrough, credencial no SO | OPEN |
| M0012-R4 | STDIO inicia executável local com privilégios Capri | Média | Crítico | Fora do primeiro slice; comando exato, proveniência, consentimento e sandbox exigidos | MITIGATED BY SCOPE |
| M0012-R5 | Dependência MCP amplia runtime ou introduz crate não mantido | Média | Alto | Auditar rmcp feature graph, Tokio, chrono/OAuth, MSRV, licenças e advisories | OPEN |
| M0012-R6 | Integração herda cookies/sessão do browser pessoal | Média | Crítico | Perfil dedicado e vazio; sem senha/extensão/cookies/downloads por padrão | OPEN |
| M0012-R7 | Mudança remota de schema reaproveita approval antigo | Média | Alto | Snapshot hash/schema/version; invalidar catálogo e approvals na mudança | OPEN |

Fonte inicial: `07_STATE/EVIDENCE/M0012/SCOPE-AND-THREAT-REVIEW-2026-12-24.md`. Os riscos ainda não foram validados por implementação/testes.


## M0012 — revisão dos riscos após registry local (2026-12-24)

- O primeiro slice persiste apenas metadados Disabled/Revoked sob ACL privada existente; tokens/schemas/results não são persistidos.
- M0012-R2 permanece OPEN: parser de URL não resolve DNS e não impede destino HTTPS que resolva para loopback/privado/link-local; nenhuma conexão existe. O futuro transporte deve resolver/revalidar IP, origin, redirects e TLS antes de enviar qualquer request.
- M0012-R3 permanece OPEN: OAuth/segredos ainda não implementados; nenhum token é armazenado ou enviado.
- M0012-R6 permanece OPEN: browser/isolated profile não implementados.
- R1/R7 permanecem OPEN: não há catálogo remoto, snapshot de capabilities/schema nem mecanismo de invalidar approvals por mudança remota.


## M0012 — validação CI #1228 (2026-12-24)

A CI #1228 / run `51631009468` terminou 2/2 SUCCESS no HEAD `5277ef69fd32baa4185a94e1cd94e35c0c317a58`; logs e artefato gráfico foram inspecionados. Isso valida o primeiro slice de registry local e o smoke geral da aplicação, não os riscos de conexão remota. **M0012-R1, R2, R3, R5, R6 e R7 permanecem OPEN; R4 permanece MITIGATED BY SCOPE.** Não alterar severidade/estado apenas por CI verde. Relatório: `07_STATE/EVIDENCE/M0012/CI-RUN-51631009468-2026-12-24.md`.

## M0012 — atualização após seleção de Streamable HTTP (2026-12-24)

- M0012-R2 permanece OPEN. Agora existe helper de política que rejeita DNS vazio, conjuntos mistos e endereços privados/especiais, mas não há resolver/conector ligado ao helper. O requisito de segurança é validar todos os IPs e fixar os mesmos endereços no socket (resolve_to_addrs); DNS rebinding ainda não está mitigado ponta a ponta.
- M0012-R5 permanece OPEN. RMCP 3.17.0 e seu feature set mínimo foram pesquisados na documentação oficial; ainda faltam lockfile regenerado, grafo transitivo real, validação MSRV/licenças/advisories na CI da Capri.
- M0012-R1/R7 permanecem OPEN. Catálogo remoto, revisão humana, snapshot e invalidação de approval ainda não foram implementados. Conteúdo remoto não pode influir em policy.
- M0012-R3 permanece OPEN: OAuth/segredos não implementados; nenhuma credencial será usada no primeiro protótipo.
- M0012-R6 permanece OPEN: browser isolado não implementado; perfil pessoal está fora de escopo.
- M0012-R8 — runtime Tokio versus ciclo de vida GPUI: runtime/threads podem bloquear UI, vazar worker ou não encerrar conexões corretamente. Mitigação: runtime de backend único e gerenciado, cancelamento/shutdown testados; sem runtime por chamada; nenhuma rede no render thread. Estado OPEN.


## M0012 — reavaliação após CI #1565 (2026-12-25)

| ID | Estado | Evidência / residual |
|---|---|---|
| M0012-R1 | MITIGATED FOR MCP METADATA ONLY | Prompt injection em descrição permanece Pending/inutilizável; schemas remotos são limitados/fail-closed. Browser e execução remota seguem fora do slice. |
| M0012-R2 | MITIGATED WITH RESIDUAL | DNS validado/pinado, Host preservado, redirects/proxies off, TLS e timeouts testados. Não há simulação completa de autoridade DNS maliciosa. Resolver ToSocketAddrs bloqueante não é abortável à força; gate global limita a uma vaga. |
| M0012-R3 | MITIGATED BY SCOPE — AUTH NOT IMPLEMENTED | DEC-020 não permite OAuth/bearer/credenciais. 401 falha sem pass-through. Auth futura exige decisão e lifecycle/secrets tests próprios. |
| M0012-R4 | MITIGATED BY SCOPE | STDIO/child process fora do primeiro slice. |
| M0012-R5 | **OPEN — AUDIT BLOCKED** | CI #1588 gerou/validou 4 SBOMs CycloneDX 1.6, mas `cargo audit --deny warnings` negou RUSTSEC-2024-0436 (`paste 1.0.15`, unmaintained) e RUSTSEC-2026-0192 (`ttf-parser 0.25.1`, unmaintained). 25 ocorrências de metadados transitivos sem expressão SPDX e 4 crates Capri sem licença declarada; grafo efetivo Windows e notices ainda pendentes. Evidência: `07_STATE/EVIDENCE/M0012/CI-RUN-51857840875-SUPPLY-CHAIN-2026-12-25.md`. Nenhum advisory foi ignorado; licença do produto não presumida. |
| M0012-R6 | OPEN — BROWSER NOT IMPLEMENTED | Perfil dedicado ainda não existe; nunca usar sessão pessoal. |
| M0012-R7 | MITIGATED WITH EVIDENCE | Fingerprint/revisão invalidam approval e policy após refresh/alteração/revogação; integração final ToolDispatcher pendente (AC-02). |
| M0012-R8 | PARTIALLY MITIGATED — RESIDUAL | Runtime único, I/O fora do render thread, DNS deadline 5 s, gate uma vaga, shutdown 250 ms. Resolver bloqueante pode continuar até retornar; não afirmar cancelamento forçado. |

CI #1565 / run `51790390208` terminou 2/2 SUCCESS no HEAD `cc17f9a96cab2f7c22298982a71eb0877ff44a04`; relatório em `07_STATE/EVIDENCE/M0012/CI-RUN-51790390208-2026-12-25.md`. ACs M0012: 5/7 PASS; AC-02 e AC-07 permanecem NOT_VERIFIED. Missão IN_PROGRESS.


## M0012 — reavaliação após CI #1572 e registro guardado no Dispatcher (2026-12-25)

| ID | Estado atual | Evidência / residual |
|---|---|---|
| M0012-R1 | **MITIGATED FOR MCP METADATA ONLY** | Descrições hostis continuam Pending/inutilizáveis; schema remoto segue subset fechado. Browser e execução remota não existem. |
| M0012-R2 | **MITIGATED WITH RESIDUAL** | DNS validado/pinado ao socket, Host preservado, redirect/proxy off, TLS e timeouts testados no CI. Sem teste end-to-end de autoridade DNS maliciosa; resolver bloqueante do SO não pode ser abortado à força; gate global limita a uma vaga. |
| M0012-R3 | **MITIGATED BY SCOPE — AUTH NOT IMPLEMENTED** | DEC-020 exclui OAuth/bearer/credenciais; HTTP 401 falha sem pass-through. Não há tokens/segredos. Auth futura exige decisão e testes de expiração/refresh. |
| M0012-R4 | **MITIGATED BY SCOPE** | STDIO/child process não está habilitado. |
| M0012-R5 | **OPEN — SUPPLY-CHAIN REVIEW PENDING** | Lockfile e feature graph por package inspecionados na CI, mas auditoria formal completa de licenças, advisories e SBOM ainda pendente. |
| M0012-R6 | **OPEN — BROWSER NOT IMPLEMENTED** | Perfil dedicado não existe; sessão pessoal permanece fora de escopo. |
| M0012-R7 | **MITIGATED WITH DISPATCHER GUARD** | Approval/fingerprint/revisão + policy local são validados para construir manifest; ToolRegistry comum bloqueia MCP; guard revalida no dispatch e rejeita stale/revogado antes do executor. Execução MCP continua desabilitada. |
| M0012-R8 | **PARTIALLY MITIGATED — RESIDUAL** | Runtime gerenciado, I/O fora do render thread, DNS deadline 5 s, gate de uma vaga e shutdown 250 ms. Resolver bloqueante pode continuar até retornar; sem cancelamento forçado. |

CI #1572 / run `51827529052` terminou 2/2 SUCCESS no HEAD `06cfc2c2df8701a7c1723a9dec16895aeda48f8a`; relatório `07_STATE/EVIDENCE/M0012/CI-RUN-51827529052-2026-12-25.md`. ACs M0012: **6/7 PASS**, AC-07 NOT_VERIFIED. Missão IN_PROGRESS.


## M0012 — reavaliação após CI #1577 e AC-07 (2026-12-25)

| ID | Estado atual | Evidência / residual |
|---|---|---|
| M0012-R1 | **MITIGATED FOR MCP METADATA ONLY** | Prompt injection em descrição permanece Pending/inutilizável; schemas remotos seguem subset fechado. Browser e execução remota não existem. Teste de injection revalidado no CI #1577. |
| M0012-R2 | **MITIGATED WITH RESIDUAL** | DNS validado/pinado ao socket, Host preservado, redirect/proxy off, TLS e timeouts testados. Resolver bloqueante do SO não pode ser abortado à força; gate global limita a uma vaga. |
| M0012-R3 | **MITIGATED BY SCOPE + EXPIRED-CHALLENGE NEGATIVE TEST** | DEC-020 exclui OAuth/bearer/credenciais. CI #1577 valida 401 com desafio Bearer `invalid_token`/token expirado; cliente falha fechado sem Authorization/Cookie e sem retry/refresh. Nenhum token real é enviado; lifecycle de autenticação continua não implementado e exige decisão própria. |
| M0012-R4 | **MITIGATED BY SCOPE** | STDIO/child process não está habilitado. |
| M0012-R5 | **OPEN — SUPPLY-CHAIN REVIEW PENDING** | Lockfile e feature graph por package inspecionados na CI, mas auditoria formal completa de licenças, advisories e SBOM ainda pendente. |
| M0012-R6 | **OPEN — BROWSER NOT IMPLEMENTED** | Perfil dedicado não existe; sessão pessoal permanece fora de escopo. |
| M0012-R7 | **MITIGATED WITH DISPATCHER GUARD** | Approval/fingerprint/revisão + policy local são validados para construir manifest; ToolRegistry comum bloqueia MCP; guard revalida no dispatch e rejeita stale/revogado antes do executor. Execução MCP continua desabilitada. |
| M0012-R8 | **PARTIALLY MITIGATED — RESIDUAL** | Runtime gerenciado, I/O fora do render thread, DNS deadline 5 s, gate de uma vaga e shutdown 250 ms. Resolver bloqueante pode continuar até retornar; sem cancelamento forçado. |

- CI #1577 / run `51832659455`: **2/2 SUCCESS**, HEAD `1a0a82943f717a9d26d911eafe9f09683620265c`; 361 testes workspace por target, Rustfmt, Clippy `-D warnings`, Release, smoke Ollama real x64 e artefato GUI Windows 11 inspecionado.
- AC-M0012-01..07: **7/7 PASS**. AC-07 é limitado ao tratamento fail-closed do desafio de token expirado; não implica OAuth/token lifecycle.
- M0012 permanece `IN_PROGRESS`; browser, execução remota e auditoria formal de supply chain continuam pendentes. B-008 permanece GATED.


## M0012 — revisão de prontidão de encerramento (2026-12-25)

- R1: mitigado apenas para metadados MCP; browser e conteúdo de página não cobertos.
- R2/R8: mitigados parcialmente; resolver OS bloqueante não pode ser cancelado à força. Deadline DNS 5 s, gate global de uma vaga e shutdown bounded limitam impacto; restante exige decisão de mitigação/aceitação explícita antes de `DONE`.
- R3: OAuth/bearer/credentials permanecem fora do primeiro slice por DEC-020; não alegar lifecycle de token.
- R4: STDIO/child process fora do escopo, não habilitado.
- R5: permanece OPEN até auditoria reproduzível de dependências transitivas, licenças/obrigações, advisories e SBOM.
- R6: permanece OPEN; browser isolado ausente. CR-0001 propõe transferir a entrega (não o requisito Must) para missão futura, aguardando aprovação.
- R7: mitigado para review/fingerprint/policy + guard Dispatcher; execução MCP continua negada.
- B-008 continua GATED; nenhum Sensitive/Destructive.

Relatório de saída: `07_STATE/EVIDENCE/M0012/CLOSEOUT-READINESS-2026-12-25.md`. Não declarar risco aceito por inferência.


## M0012 — atualização dos riscos após CI #1594 (2026-12-25)

| ID | Estado atual | Evidência / residual |
|---|---|---|
| M0012-R1 | **MITIGATED FOR MCP METADATA ONLY** | Metadados remotos continuam não confiáveis/Pending até revisão; a captura GUI confirma que o fixture permanece Disabled e sem conexão. Browser e conteúdo de página não estão cobertos. |
| M0012-R2 | **MITIGATED WITH RESIDUAL** | DNS validado/pinado, Host preservado, redirects/proxies off, TLS/timeouts testados. Resolver do SO via `ToSocketAddrs` continua bloqueante e não pode ser abortado à força; timeout 5 s, uma vaga global e shutdown 250 ms apenas limitam o impacto. |
| M0012-R3 | **MITIGATED BY SCOPE — AUTH NOT IMPLEMENTED** | DEC-020 exclui OAuth/bearer/credenciais reais. Teste 401 com desafio `invalid_token` falha fechado, sem Authorization/Cookie e sem retry/refresh; lifecycle de auth continua fora do escopo. |
| M0012-R4 | **MITIGATED BY SCOPE** | STDIO/child process não está habilitado. |
| M0012-R5 | **OPEN — AUDIT BLOCKED** | CI #1594: SBOMs CycloneDX 1.6 e upload PASS; `cargo audit --deny warnings` FAIL por RUSTSEC-2024-0436 (`paste 1.0.15`) e RUSTSEC-2026-0192 (`ttf-parser 0.25.1`). `paste` ausente do grafo normal/build Windows x64, mas continua no scan global Cargo.lock; `ttf-parser` aparece no grafo de produção. 25 metadados transitivos não-SPDX e quatro crates próprias sem `license` declarado mantêm revisão jurídica/licenças aberta. |
| M0012-R6 | **OPEN — BROWSER NOT IMPLEMENTED** | Perfil Browser dedicado isolado ainda não existe; sessão/cookies pessoais não podem ser usados. FR-014 segue Must; CR-0001 aguarda decisão. |
| M0012-R7 | **MITIGATED WITH DISPATCHER GUARD** | Approval/fingerprint/revisão + policy local são validados; guard revalida no dispatch e rejeita stale/revogado antes do executor. Execução MCP permanece desabilitada. |
| M0012-R8 | **PARTIALLY MITIGATED — RESIDUAL** | Runtime gerenciado, I/O fora do render thread, DNS deadline 5 s, gate de uma vaga e shutdown 250 ms. Resolver bloqueante pode continuar até retornar; não afirmar cancelamento forçado. |

- CI #1594 / run `51859224284`: Windows x64 e GUI **SUCCESS**; supply-chain **FAIL**. Evidência detalhada em `07_STATE/EVIDENCE/M0012/CI-RUN-51859224284-SUPPLY-CHAIN-2026-12-25.md`.
- Nenhum advisory foi ignorado ou aceito. Nenhuma licença foi atribuída ao produto por inferência. B-008 permanece GATED.

## M0012 — reavaliação do Browser e do runtime WebView2 (2026-12-28)

| ID | Estado atual | Evidência / residual |
|---|---|---|
| M0012-R2 | **MITIGATED WITH RESIDUAL** | Proxy HTTPS CONNECT com DNS pinning, validação de todos os endereços, rejeição de respostas mistas e socket conectado ao IP aprovado passaram nos testes integrados. Resolver do SO continua bloqueante e não pode ser abortado à força; deadline/gate global limitam o impacto, sem alegar cancelamento forçado. |
| M0012-R5 | **OPEN — LICENSE REVIEW** | CI #1714 passou RustSec audit e gerou quatro SBOMs CycloneDX 1.6; isso não fecha revisão de licenças/obrigações. Metadados de licença ausentes em crates Capri internos e expressões não normalizadas ainda exigem decisão/revisão. |
| M0012-R6 | **OPEN — FILE CHOOSER BLOCKS BROWSER NAVIGATION** | Perfil isolado, proxy, WebView2 real e cleanup foram exercitados. Porém WebView2 Evergreen 159.0.4402.78 emite evento legado `Page.fileChooserOpened` com `backendNodeId`, sem `type`; não comprova `mode: "cancel"` browser-process necessário para cobrir File System Access pickers. O runtime falha fechado e não navega. Evidência: `07_STATE/EVIDENCE/M0012/WEBVIEW2-FILE-CHOOSER-RUNTIME-BLOCKER-2026-12-28.md`, artefato CI #1714. |
| M0012-R8 | **PARTIALLY MITIGATED — RESIDUAL** | Runtime gerenciado, I/O fora do render thread, DNS deadline 5 s, gate global de uma vaga e shutdown 250 ms. Resolver bloqueante pode continuar até retornar; sem cancelamento forçado. |

CI #1714 / run `52326132352` no HEAD `c824fc218de9559fc01488f39286efad427ec3da`: Windows x64 SUCCESS; RustSec/SBOM SUCCESS; Windows 11 GUI FAILURE no gate de file chooser, com navegação bloqueada fail-closed. Não promover R6 nem a conclusão da M0012. PR #32 permanece Draft; main inalterada.


## M0012 — investigação de capability CDP e DNS nativo Windows (2026-12-28)

| ID | Estado | Evidência / residual |
|---|---|---|
| M0012-R2 | **PARTIALLY MITIGATED — RESIDUAL** | Resolver atual `ToSocketAddrs` continua bloqueante e não pode ser abortado à força. `rama-dns 0.5.0` foi avaliado como candidato nativo Windows `DnsQueryEx`, com `DnsCancelQuery`, timeout, limite de concorrência/rajada e testes de corrida. Não foi integrado: o grafo de dependências é substancial, os defaults são ilimitados e o parser interno coleta registros antes de expor a stream. `BoundedDnsResolver` não limita a alocação interna. Exigir revisão do lock/audit e limite real antes de adoção. |
| M0012-R6 | **OPEN — FILE CHOOSER CAPABILITY UNVERIFIED** | O runtime testado `159.0.4402.78` era o Stable mais recente em 21/12/2026. O evento da CI #1714 foi legado, mas não se pode atribuir causa ao número da versão: `cdproto v0.161.4` é binding Go, não versão Chromium. Commit `706995e` acrescenta handshake CDP que exige erro InvalidParams para `mode` inválido enviado com `enabled=false`, antes de ativação. A CI Windows ainda deve validar o handshake e o evento moderno. |
| M0012-R8 | **PARTIALLY MITIGATED — RESIDUAL** | A alternativa `DnsQueryEx` mostra lifecycle cancelável por callback, mas não foi integrada nem validada com NRPT/VPN/split DNS. Mantém-se o bloqueio do resolver atual e a necessidade de prova de shutdown/recursos. |

Evidências:
- `07_STATE/EVIDENCE/M0012/WEBVIEW2-FILE-CHOOSER-RUNTIME-BLOCKER-2026-12-28.md` — interpretação corrigida; runtime 159 Stable; handshake CDP em CI pendente.
- `07_STATE/EVIDENCE/M0012/WINDOWS-NATIVE-DNS-RESOLVER-REVIEW-2026-12-28.md` — avaliação fonte/versão/licença/API/dependências/cancelamento Rama DNS.

Não promover R2/R8 por leitura de upstream sem integração e testes Capri. Não promover R6 até o handshake e o evento real passarem nos dois ambientes Windows pertinentes. M0012 permanece IN_PROGRESS; PR #32 Draft; `main` inalterada.


## Atualização factual — Canary 162 / CI #52383561174 (2026-12-28)

- Branch de pesquisa isolada: `research/M0012-webview2-mode-handshake`; commit validado `6426ced30758ae7819e60ce1625ca05a8f3cc01d`.
- Runner Windows Server 2022 x64: Rust 1.100.1, MSVC x64 e Microsoft Edge Canary / WebView2 Preview Runtime `162.0.4482.0` instalados; assinatura Authenticode Microsoft validada. `cargo fmt --check`, Clippy `-D warnings`, testes do workspace e build Release passaram.
- O diagnóstico foi simplificado: não usa mais handshake com parâmetro inválido; envia o comando real `Page.setInterceptFileChooserDialog {"enabled":true,"mode":"cancel"}` e aciona um `input[type=file]` sintético.
- Marcador de capability: `page-enable=accepted`, `mode-cancel=accepted`, `probe=triggered`. Isso prova somente aceitação do comando e disparo do probe, não a aplicação do modo.
- Evento observado: `{"backendNodeId":2,"frameId":"AFDE141D3B49CC34A54A4E2FADD611CA","mode":"selectSingle"}`. O evento não contém `type` nem `requestId`, e contém `backendNodeId`; portanto permanece renderer/legado e não prova interceptação browser-process.
- Policy marker: `enabled=false`; trigger: `triggered=true`. O harness falhou deliberadamente em `scripts/dev/test-window-lifecycle.ps1:542`, encerrou o processo e não iniciou navegação ao destino. O screenshot mostra a shell Capri; o proxy só registrou tráfego de configuração `config.edge.skype.com:443`.
- Artefato CI: [capri-browser-mode-handshake-canary162 #18087646814](https://github.com/lmacrifilho-prog/Capri/actions/runs/52383561174/artifacts/18087646814), SHA-256 `d5be5e57113d369c1b1c43d6d2b1a4197f7d9a97b1ab5b245aa9d3acfd12f44c`.
- Conclusão: R6/FR-014-BROWSER continua OPEN/BLOCKED. Não inferir que o runtime suporta o modo a partir da resposta vazia do comando. Não habilitar navegação nem relaxar as asserções.
- Escopo restante: mesmo uma futura prova browser-process para HTML `input[type=file]` não fechará FSA sem probes individuais de `showOpenFilePicker`, `showSaveFilePicker` e `showDirectoryPicker` em contexto seguro e com user gesture.
- O branch integrado e a PR #32 não receberam código experimental. PR #32 permanece Draft/open/não mesclada; `main` continua `4940282a88f95b113654cf379df26d96cdd484f2`.

## Pesquisa DNS independente — estado de validação

- Branch: `research/M0012-dns-worker-bound`; código `b1728bfce958111599375fceb2043ca401586faa`; workflow dedicado acrescentado no commit `31bd78238628d3fa59d7686db24899c6a5aac2dc`.
- A alteração extrai o helper `run_bounded_dns_lookup` e acrescenta teste determinístico para verificar que um timeout do waiter não libera o único permit enquanto o worker `spawn_blocking` continua ativo; uma segunda resolução não inicia e a vaga só volta após o worker terminar.
- CI Windows x64 run `52384996971` estava em execução no último registro; não promover resultado nem reduzir R2/R8 até fmt/Clippy/test/build passarem e os testes serem inspecionados.
- O teste não afirma cancelamento do resolvedor do SO. O resolvedor atual continua sem cancelamento forçado; o objetivo é provar contenção de workers e evitar fan-out após timeout.

 
## Evidência complementar — contenção do worker DNS após timeout (2026-12-28)

- CI Windows x64: [run #52391503285](https://github.com/lmacrifilho-prog/Capri/actions/runs/52391503285), commit experimental 85abf345134205ac97d771bdbb39352a8ac170b6; conclusão **SUCCESS**.
- Rustfmt, Clippy com -D warnings, testes do workspace e Release build passaram com Rust 1.100.1/MSVC x64. A suíte de capri-infrastructure passou **136/136** testes; o caso novo dns_timeout_keeps_the_single_worker_permit_until_the_os_lookup_exits passou.
- O teste determinístico manteve o único permit ocupado enquanto o worker spawn_blocking aguardava liberação; uma segunda resolução não iniciou, o waiter expirou e, depois da liberação do primeiro worker, uma terceira chamada completou e o permit retornou ao estado disponível.
- A primeira execução [#52384996971](https://github.com/lmacrifilho-prog/Capri/actions/runs/52384996971) falhou apenas porque o worker bloqueante não iniciou dentro da janela curta do teste. A janela do sinal de inicialização foi ampliada para 10 s; a segunda execução passou.
- **Limite:** o teste usa um worker controlado por fixture. Ele comprova a posse do permit e evita fan-out de workers após timeout; não demonstra cancelamento de ToSocketAddrs, não força a interrupção do resolvedor do Windows e não substitui testes NRPT/VPN/split DNS ou de travamento real do resolver.
- Código permanece na branch isolada research/M0012-dns-worker-bound; nada dessa pesquisa foi integrado à PR #32. R2/R8 permanecem **PARTIALLY MITIGATED / RESIDUAL** até validação mais ampla e decisão sobre resolver cancelável.
- Evidência detalhada: 07_STATE/EVIDENCE/M0012/DNS-WORKER-BOUND-PROOF-2026-12-28.md.


## Atualização M0012 — 2026-12-29

- A contenção DNS após timeout foi testada isoladamente em Windows x64 (CI #52391503285) e integrada à PR #32 no commit `f41fdf669ec8fdd0480bdb1e4eec29b6e609cd49`. O teste mantém o único permit dentro do worker, impede um segundo worker enquanto o primeiro permanece ativo e demonstra recuperação após liberação. Limite mantido: não cancela `ToSocketAddrs` à força.
- Evidência: `07_STATE/EVIDENCE/M0012/DNS-WORKER-BOUND-2026-12-29.md`.
- CI integrada atual #52527845417 e feature graph #52527845515 ainda em andamento na última consulta. Nenhum risco foi fechado com base apenas no teste isolado.
- R2 permanece `MITIGATED WITH RESIDUAL`; R8 `PARTIALLY MITIGATED — RESIDUAL`; R5 `OPEN` pela licença dos quatro pacotes Capri; R6/Browser `OPEN/BLOCKED`.


## M0012 — atualização dos riscos após CI Canary 162 / #52565732733 (2026-12-29)

| ID | Estado | Evidência / residual |
|---|---|---|
| M0012-R2 | **MITIGATED WITH RESIDUAL** | `run_bounded_dns_lookup` mantém o permit único dentro do worker bloqueante após timeout, impede fan-out e libera a vaga após retorno do worker. `ToSocketAddrs` ainda não pode ser cancelado à força. |
| M0012-R5 | **OPEN — LICENSE DECISION PENDING** | RustSec/SBOM passam; faltam decisões explícitas do titular para `capri-desktop`, `capri-domain`, `capri-application` e `capri-infrastructure`. Não inferir licenças. |
| M0012-R6 | **OPEN — STABLE / WINDOWS 11 VALIDATION BLOCKED** | Canary/WebView2 Preview 162.0.4494.0 em Windows Server 2022 x64 emitiu evento browser-process `type=openFile`, sem IDs de renderer, e cancelou os três FSA pickers (`AbortError`). CI #52565732733. A CI integrada #1752 ainda falha no Windows 11 ARM64 com Evergreen (`enabled=false`). Falta validar Preview x64 em Windows 11 ARM64 e comprovar caminho seguro para Evergreen/Stable de produção. |
| M0012-R8 | **PARTIALLY MITIGATED — RESIDUAL** | Deadline DNS, permit único, shutdown limitado e contenção do worker reduzem impacto/fan-out. O resolver do sistema pode permanecer bloqueado até retornar; sem cancelamento forçado e sem prova NRPT/VPN/split DNS. |

Evidência: `07_STATE/EVIDENCE/M0012/CI-RUN-52565732733-CANARY162-FSA-PICKERS-2026-12-29.md`, artifact #18165615174. R6 permanece OPEN; nenhum gate foi afrouxado. CR-0001 DRAFT/AWAITING HUMAN DECISION; FR-014 Must; B-008 GATED. PR #32 Draft; `main` inalterada.

## M0012 — atualização runtime WebView2 / DNS answer bound (2026-12-30)

| ID | Estado atual | Evidência / residual |
|---|---|---|
| M0012-R2 | MITIGATED WITH RESIDUAL | PR #32 inclui limite de 32 respostas DNS únicas antes da construção do cliente MCP. CI isolada #52578593773 passou fmt, Clippy, workspace tests e Release; o job x64 integrado também passou. O resolver do SO continua síncrono/bloqueante; a alteração não prova cancelamento de ToSocketAddrs, NRPT/VPN/split DNS ou ausência de travamento real. |
| M0012-R5 | OPEN — LICENSE DECISION PENDING | RustSec/SBOM passaram na CI integrada #52580734603; quatro crates Capri permanecem sem license declarado. Nenhuma licença foi atribuída por inferência. |
| M0012-R6 | OPEN — PRODUCTION RUNTIME BLOCKED | Stable 159.0.4402.78 (x64 em Windows Server 2022 e x64 em host Windows 11 ARM64) e Beta 160.0.4443.35 ARM64 não anunciam mode no schema CDP incorporado. Dev 161/Canary 162 anunciam mode=cancel; os primeiros FSA probes exigiram revalidação porque o observador também configurava o modo. CIs app-owned #52841866580 (Stable legacy cancel) e #52842141250 (Dev 161 modern) estavam QUEUED; nenhum PASS de produção. A CI integrada #52580734603 falhou fechada em enabled=false e não iniciou navegação. |
| M0012-R8 | PARTIALLY MITIGATED — RESIDUAL | Limite de respostas DNS, deadline, gate de worker e shutdown limitado reduzem alocação/fan-out. Não interrompem o resolver do sistema; sem cancelamento forçado e sem validação NRPT/VPN/split DNS. |

Evidência consolidada: 07_STATE/EVIDENCE/M0012/WEBVIEW2-RUNTIME-MATRIX-AND-FSA-EVIDENCE-2026-12-30.md. Não promover R6, R2, R5 ou R8 além dos estados descritos. PR #32 Draft/open/não mesclada; CR-0001 continua aguardando decisão humana; main inalterada.


## Atualização M0012 — DNS compartilhado e revalidação WebView2 / 2026-12-30

| ID | Estado atual | Evidência / residual |
|---|---|---|
| M0012-R2 | **MITIGATED WITH RESIDUAL** | Browser proxy e MCP Streamable HTTP usam o mesmo singleton DNS com um permit por processo. O worker bloqueante retém o permit após timeout; teste global cobre exclusão mútua entre consumidores e testes Browser cobrem vazio/dedup/32/33. O resolvedor do SO não pode ser cancelado à força e o limite 32 é aplicado depois da chamada nativa; um worker preso retém o slot. CI do HEAD #52870521707 ainda em execução. |
| M0012-R5 | **OPEN — LICENSE DECISION PENDING** | RustSec cargo audit --deny warnings e quatro SBOMs CycloneDX 1.6 passaram no snapshot com zbus 6.11.1; Windows x64/AVIF ainda em validação para o mesmo lockfile. Quatro crates Capri continuam sem license; nenhuma licença foi presumida. |
| M0012-R6 | **OPEN — PRODUCTION RUNTIME BLOCKED** | Canary/Preview 162 passou no Windows 11 ARM64 nativo #52853293665, mas Stable 159 não expõe mode no schema observado. Experimento Stable cancel=true anterior #52852566002 não atingiu o probe devido a Rustfmt; revalidação #52870849641 em execução. Chromium upstream documenta a separação entre legacy renderer cancel e mode=cancel browser-process; compatibilidade precisa ser provada no runtime efetivo. |
| M0012-R8 | **PARTIALLY MITIGATED — RESIDUAL** | Gate global evita fan-out de resoluções e limita a concorrência a um worker. Isso pode causar starvation enquanto um resolver nativo estiver preso; não há cancelamento forçado nem prova NRPT/VPN/split DNS. |

Referências: CI #52870521707 (PR head 64885e35), feature graph #52870521647, Canary ARM64 #52853293665, zbus remediation #52869045330. Não promover R2/R5/R6/R8 para PASS sem evidência adicional e decisão aplicável.


## Atualização M0012 — remediação zbus validada / Browser Stable em diagnóstico — 2026-12-31

| ID | Estado atual | Evidência / residual |
|---|---|---|
| M0012-R2 | **MITIGATED WITH RESIDUAL** | Gate DNS process-wide compartilhado entre MCP/Browser, worker único retém permit após timeout; testes de contenção e limite 32/33. `ToSocketAddrs` não é cancelável à força; worker preso retém a vaga. |
| M0012-R5 | **OPEN — INTERNAL LICENSE DECISION PENDING** | RustSec audit e 4 SBOMs CycloneDX 1.6 passaram com `zbus 6.11.1`; Windows x64 workspace/tests/Release e AVIF smoke passaram na CI #52869045330. Quatro crates Capri permanecem sem licença declarada; decisão do titular não recebida. |
| M0012-R6 | **OPEN — STABLE 159 DIAGNOSTIC PENDING** | Canary/Preview 162 passou Windows 11 ARM64. Stable 159 [#52870849641] ainda em build; seu harness testa legacy cancel=true para HTML e as três FSA APIs com evento/AbortError. Mesmo se passar, legacy renderer não é `mode=cancel` browser-process sem decisão técnica formal. |
| M0012-R8 | **PARTIALLY MITIGATED — RESIDUAL** | Limite DNS process-wide evita fan-out, mas resolve nativo bloqueado pode reter a vaga; sem cancelamento forçado nem validação NRPT/VPN/split DNS. |

Evidência: `07_STATE/EVIDENCE/M0012/ZBUS-LOCKFILE-REMEDIATION-2026-12-31.md`; CI #52869045330; PR CI #52872680126 em execução; Stable #52870849641 em execução. Não promover nenhum destes riscos para PASS sem prova/decisão correspondentes.

## Reatribuição aprovada de riscos M0012 — DEC-022 (2026-12-30)

A transferência abaixo altera o dono/missão de resolução; **não** altera probabilidade/impacto, não marca PASS/MITIGATED/ACCEPTED e não representa waiver.

| Risco anterior | Estado preservado | Responsável futuro | Regra |
|---|---|---|---|
| M0012-R6 / FR-014-BROWSER | OPEN / BLOCKED | M0017A | Browser segue desabilitado/fail-closed até os seis ACs M0017A PASS. |
| M0012-R5 / NFR-010 | OPEN — decisão de licença das quatro crates internas Capri pendente | M0017 | Auditar licenças, notices, proveniência, advisory e SBOM; decisão do titular ou GO bloqueado. |
| M0012-R2 | MITIGATED WITH RESIDUAL | M0017 | Resolver DNS nativo continua bloqueante/não cancelável à força; revisar alternativa/limite e documentar mitigação ou pedir aceite humano. |
| M0012-R8 | PARTIALLY MITIGATED — RESIDUAL | M0017 | Resolver retido pode bloquear o gate global; revisar impacto, shutdown e compatibilidade de rede; não presumir cancelamento. |

M0012 fica DONE somente no slice FR-014-MCP e não será reaberta. A revisão M0017 deve usar evidências existentes como histórico e atualizar o risco no próprio trabalho M0017; nenhuma edição posterior da ficha M0012 é necessária.


## M0013 — riscos residuais de Computer Use / OCR (2027-01-01)

| ID | Risco | Prob. | Impacto | Mitigação/evidência necessária | Estado |
|---|---|---|---|---|---|
| M0013-R3 | O fallback OCR pode ser invocado sem prova suficiente de insuficiência semântica UIA. A API agora exige `OcrFallbackReason::NoAccessibleNameInRegion` e audita a tentativa, mas o snapshot consulta `Name` e ainda não cobre `TextPattern`/`ValuePattern`. | Média | Alto | Validar árvore/região antes e depois do OCR; bloquear nó nomeado intersectante ou sem bounds; registrar somente timestamp + código fixo e falhar fechado se audit indisponível. Ampliar/verificar padrões semânticos UIA sem expor valores sensíveis; CI e testes ainda pendentes. | OPEN — mitigação parcial, não verificada |
| M0013-R4 | Templates OCR dependem das fontes instaladas no Windows; resultados/score podem variar por máquina, fonte, escala e DPI. | Média | Médio/Alto | Definir estratégia reprodutível/licenciada ou registrar fingerprint/versão das fontes; benchmark com janela fixture e medir falso positivo/negativo. Score é similaridade, não probabilidade calibrada. | OPEN — validação de qualidade |
| M0013-R5 | `CaptureControl::stop()` faz join síncrono; timeout de espera não interrompe à força chamadas D3D/driver bloqueadas. | Média | Alto | Ensaiar close/timeout/driver stall em janela descartável; manter worker bounded e documentar que deadline não é hard-cancel. | OPEN — residual nativo |
| M0013-R6 | `uiautomation` upstream exige feature `input` por import incondicional de `MouseButton`, ampliando a superfície compilada apesar de port Capri read-only. | Média | Alto | Manter APIs mutáveis encapsuladas, não reexportar; adicionar verificação arquitetural/dependência e demonstrar que nenhum input/control é alcançável pelo runtime M0013. | OPEN — revisão de fronteira |

Os riscos acima não alteram o escopo aprovado e não promovem qualquer AC. M0013 permanece 0/6 PASS até validações específicas; os riscos M0001–M0012 preservam seus estados históricos.


## M0013-R7 — advisories RustSec trazidos pela engine OCR

| ID | Risco | Prob. | Impacto | Mitigação/evidência necessária | Estado |
|---|---|---|---|---|---|
| **M0013-R7** | `ocr 0.1.6` traz seis pacotes com advisories RustSec ao grafo normal/build Windows: chrono 0.4.46, custom_derive 0.1.7, paste 1.0.15, rusttype 0.9.3, ttf-parser 0.15.2 e rand 0.7.3. | Média | Alto | Remover/substituir a cadeia OCR ou apresentar mitigação técnica individual revisada; verificar cada par pacote+versão pelo `cargo tree --invert "<package>@<version>"`, depois executar `cargo audit --deny warnings` e SBOM. Não adicionar ignore/waiver genérico. | OPEN — gate RustSec bloqueia |

CI #1916 falhou no passo de inspeção porque `cargo tree --invert rand` era ambíguo (quatro versões no lockfile); cinco pacotes foram encontrados no grafo de produção Windows x64 e `rand@0.7.3` não foi determinado. O commit `9f5ec05` alterou o seletor para o par exato pacote+versão. #1926 foi cancelada durante instalação de ferramentas; #1927 apontou Rustfmt no SHA intermediário e não chegou a Clippy/testes; #1928 foi cancelada durante instalação; #1930 (`53197742938`) valida exatamente o HEAD de código `97ff32c` e permanece IN_PROGRESS na última consulta. Ainda não há resultado completo do scan, SBOM ou `cargo audit`. Alternativas `swash`/`skrifa` e `rusto-rs` continuam apenas em pesquisa; não foram integradas nem auditadas.
## Atualização posterior — CI #1899 e #1900 — 2027-01-01 17:15 BRT

- CI #1899 (`53192862003`) terminou `CANCELLED` após o commit de correção entrar na branch. Antes do cancelamento, o job Windows x64 falhou na compilação de testes porque `OcrCharacterSnapshot` faltava no escopo de `ocr_observation_tests`; o job GUI foi `SKIPPED` por evento `push`; o job RustSec/SBOM foi cancelado durante a inspeção de grafo, antes de `cargo audit`.
- A correção test-only já foi aplicada no commit `3f0ccfae7d4c044570ce0af82001e3efba10ac9b`: `use capri_domain::computer_use::OcrCharacterSnapshot;` está dentro de `#[cfg(test)] mod ocr_observation_tests`, sem voltar ao import de produção que havia causado Clippy `unused_imports`.
- CI #1900 (`53193458237`) está `IN_PROGRESS` exatamente no SHA `3f0ccfae7d4c044570ce0af82001e3efba10ac9b`. Windows x64 e RustSec/SBOM estão ativos; GUI Windows 11 foi `SKIPPED` por evento `push`. Nenhum resultado final da #1900 está confirmado.
- O bloqueio RustSec permanece sem remediação: `ocr 0.1.6` continua trazendo seis advisories ao grafo normal/build. Não suprimir advisories. A avaliação de alternativas ainda é pesquisa preliminar; não houve troca de engine, alteração de Cargo.toml/Cargo.lock ou download de pesos.
- M0013 segue `IN_PROGRESS`, 0/6 AC PASS, todos `NOT_VERIFIED`. Nenhum teste local ou GUI foi executado nesta sessão. `main` permaneceu inalterada; M0001–M0012 não foram reabertas; PR #32 não foi mesclada.


## Atualização M0013 — contrato OCR e CI — 2027-01-01

- A mitigação de R3 foi implementada parcialmente nos commits `c3ad4b7`, `fce9b19` e `97ff32c`: motivo tipado restrito à ausência de `Name` UIA na região, revalidação antes/depois, auditoria SQLite com apenas timestamp/código fixo e bloqueio quando a auditoria falha. Não marcar mitigado/pass: `TextPattern`/`ValuePattern` ainda não integram o snapshot, e o CI do HEAD atual ainda não executou.
- R7 permanece OPEN. Não remover nem ignorar os seis advisories de `ocr 0.1.6`; o check de dependências corrigiu a ambiguidade de versão, mas o run que valida o novo comando precisa concluir.
- R4/R5/R6 permanecem OPEN sem alteração; todos os AC M0013 seguem NOT_VERIFIED.
