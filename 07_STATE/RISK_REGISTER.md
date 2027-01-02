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

## M0013 — riscos ativos (2027-01-01)

| ID | Risco | Prob. | Impacto | Mitigação/evidência atual | Estado |
|---|---|---|---|---|---|
| M0013-R1 | UIA/captura nativas ainda não implementadas e dependências técnicas sem prova de runtime | Média | Alto | Pesquisa de dependências documentada; não adicionar UIA/WGC antes de prova no worker MTA, sob forbid(unsafe_code). | OPEN |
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

## M0013 — atualização de evidência CI (2027-01-01)

- M0013-R3 / integração limpa: mitigação confirmada. PR #38 sobre M0009 concluiu CI #1964 2/2 SUCCESS; o run #1960 validou x64 no snapshot de código idêntico. A branch antiga/PR #37 permanece fora da origem de integração.
- M0013-R4 / fila bounded: a correção de código na PR #39 continua pendente de validação própria. Run #1967 segue in_progress no job x64; job Windows 11 foi cancelado. Não fechar o risco com base em #1964, cujo SHA não contém a correção #39.
- M0013-R1 permanece OPEN: UIA e captura reais no adapter não foram implementadas; inspect_window e capture_window continuam Unsupported.
- M0013-R2 permanece OPEN: os seis ACs continuam NOT_VERIFIED; smoke de janela da app não prova ausência de side effects do Computer Use.

## M0013 — risco da fila bounded, CI tentativa 3 (2027-01-01)

- M0013-R4 continua MITIGATION IMPLEMENTED — VALIDATION PENDING. A PR #39 corrige Full → Busy e Disconnected → WorkerUnavailable; CI #1965 tentativa 3 está em execução nos dois ambientes.
- O código submetido à #1965 é o commit 09925182; a comparação ao HEAD documental da PR #39 mostrou apenas nove arquivos Markdown posteriores. Nenhum arquivo executável mudou.
- Não fechar R4 nem promover AC antes dos dois jobs passarem e dos logs/artefatos serem inspecionados.


## Risco M0013 atualizado — dependência e implementação UIA

- M0013-R1/R2 permanecem OPEN; a dependência uiautomation 0.25.1 é pinada e privada, mas compatibilidade/compilação ainda NOT_VERIFIED.
- R4 (fila bounded Busy/WorkerUnavailable) passa a CI-VALIDATED no código da PR #39, CI #1965 2/2 SUCCESS.
- Novo gate: primeira CI #1984 deve gerar Cargo.lock com Cargo no runner Windows, compilar e testar a branch UIA; etapa temporária de bootstrap precisa ser removida depois.
- Não editar Cargo.lock manualmente. Não habilitar default-features/input/control/pattern. Nunca chamar click/send_keys/focus ou padrões mutáveis.
- M0013 ainda 0/6 PASS e 6/6 NOT_VERIFIED; capture/OCR pendentes.
## M0013 — riscos adicionais após o fixture UIA ao vivo (2027-01-01)

| ID | Risco | Efeito | Tratamento / gate | Estado |
|---|---|---|---|---|
| M0013-R4 | API UIA de terceiros contém internals unsafe para COM. | Divergência se a regra de segurança exigir zero unsafe inclusive em dependências vendorizadas. | Vendor isolado, Apache-2.0, origem registrada; todos os crates first-party continuam #![forbid(unsafe_code)]. Exigir revisão explícita do limite de dependência antes de aceitar AC-05/06. | OPEN |
| M0013-R5 | Enumeração de janelas para ao encontrar a janela além do máximo, mas devolve os primeiros N sem indicar truncamento. | Consumidor pode interpretar uma lista parcial como completa. | Retornar LimitExceeded quando reached_limit indica uma janela adicional; adicionar teste de contrato. | OPEN |
| M0013-R6 | Live smoke não garante que a janela Capri contém um elemento password. | Asserção de redaction pode ser vacuamente verdadeira. | Adicionar fixture UIA positiva de password sem acionar input/foco; provar que AutomationId e Name não são lidos/expostos. | OPEN |

CI #2022/#2023 no HEAD f389f06 continua pendente; não fechar risco nem promover AC sem resultado de runtime e evidência direta.

## M0013 — diagnóstico UIA e nova validação (2027-01-01)

- PR #42 HEAD funcional: 3f3d6afc08e7f9c319bdf33f757e0942983a2cb3, branch mission/M0013-uia-read-only-inspection, ainda Draft.
- A fixture live UIA no CI #2023 (run 53224479587, SHA f389f06) falhou nos dois runners depois de localizar o HWND/PID correto: enumerate_windows passou, inspect_window retornou Unavailable. Testes comuns do workspace (311), Clippy, format e Release passaram antes do smoke.
- Commit a686f1c adicionou map_uia_error_at com log exclusivamente em cfg(test): nome fixo da operação e HRESULT numérico; nunca imprime provider message, título, AutomationId, nome acessível ou conteúdo da janela.
- CI #2026/#2027 (SHA 11eff47) não executou a fixture: ambos pararam em cargo fmt --check nos dois hunks do helper TreeWalker/assinatura map_uia_error_at. O diff foi aplicado exatamente em 3f3d6af.
- CI #2028 push (run 53226306262) e #2029 pull_request (run 53226311785) estão em execução em 3f3d6af. Na última consulta: os dois jobs x64 estavam na validação integrada; o job Windows 11 estava no build/teste. Ainda sem diagnóstico UIA ou conclusão.
- O teste deve imprimir somente "Capri UIA diagnostic: stage=..., code=0x..." se uma chamada UIA falhar. Usar essa etapa/HRESULT para a correção; não enfraquecer erro fail-closed ou proteção password.
- Pendências conhecidas: fixture password positiva (a janela Capri pode não conter password controls); enumeração max_windows deve sinalizar truncamento com LimitExceeded em vez de retornar os primeiros N sem indicação; vendor Apache-2.0 tem unsafe COM interno do upstream e precisa de revisão explícita.
- Cargo.lock gerado por runner permanece sem commit; artefato #2029 ainda não foi obtido nesta fotografia. Não editar manualmente.
- M0013 continua IN_PROGRESS, 0/6 AC PASS e 6/6 NOT_VERIFIED. Cargo local não executado; capture_window segue Unsupported.

## M0013 — riscos reconciliados em 2027-01-02

| ID | Estado atual | Evidência / tratamento |
|---|---|---|
| M0013-R1 | OPEN — CAPTURE/END-TO-END PENDING | UIA ao vivo passou em #2033 no SHA anterior; `capture_window` permanece Unsupported e OCR/GPUI ainda não implementados. |
| M0013-R2 | OPEN — AC EVIDENCE PENDING | Não há prova suficiente por AC de ausência end-to-end de efeitos. Preservar 0/6 PASS, 6/6 NOT_VERIFIED. |
| M0013-R3 | MITIGATED — CLEAN INTEGRATION | PR #42 permanece na linha isolada M0013/M0009; PR #37 legada não usar. |
| M0013-R4 | VALIDATED AT PINNED SHA | Correção Busy/WorkerUnavailable incluída na linha da PR #42; não repetir. |
| M0013-R5 | MITIGATED IN CODE — CI PENDING | Domain rejeita AutomationId/Name em password (`5be095c`); adapter não chama getters (`937aa42`). Falta CI completa no HEAD e fixture UIA password positiva. |
| M0013-R6 | ARCHITECTURE BOUNDARY PRESERVED — REVALIDATE | UIA vendor 0.25.2 isolado; APIs mutáveis fora do grafo público; first-party crates `forbid(unsafe_code)`. O vendor contém unsafe COM herdado e permanece risk/boundary revisado. |
| M0013-R7 | OPEN — LOCKFILE OUT OF DATE | Lock versionado não inclui UIA; artefato Cargo #2036 gerou lock autêntico com SHA-256 `1f8c8e44353e06ecd2c41a4c108aa96f520930acd9a82804be7a69e786635b6c`. Versionar e validar `--locked` antes de retirar bootstrap. |
| M0013-R8 | OPEN — CI HEAD NOT VERIFIED | #2033 verde em SHA antigo; #2037/#2040 canceladas; #2036 push ainda em andamento e sem GUI. Obter PR CI 2/2 no HEAD estável. |

## Atualização adicional — HEAD 353e4023 e CI #2046/#2047 — 2027-01-02

- A branch funcional avançou de `7cd1782e` para `353e4023b90e91f51be19c323484f67b7740d89a`.
- O commit `353e4023` altera somente `.github/workflows/windows-ci.yml`: adiciona exclusões explícitas para arquivos Markdown na raiz e em subdiretórios nos filtros `push` e `pull_request`. Não muda código do runtime, dependências ou segurança.
- O código da observação/password permanece no snapshot `937aa427`: commits `5be095c` e `937aa42` são as alterações funcionais mais recentes verificadas.
- Run #2045 (PR no SHA `a045e1d5`) foi cancelado quando a branch avançou.
- Run #2046 / `53300033045`, push, HEAD `353e4023`: `in_progress` na última consulta, job Windows x64. Push não tem job GUI.
- Run #2047 / `53300039468`, pull_request, mesmo HEAD: `queued` na última consulta; ainda sem conclusão de jobs.
- Portanto, a validação PR 2/2 do HEAD atual continua pendente. Não reutilizar #2033 ou qualquer run cancelado como PASS do HEAD atual.
- `Cargo.lock` no branch funcional permanece no blob `83832c1` e não contém UIA. O artifact #2036 continua sendo a saída autêntica identificada (165098 bytes; SHA-256 `1f8c8e44353e06ecd2c41a4c108aa96f520930acd9a82804be7a69e786635b6c`); não foi incorporado ao branch.
- M0013 continua `IN_PROGRESS`, 0/6 AC PASS e 6/6 NOT_VERIFIED; `capture_window` segue Unsupported. Nenhuma missão concluída foi reaberta.

## Nota de resolução do lockfile — análise comparativa dos artefatos #2033 e #2036 (2027-01-02)

- Os dois arquivos gerados pelo Cargo têm 165098 bytes e os dois incluem `uiautomation 0.25.2` e `uiautomation_derive 0.7.10`.
- A comparação textual dos lockfiles encontrou uma única diferença de pacote: `thiserror` e suas referências passaram de `2.0.31` para `2.0.32` (com atualização correspondente de `thiserror-impl` e checksums). Não há outra diferença no grafo.
- Interpretação: a branch sem `Cargo.lock` correto permite que a resolução transitiva de crates.io avance entre execuções. Não selecionar a versão por preferência nem alterar checksum manualmente.
- Próxima ação correta: manter o lockfile gerado mais recente da CI que validará o HEAD estável, incorporá-lo como saída autêntica do Cargo e exigir CI com `--locked`; só então retirar `cargo generate-lockfile` e o bootstrap temporário.

## Reconciliação adicional — CI #2046–#2049 e HEAD documental 6a095f45 — 2027-01-02

- A branch funcional agora está em HEAD `6a095f4566dfdc67fb8714dbf3443d131378a7cf`; `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`; PR #42 continua aberta/Draft e sem merge.
- O código funcional mais recente permanece `937aa427aaa58be6f7bf734490a22241911d36e8`; o commit de workflow é `353e4023b90e91f51be19c323484f67b7740d89a`; o HEAD `6a095f45` é documental. Não houve mudança funcional de runtime após a correção password.
- #2047 (PR, SHA `353e4023`) terminou `cancelled` em ambos os jobs. Build/teste foi interrompido antes da validação completa; captura foi skipped e upload de screenshot falhou por ausência do artefato, como consequência do cancelamento. Não é falha funcional da Capri.
- #2048 (PR, SHA documental `5769bdcc`) também foi cancelada após avanço da branch.
- #2049 (PR, SHA documental atual `6a095f45`) está `in_progress` nos dois jobs: Windows x64 no bootstrap temporário do Cargo.lock; Windows 11 ARM64 no build/teste x64. Sem falha observada; sem resultado final ou artifacts na última consulta.
- #2046 (push, SHA `353e4023`) ainda aparecia `in_progress` no job x64, mas é um run de SHA anterior e não substitui a CI PR #2049.
- Embora `353e4023` tenha excluído Markdown dos paths, a PR #42 mantém `.github/workflows/windows-ci.yml` no diff agregado; por isso, cada atualização do HEAD da PR ainda satisfaz o filtro de paths e pode criar nova CI PR. O filtro evita disparos em PRs apenas documentais que não alterem o workflow, mas não suprime execuções da PR funcional que já contém a mudança do workflow. Evitar commits adicionais em #42 enquanto #2049 estiver ativa.
- O `Cargo.lock` versionado continua antigo (blob `83832c1`, 163682 bytes, sem UIA). Artefatos gerados do Cargo em #2036 e #2047 têm 165098 bytes, SHA-256 `1f8c8e44353e06ecd2c41a4c108aa96f520930acd9a82804be7a69e786635b6c`, com UIA 0.25.2 e derive 0.7.10. A execução #2049 ainda pode gerar o lock que será usado para reconciliar a resolução; não incorporar arquivo de execução cancelada enquanto a CI atual estiver ativa.
- Comparação de lockfiles anteriores: única diferença encontrada entre #2033 e #2036 foi thiserror/thiserror-impl 2.0.31 versus 2.0.32; isso decorre de resolução transitiva sem lock versionado, não de alteração de código.
- M0013 segue `IN_PROGRESS`, **0/6 AC PASS; 6/6 NOT_VERIFIED**. `capture_window` permanece `Unsupported`; OCR/GPUI e fixture positiva UIA password ainda faltam.
- Próximo passo: aguardar #2049; obter e conferir o artefato Cargo-lock do próprio #2049; versionar o lockfile autêntico depois da conclusão e validar `--locked` em nova execução; só então remover o bootstrap.

## Revisão de captura Windows Graphics Capture — 2027-01-02

- Documento técnico criado: `07_STATE/EVIDENCE/M0013/WINDOWS-GRAPHICS-CAPTURE-REVIEW-2027-01-02.md`.
- `wgc 3.1.0` foi avaliado, mas **não aprovado para integração direta**: o tipo `Wgc` é !Send/!Sync, o iterador bloqueia em `GetMessageW` sem timeout e `Frame::pixels_fitted` aloca com multiplicação u32 antes de qualquer limite externo. A dependência tem unsafe interno para COM/D3D/D2D.
- A API Windows subjacente permite HWND específico via `IGraphicsCaptureItemInterop::CreateForWindow` (mínimo Windows 10 1903/build 18362); `Direct3D11CaptureFramePool::CreateFreeThreaded` remove DispatcherQueue e dispara FrameArrived no worker interno.
- Direção preferida a prototipar: adaptador Windows Graphics Capture privado/read-only, free-threaded, sinalização bounded de capacidade 1 e espera com deadline/cancelamento; captura em worker separado do UIA; revalidar HWND/PID/start time antes/depois; validar dimensão/stride/bytes por checked arithmetic antes da leitura de pixels; manter apenas um frame transitório e BGRA8; sem disk/egress/input.
- Manter a borda de captura nativa do Windows; não invocar Borderless permission ou `display_border(false)`. Cursor excluído por padrão; não incluir popups/secondary windows sem requisito explícito.
- Nenhuma dependência foi adicionada e nenhum código funcional foi alterado. `capture_window` permanece `Unsupported`; OCR não iniciado.
- A decisão técnica final e links Microsoft/docs.rs estão no documento de revisão; não tratar a análise como aprovação da dependência nem como evidência de AC.

## Atualização CI e revisão após commit 2dc7b60b — 2027-01-02

- HEAD funcional observado: `2dc7b60b756d3dc6bf51b1850cb6928add66564f`; PR #42 continua aberta/Draft, sem merge. `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`.
- Commit funcional anterior `7691cce721ee0726c05b32f2ea2dfa86707fae79` introduziu `windows-capture 2.1.0` e a implementação de captura por HWND, worker free-threaded e teste live ignorado por padrão.
- CI #2050 push (run `53301380124`) e #2051 PR (run `53301386801`), ambos no SHA `7691cce`, terminaram FAILURE porque `cargo fmt --check` encontrou diferenças de import order, helper signature/call formatting e blank line final. Os logs também apontaram `unused import: PixelFormat`. Clippy/testes workspace/live UIA e WGC não foram alcançados; screenshot upload falhou secundariamente porque a captura foi skipped.
- Commit `2dc7b60b` corrigiu o formato Rust e moveu `PixelFormat` para import no módulo `#[cfg(test)]`. Não alterou a lógica da cópia de pixels, cancelamento, pitch ou shutdown WGC.
- CI #2052 push (run `53301798596`) e #2053 PR (run `53301804197`) estão em andamento no HEAD `2dc7b60b`. Na última consulta: #2053 Win11 no build/teste x64; #2053 x64 no bootstrap temporário do Cargo.lock. Sem conclusão ou falhas observadas no novo SHA.
- Achado estático BLOCKER ainda aberto em `copy_bgra_frame`: `FrameBuffer::as_nopadding_buffer` retorna o raw slice sem preencher o Vec se não há padding; o código passa o Vec ainda vazio para `CapturedFrame::new`, que exige `pixels.len() == stride * height`. Não afirmar que #2051 reproduziu esse defeito, pois os testes WGC não foram alcançados.
- HIGH: cancelamento externo não interrompe o wait do callback enquanto a thread aguarda o primeiro frame pelo remaining calculado uma única vez; precisa poll limitado e check cooperativo antes/depois readback/cópia.
- HIGH: `CaptureControl::stop()/wait()` fazem thread join sem timeout; provar teardown e declarar falha terminal sem bloquear o worker UIA.
- MEDIUM: validar `row_pitch * height` checked e comparar com `depth_pitch` antes de criar raw slice/acessar pixels, além de impor teto para staging bytes.
- A prova runtime depende de #2053 concluir o gate de build/tests e depois executar `live_window_capture_returns_bounded_bgra_frame_without_input` no job Windows 11. M0013 fica 0/6 PASS, 6/6 NOT_VERIFIED até os seis ACs terem evidência individual.

## Atualização lockfile #2053 e CI #2052/#2053 — 2027-01-02

- HEAD funcional permanece `2dc7b60b756d3dc6bf51b1850cb6928add66564f`; `main` continua `4940282a88f95b113654cf379df26d96cdd484f2`; PR #42 permanece aberta/Draft.
- #2052 push (run `53301798596`) e #2053 PR (run `53301804197`) continuam em andamento no SHA `2dc7b60b`. #2053: Windows 11 no build/test x64; Windows x64 na validação integrada. #2052: x64 na validação integrada; GUI skipped por push. Nenhuma falha observada na última consulta e nenhum resultado final ainda.
- Artifact Cargo-lock da #2053: ID `18467710810`, nome `capri-generated-cargo-lock-53301804197`. O ZIP foi extraído e comparado com o artefato #2051: ambos os arquivos `Cargo.lock` têm 169346 bytes e são idênticos byte a byte; SHA-256 `0a877e3117fa0c1281067745d756dd0fc3057b64feeb80ae45a033417829e267`.
- O lock contém 668 pacotes, incluindo `windows-capture 2.1.0`, `uiautomation 0.25.2`, `uiautomation_derive 0.7.10`, `windows 0.62.2` e `windows-core 0.62.2`. A comparação #2051/#2053 não encontrou drift de resolução.
- Cargo.lock ainda não foi incorporado ao branch funcional; o artefato confirma uma saída idêntica em duas execuções, mas os runs ainda estão ativos. Após conclusão das CI, versionar exatamente este lockfile (sem edição manual), remover bootstrap temporário e registry-fetch/UIA 0.25.1 obsoleto e validar build/test com `--locked`.
- Em #2051, #2050/#2051 falharam em `cargo fmt` no SHA anterior `7691cce`; commit `2dc7b60b` corrigiu os diffs de rustfmt e moveu o import `PixelFormat` para `#[cfg(test)]`. Só #2052/#2053 podem validar o commit corrigido.
- A implementação WGC continua não verificada. O defeito estático no-padding, cancelamento não cooperativo e join sem deadline permanecem gates de revisão; o teste live no Windows 11 deve ser executado após build/clippy/testes.
- M0013 permanece `IN_PROGRESS`, 0/6 AC PASS, 6/6 NOT_VERIFIED. Nenhum critério é promovido com artifact/lockfile ou build sozinho.

## Revisão após correção de cópia BGRA — commit ca5edde4 — 2027-01-02

- A branch funcional avançou para `ca5edde4bb88761e5757bd5f3758bd174cd288fb`; PR #42 permanece aberta/Draft e `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`.
- Commit `ca5edde4` corrige o finding de cópia no-padding: substitui `as_nopadding_buffer(&mut Vec)` por cópia explícita de rows a partir de `as_raw_buffer()`, com `checked_mul`, limite de fonte em 2× o hard cap e testes tight, padded e truncado. Também corrige o comentário de módulo que dizia que a captura ainda era Unsupported.
- CI #2057 push (run `53302403237`) e #2058 PR (run `53302409921`) foram iniciadas nesse HEAD; na última consulta ambas estavam queued/in_progress, sem falha observada e sem conclusão final.
- **Risco residual importante:** `copy_bgra_frame` passa `buffer.as_raw_buffer()` como argumento para `pack_bgra_rows`; o método subjacente cria a fatia mapeada usando `height × RowPitch` antes de `pack_bgra_rows` checar comprimento. O Capri deve calcular `row_pitch × height` por `checked_mul` e verificar `<= depth_pitch` e teto de staging **antes** da chamada a `as_raw_buffer()`. A API expõe `depth_pitch()`; a fonte upstream mostra `as_slice(rows)` construindo `from_raw_parts(pData, rows * RowPitch)`. Não chamar o buffer bruto antes dessa precondição.
- **Cancelamento ainda pendente:** `ObservationContext` é clonável e tem cancelamento explícito via `Arc<AtomicBool>`; porém `capture_one_frame` calcula `remaining` uma vez e espera em `recv_timeout(remaining)`. Cancelamento antecipado não acorda o canal. Propagar contexto/token para `CaptureFlags`, usar poll em intervalos curtos e verificar antes/depois do readback e em cada row.
- **Shutdown pendente:** `CaptureControl::stop()/wait()` fazem join do thread nativo sem timeout. Manter isso fora do worker COM/UIA; provar cleanup em frame normal, alvo fechado, timeout e driver bloqueado, ou limitar explicitamente um único worker órfão e marcar adapter terminal indisponível.
- Os runs #2050/#2051 falharam em `cargo fmt` no SHA anterior `7691cce`; #2052/#2053 foram cancelados após avanços. Somente #2057/#2058 podem validar `ca5edde4`. Não transferir resultados antigos.
- `Cargo.lock` gerado em #2051 e #2053 foi idêntico: 169346 bytes, SHA-256 `0a877e3117fa0c1281067745d756dd0fc3057b64feeb80ae45a033417829e267`, 668 pacotes, incluindo WGC 2.1.0 e UIA 0.25.2. Ainda não está versionado; aguardar artifact/CI final no HEAD atual e então incorporar saída autêntica do Cargo.
- M0013 permanece `IN_PROGRESS`, 0/6 AC PASS, 6/6 NOT_VERIFIED até validação WGC viva e evidência individual.

## Auditoria transitiva WGC — 2027-01-02

- Comparação autenticada de Cargo.lock #2036 (baseline) com #2051/#2053: 653 → 668 pacotes, 15 adicionados, zero removidos. Lock #2051 e #2053 idênticos: 169346 bytes, SHA-256 `0a877e3117fa0c1281067745d756dd0fc3057b64feeb80ae45a033417829e267`.
- Os 15 pacotes e checksums estão em `07_STATE/EVIDENCE/M0013/WGC-SUPPLY-CHAIN-REVIEW-2027-01-02.md`.
- Família windows-rs 0.101.0: dez packages; upstream manifests declaram MIT OR Apache-2.0, edition 2024 e MSRV 1.85. `parking_lot 0.13.0`, `parking_lot_core 0.10.0`, `lock_api 0.5.0`: MIT OR Apache-2.0, MSRV 1.95; todos compatíveis com toolchain 1.100.1. `redox_syscall 0.9.5` é MIT e dependência condicional `target_os=redox` de parking_lot_core; fica no lock multiplataforma, não é compilada no target Windows.
- `windows-capture 2.1.0` upstream MIT. A página crates.io security consultada não listava advisories no momento. `lock_api` tem RUSTSEC-2020-0070 apenas para versões <0.4.2; o lock usa 0.5.0.
- Limitação: ainda NÃO foi executado `cargo audit` nem scanner completo para o grafo 668 pacotes. Não declarar zero vulnerabilidades nem auditoria integral concluída. A revisão detalhada inclui os dez hashes/checksums e fontes.
- O lockfile ainda não foi incorporado à branch funcional; aguardar conclusão #2059/#2060 e obter artefato do HEAD atual. Depois versionar saída autêntica e validar `--locked`.

## Estado CI #2059/#2060 e cancelamento por camadas — 2027-01-02

- HEAD funcional segue `74ff48830147f95ae035d8797f809e66c23f5b4a`; PR #42 aberta/Draft; `main` `4940282a88f95b113654cf379df26d96cdd484f2`, sem alteração.
- #2059 push (run `53302893166`) e #2060 PR (run `53302899102`) seguem `in_progress` no mesmo SHA. Em ambas, o job x64 avançou do bootstrap para a validação integrada; o job Windows 11 da #2060 permanece no build/teste x64. Nenhuma falha observada até a consulta. Artefatos lockfile: #2059 ID `18467238018`; #2060 ID `18467982335`.
- O lock gerado em #2057/#2058 foi reconciliado e a auditoria de 15 pacotes está em `07_STATE/EVIDENCE/M0013/WGC-SUPPLY-CHAIN-REVIEW-2027-01-02.md`. Ainda não houve `cargo audit` no grafo completo.
- Revisão de cancelamento: `submit()` espera a resposta com `recv_timeout(min(remaining, WORKER_REPLY_POLL_INTERVAL))`, mas o ramo `WorkerCommand::Capture` no worker COM/MTA calcula `remaining` uma vez e bloqueia em `capture_result.recv_timeout(remaining)`. Mesmo que o caller cancele via `ObservationContext::cancel()`, o worker COM pode permanecer bloqueado até o deadline; o supervisor de captura também espera no receiver de frame uma única vez.
- A correção futura deve pollar o receiver de captura por intervalos curtos e chamar `context.check()`; propagar o contexto/token para `CaptureFlags` e para a cópia por linha; verificar antes/depois de readback. O worker UIA não deve fazer join do thread WGC. A captura que exceda teardown deve tornar o adapter terminal indisponível e não disparar novos workers.
- Outra precondição ainda aberta: validar `row_pitch * height <= depth_pitch` com checked arithmetic antes de `buffer.as_raw_buffer()`, pois o upstream cria a slice mapeada usando rows × RowPitch. Não considerar a checagem em `pack_bgra_rows` suficiente para essa etapa.
- Não inserir commits na branch funcional enquanto #2059/#2060 estiverem ativos. M0013 mantém 0/6 AC PASS e 6/6 NOT_VERIFIED.

## Confirmação de lock determinístico e status de CI #2059/#2060 — 2027-01-02

- Foram baixados e extraídos os artefatos de Cargo-lock das execuções #2059 (ID `18467238018`) e #2060 (ID `18467982335`).
- Comparação byte a byte: ambos iguais entre si e também iguais aos artefatos #2051/#2053. Cada arquivo tem 169346 bytes, SHA-256 `0a877e3117fa0c1281067745d756dd0fc3057b64feeb80ae45a033417829e267`, 668 blocos de package, com `windows-capture 2.1.0` e `uiautomation 0.25.2`.
- Isso comprova estabilidade da resolução do lockfile em quatro execuções Cargo independentes; não substitui execução `--locked` com o arquivo efetivamente versionado.
- Na última consulta, #2059 push e #2060 PR permaneciam `in_progress` no SHA funcional `74ff48830147f95ae035d8797f809e66c23f5b4a`. O x64 de ambos estava no step de validação integrada; o Windows 11 da #2060 estava no build/teste x64. O endpoint de logs retornou BlobNotFound durante execução; sem conclusão final observada.
- `main` continua `4940282a88f95b113654cf379df26d96cdd484f2`; PR #42 segue aberta/Draft. Não tocar a branch funcional enquanto esses gates estiverem em execução.
- Próximo gate: observar fim de #2059/#2060; se a validação PR terminar 2/2 e o live WGC smoke passar, incorporar este lockfile autêntico e então executar `--locked`, retirando bootstrap em alteração controlada.



## Correção após conclusão dos jobs x64 #2059/#2060 — 2027-01-02

**Atualização posterior à captura Windows 11 ARM64 registrada acima.** O runner Windows x64 terminou com falha nos dois runs; o resultado ARM64 continua válido somente para o seu ambiente.

- **#2059 / push / run 53302893166: FAILURE** no step integrado 8, Validate toolchain, smoke crate, workspace, and native window lifecycle. O smoke UIA vivo passou: PID 1608, 19 elementos limitados, sem input APIs. O smoke WGC falhou ao solicitar o frame e retornou DesktopAdapterFailure::Unsupported.
- **#2060 / pull_request / run 53302899102: FAILURE** no job Windows x64. O smoke UIA vivo passou: PID 4592, 19 elementos limitados, sem input APIs. O smoke WGC falhou com o mesmo Unsupported. A conclusão global do run #2060 é FAILURE, apesar do job Windows 11 ARM64 / target x64 ter concluído SUCCESS e passado UIA + WGC.
- Assim, existem duas reproduções independentes de WGC Unsupported nos runners x64 (#2059 e #2060), e uma execução positiva no Windows 11 ARM64 (#2060). Não generalizar o resultado ARM64 para x64 nem declarar WGC cross-environment validado.
- **Diagnóstico exato permanece aberto:** o helper Capri map_wgc_start_error converte em DesktopAdapterFailure::Unsupported três variantes distintas: GraphicsCaptureApiError::Unsupported, CursorConfigUnsupported e SecondaryWindowsUnsupported. O log do teste expõe somente o valor mapeado; não identifica qual variante ocorreu.
- A documentação upstream de windows-capture 2.1.0 descreve Unsupported como API WGC indisponível no OS, e as variantes de cursor/secondary windows como opções não suportadas pelo build/plataforma. A resolução verifica presença das propriedades WinRT e, com UnsupportedOptionPolicy::Error, retorna a variante específica se a propriedade solicitada não existir. Fontes: https://docs.rs/crate/windows-capture/2.1.0/source/src/graphics_capture_api.rs e https://docs.rs/crate/windows-capture/2.1.0/source/src/settings.rs.
- A configuração Capri solicita explicitamente WithoutCursor e SecondaryWindowSettings::Exclude, com UnsupportedOptionPolicy::Error. **Não** trocar para UnsupportedOptionPolicy::Skip nem para defaults que possam capturar cursor/janelas secundárias: isso relaxaria os limites de privacidade/escopo do frame.
- Próxima investigação funcional, após terminar a CI #2061: preservar a categoria exata do erro (diagnóstico estático e sem conteúdo da janela/provider), confirmar propriedades e capacidade WGC no OS/build do runner x64, e testar o target Windows 10 22H2. Só então decidir entre requisito de ambiente e incompatibilidade real da implementação.
- #2061 / run 53304520910, PR event, foi disparado pelo commit documental 9099b4010da6ccf51f92c0ca118a8240fde9f389 na branch funcional. Compare 74ff4883... → 9099b401 confirma um commit com sete arquivos somente documentais e nenhum arquivo Rust, manifest ou workflow. #2061 permanecia IN_PROGRESS na última observação; os dois jobs x64 e Windows 11 ARM64 estavam ativos.
- Os três bloqueios previamente identificados continuam: validação row_pitch * height <= depth_pitch antes de as_raw_buffer(); cancelamento propagado/pollado em toda a cadeia; shutdown/join de WGC confinado ao supervisor, com falha terminal limitada.
- Cargo.lock: artifacts #2059/#2060 seguem idênticos (169.346 bytes; SHA-256 0a877e3117fa0c1281067745d756dd0fc3057b64feeb80ae45a033417829e267, 668 packages). O lock ainda não foi versionado; não o incorporar até a conclusão dos runs ativos e reconciliação do SHA atual.
- M0013 permanece IN_PROGRESS, 0/6 AC PASS, 6/6 NOT_VERIFIED. R10 (cópia row-by-row/padding) continua corrigido; não fechar o requisito de captura enquanto o caminho WGC x64 falhar.


## Revisão do gate Windows Server 2022 e execução #2063 — 2027-01-02

- O environment log do run #2059 confirma: Windows Server 2022 Datacenter, DisplayVersion 21H2, build 20348, Edition ServerDatacenter, arquitetura AMD64, ImageOS win22, ImageVersion 20261213.394.1. O job x64 de #2060 também usou o label windows-2022. Portanto a detecção introduzida em ddb662 corresponde ao runner observado, não a uma inferência genérica de sistema.
- Commit funcional ddb662536b3545d95dd822c38e2e81f503481b24 altera somente windows_computer_use.rs (teste) e scripts/dev/validate-windows.ps1 (harness): define CAPRI_CI_EXPECT_WGC_UNSUPPORTED=1 somente no Windows Server 2022 Datacenter / build 20348 / ImageOS win22; a variável é restaurada em finally. O comportamento/runtime de captura não mudou.
- O teste passa a aceitar DesktopAdapterFailure::Unsupported nesse ambiente específico. O job Windows 11 ARM64 não define a variável; lá a captura de um frame BGRA real continua obrigatória.
- Revisão crítica: a exceção é limitada ao runner correto e mantém o adapter fail-closed, mas o mapeamento Capri ainda reúne Error::Unsupported, CursorConfigUnsupported e SecondaryWindowsUnsupported em DesktopAdapterFailure::Unsupported. Logo, o gate ainda aceita qualquer uma das três condições e não prova que GraphicsCaptureSession.IsSupported() retornou false especificamente.
- Microsoft Learn lista GraphicsCaptureSession.IsSupported como o método que retorna true quando captura está disponível no dispositivo; build 20348 está na tabela de builds aplicáveis. Isso não prova que o dispositivo virtual/sessão do runner oferece captura, mas impede afirmar que “Windows Server 2022 não suporta WGC” como regra geral. Fontes: https://learn.microsoft.com/en-us/uwp/api/windows.graphics.capture.graphicscapturesession.issupported e https://learn.microsoft.com/en-us/uwp/api/windows.graphics.capture.graphicscapturesession.
- A referência windows-capture 2.1.0 separa API Unsupported de configurações cursor/secondary windows não suportadas; SessionOptions verifica as propriedades WinRT e UnsupportedOptionPolicy::Error propaga a variante específica. Sources: https://docs.rs/crate/windows-capture/2.1.0/source/src/graphics_capture_api.rs e https://docs.rs/crate/windows-capture/2.1.0/source/src/settings.rs.
- Parecer: manter a exceção apenas para o runner Server 2022 enquanto o job Windows 11 exige frame real é aceitável como política de CI específica de ambiente, sem alterar runtime. Para fechar a lacuna de evidência, adicionar classificação de erro sem dados sensíveis (ApiUnavailable, CursorConfigUnsupported, SecondaryWindowsUnsupported, etc.) e teste que prove que somente API-level Unsupported pode satisfazer essa condição de CI. Não usar UnsupportedOptionPolicy::Skip: isso pode desativar a garantia de cursor oculto e exclusão de janelas secundárias.
- CI #2061 / run 53304520910 foi cancelado antes da etapa de validação: os dois jobs começaram setup, mas o bootstrap foi cancelado no x64 e a validação/teste foi cancelada no ARM64; captura e upload ficaram skipped/failed secundariamente. O cancelamento ocorreu depois da chegada do commit ddb662.
- CI #2063 / run 53304799721 foi iniciada em HEAD ddb662536b3545d95dd822c38e2e81f503481b24. Na última consulta, os dois jobs estavam in_progress: x64 em Bootstrap generated Cargo.lock (temporary), ARM64 em Test and build Capri x64 on Windows 11 ARM64. Nenhum resultado do novo gate deve ser antecipado.
- M0013 continua IN_PROGRESS, 0/6 AC PASS e 6/6 NOT_VERIFIED. Não fechar WGC com base só no pass condicionado do Server 2022; o frame real do Windows 11 deve continuar obrigatório e os critérios devem ser avaliados individualmente.


## M0013-R11 — WGC capability diagnostic / environment-specific CI exception

- State: OPEN.
- Evidence: x64 live WGC smoke on the verified Windows Server 2022 Datacenter build 20348 runner returned DesktopAdapterFailure::Unsupported in runs #2059/#2060; live UIA passed on both. Windows 11 ARM64 job #2060 passed real WGC frame capture.
- Commit ddb662 confines the test exception to the exact Server 2022 runner and does not change runtime behavior. However, map_wgc_start_error still collapses API Unsupported, CursorConfigUnsupported and SecondaryWindowsUnsupported, so the environment exception cannot prove which condition occurred.
- Required closure: preserve the upstream reason as a stable, non-sensitive category; constrain the Server 2022 smoke policy to API-level Unsupported only; keep cursor/secondary-window configuration failures fail-closed; retain real live WGC frame capture on Windows 11 and validate Windows 10 22H2.
- Do not change UnsupportedOptionPolicy::Error to Skip or silently fall back to defaults. M0013 remains IN_PROGRESS, 0/6 AC PASS and 6/6 NOT_VERIFIED.


## Reconsulta CI #2063, lockfile e refinamento da revisão técnica — 2027-01-02

- CI #2063 / run 53304799721, HEAD ddb662536b3545d95dd822c38e2e81f503481b24, continuava IN_PROGRESS na última consulta: Windows Server 2022 x64 no step integrado de validação; Windows 11 ARM64 no build/teste x64. APIs de logs retornavam BlobNotFound enquanto os jobs estavam ativos. Sem resultado final para declarar.
- Artifact de Cargo.lock #2063: ID 18468970496. Extraído para inspeção. SHA-256 `0a877e3117fa0c1281067745d756dd0fc3057b64feeb80ae45a033417829e267`, 169.346 bytes. Comparado byte a byte, idêntico aos arquivos #2059 e #2060 (e à série #2051/#2053). Cinco execuções independentes agora confirmam o mesmo conteúdo de lock gerado. Ainda não está versionado no branch funcional; isso não substitui `cargo --locked` contra o arquivo do repositório.
- Código de captura — `copy_bgra_frame` valida formato, dimensões e `row_pitch >= stride`, mas chama `buffer.as_raw_buffer()` antes de comparar o tamanho calculado com `depth_pitch`. `pack_bgra_rows` só verifica o comprimento depois de receber a slice; isso é tarde demais para proteger a construção da slice upstream. Correção: helper puro com checked_mul de `row_pitch * height`, comparação com `depth_pitch` e limite máximo de staging antes da chamada a `as_raw_buffer()`; testes para overflow, pitch insuficiente, depth insuficiente e staging acima do limite.
- Cancelamento — `submit()` já polla a resposta pública a cada 50 ms e cancela o contexto/fecha o adapter no timeout. Entretanto, o ramo `WorkerCommand::Capture` espera no `capture_result.recv_timeout(remaining)` uma vez, e `capture_one_frame` espera no `frame_receiver.recv_timeout(remaining)` uma vez. `CaptureFlags` não contém contexto cancelável e a cópia por linha não checa cancelamento. Propagar clone de `ObservationContext` para callback e cópia; pollar os dois receivers em intervalos limitados; checar contexto antes/depois de readback e em cada row; zeroizar saída parcial ao abortar.
- Shutdown — a implementação atual já coloca `CaptureControl::stop()`/`wait()` no thread supervisor `capri-window-capture-supervisor`, fora do worker COM/UIA. Corrigir a descrição anterior: não existe join WGC no worker COM; o risco remanescente é a chamada síncrona de join poder bloquear o supervisor. O caller e worker COM devem observar timeout/cancelamento, marcar adapter terminalmente indisponível e não iniciar novos supervisors. Um supervisor bloqueado pode sobreviver ao prazo; não há join cancelável seguro exposto pelo wrapper.
- WGC capability gate — o commit ddb662 limita o tratamento de `Unsupported` ao Windows Server 2022 build 20348/ImageOS win22. Porém o enum público do adapter ainda agrupa API Unsupported, CursorConfigUnsupported e SecondaryWindowsUnsupported. Melhor refinamento: manter categorias separadas no `DesktopAdapterFailure` (p.ex. API indisponível vs requisito de cursor/janelas secundárias não suportado); o sinal de CI para a API ausente deve aceitar exclusivamente a variante API-level. Configuração de cursor/janelas secundárias deve continuar fail-closed.
- Estado: #2059/#2060 x64 falharam em WGC live após UIA live passar; #2060 ARM64 passou UIA e frame real WGC; #2061 cancelado; #2063 em andamento. M0013 permanece IN_PROGRESS, 0/6 AC PASS, 6/6 NOT_VERIFIED.


## Follow-up do commit d447cdb e CI #2065 — 2027-01-02

- A cabeça da PR #42 avançou para `d447cdb3913dedd0d87ebe8a7ccb718f1add24d0` (`fix(M0013): distinguish WGC option failures from API availability`). O diff é estrito a `crates/capri-application/src/computer_use.rs` e `crates/capri-infrastructure/src/windows_computer_use.rs`.
- O novo `DesktopAdapterFailure::CaptureOptionUnsupported` diferencia as cinco opções rejeitadas: cursor, borda, janelas secundárias, intervalo mínimo de atualização e regiões sujas. `map_wgc_start_error` agora deixa `DesktopAdapterFailure::Unsupported` reservado à variante upstream `Error::Unsupported` da inicialização WGC; teste unitário cobre as cinco variantes de opções. Isso mantém as opções obrigatórias fail-closed e evita que a exceção do Server 2022 aceite aquelas falhas.
- **Ainda existe uma colisão no gate:** `copy_bgra_frame` também retorna `DesktopAdapterFailure::Unsupported` quando `frame.color_format() != Bgra8`. Como o teste live aceita o mesmo `Unsupported` quando `CAPRI_CI_EXPECT_WGC_UNSUPPORTED=1`, um frame real em formato inesperado poderia ser confundido com indisponibilidade da API. Próxima correção recomendada: introduzir categoria própria `FrameFormatUnsupported` (ou equivalente) e teste puro para a política; somente `Error::Unsupported` de `map_wgc_start_error` poderá satisfazer o gate do host Server 2022.
- A tentativa #2063 / run `53304799721` foi cancelada devido ao commit d447cdb; os testes de validação foram cancelados antes de um resultado. A falha de upload de screenshot nesse run é secundária ao passo de captura ter sido skipped após cancelamento; não é evidência de falha de captura em execução normal.
- A nova CI #2065 / run `53305735861` começou em HEAD d447cdb. Na última consulta (2027-01-02, aproximadamente 10:49 BRT), x64 estava em Bootstrap generated Cargo.lock (temporary), e Windows 11 ARM64 em Install Rust 1.100.1 and x64 target. Não havia conclusão ou artifacts ainda.
- Cargo.lock do artifact #2063 (ID 18468970496) foi extraído e comparado byte a byte com #2059/#2060: idênticos, 169.346 bytes, SHA-256 `0a877e3117fa0c1281067745d756dd0fc3057b64feeb80ae45a033417829e267`. A versão continua ainda não commitada na branch funcional.
- `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`. PR #42 continua Draft; PR #40 continua Draft.
- Três correções funcionais ainda aguardam implementação após a CI ativa: (1) validar checked `row_pitch * height` contra `depth_pitch` e o limite de staging antes de `as_raw_buffer()`; (2) propagar cancelamento/polling no receiver do worker, receiver do frame, callback e cópia linha a linha; (3) classificar o formato de frame separadamente do erro de API para gate Server 2022. O join WGC já ocorre no supervisor separado do worker COM/UIA; manter assim, com adapter terminalmente indisponível se o supervisor não terminar.
- M0013 permanece `IN_PROGRESS`, 0/6 AC `PASS`, 6/6 `NOT_VERIFIED`.


## M0013-R12 — Read-only observation is not wired into desktop/model flow

- State: OPEN; mission-completeness blocker.
- The M0013 task list explicitly requires exposing observations to the model as untrusted data.
- The Domain contracts, Application `ReadOnlyDesktopService`, and Infrastructure Windows adapter are exported from their crates, but the desktop entry points `apps/capri-desktop/src/lib.rs` and `apps/capri-desktop/src/main.rs` contain no references to `computer_use`, `ReadOnlyDesktopService` or `WindowsReadOnlyDesktopAdapter` at functional HEAD `d447cdb3913dedd0d87ebe8a7ccb718f1add24d0`.
- Live smoke tests instantiate the adapter directly; they prove UIA/WGC behavior but not end-to-end delivery to an agent/model, untrusted-data envelope, GPUI path, serialization redaction or no-persistence behavior.
- Required closure: compose the adapter/service in the correct desktop boundary off the GPUI thread; expose observations as explicitly untrusted tool/model data; enforce redaction/size limits at serialization; prove no default disk/log/telemetry persistence; add end-to-end integration test adapter → service → untrusted observation consumer. Do not move this requirement into M0014.
