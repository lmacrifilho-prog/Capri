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

## M0012 — revisão factual de Browser e validação CI — 2026-12-26

| ID | Estado atual | Evidência / residual |
|---|---|---|
| M0012-R2 | **MITIGATED WITH RESIDUAL — NO CHANGE** | Resolver DNS do SO permanece bloqueante; deadline, gate de uma vaga e shutdown bounded limitam impacto, mas não comprovam cancelamento forçado. |
| M0012-R5 | **OPEN — AUDIT BLOCKED / VALIDATION RUNNING** | No último snapshot concluído, `cargo audit --deny warnings` bloqueou por RUSTSEC-2024-0436 (`paste 1.0.15`) e RUSTSEC-2026-0192 (`ttf-parser 0.25.1`); SBOM CycloneDX havia passado. CI #1634/run `51937057660` ainda estava executando o job supply-chain; não inferir resultado final. |
| M0012-R6 | **OPEN — PARTIAL BROWSER IMPLEMENTATION / NOT RUNTIME VERIFIED** | HEAD `e38b119` contém port Application, UI de abertura explícita, adapter WebView2 e diretório de sessão com ACL privada/modo privado. Não existe evidência de smoke real da janela WebView2 separada. A policy de sub-recursos não resolve DNS nem fixa IP; DNS rebinding permanece. Revisão: `07_STATE/EVIDENCE/M0012/BROWSER-IMPLEMENTATION-REVIEW-2026-12-26.md`. |
| M0012-R8 | **PARTIALLY MITIGATED — RESIDUAL / NO CHANGE** | Resolver bloqueante pode continuar após deadline/shutdown; não declarar cancelamento forçado nem encerrar o risco sem teste ou aceitação explícita. |

- PR #23 Draft: fix do SHA-512 do pacote WebView2, com fallback para metadados NuGet oficiais mantendo SHA-512, tamanho, identidade, arquitetura PE e Authenticode; CI #1634 aguardando.
- PR #24 Draft: teste GPUI Windows com port recorder para clique explícito e rejeição de vazio/whitespace. CI #1637: RustSec/SBOM FAIL pelos mesmos RUSTSEC-2024-0436 e RUSTSEC-2026-0192; SBOMs geradas e artifact `17908242046` (SHA-256 `5bbd7eb5f690131a4de32fc9730b5c2422a5b18fe86e5376948e8e7618a1bffa`). Jobs Windows ainda estavam em andamento. A falha anterior #1636 foi Rustfmt antes de build/test e foi corrigida; não converter em PASS até os jobs Windows terminarem.
- PRs #23/#24 não foram mescladas; branch principal M0012 e `main` não alteradas por estas mudanças. CR-0001 continua aguardando decisão. B-008 continua GATED.


## Revalidação CI e correção do wrapper PowerShell — 2026-12-26

- Runs antigos #1634 (PR #23) e #1637 (PR #24) foram concluídos/cancelados após atualização de commit. Em #1634, o fallback NuGet comprovou SHA-512 e preparou WebView2Loader.dll x64 com SHA-256 DD047A017443D2464760E48A135908E95A87D4B2A08E12E2B60CE54D94596044. A falha imediata era o wrapper ler LASTEXITCODE após invocar um .ps1, reutilizando código nativo anterior, apesar da invocação ter terminado com PASS.
- Corrigido nos branches #23 e #24: o workflow captura $? imediatamente após a invocação do prepare-webview2-loader.ps1 e testa o booleano capturado, sem remover verificações internas do script.
- Novas execuções no HEAD atualizado: #1638 / run 51937937750 para PR #23 (head 228b95695a488d9967de312311a25ff2c0ecb857) e #1639 / run 51937944787 para PR #24 (head 9efd54f0894ac02df2aa7d3dd668941467f18a8f). As duas estavam in_progress na última consulta.
- #1634 e #1637 tiveram RustSec/SBOM FAIL por RUSTSEC-2024-0436 e RUSTSEC-2026-0192; SBOMs foram geradas nos dois. #1638/#1639 precisam provar novamente jobs Windows e manter R5 aberto enquanto audit negar.

## Estado atualizado das PRs e CI — 2026-12-26

| PR | Branch | HEAD | Base | Estado |
|---|---|---|---|---|
| #22 | mission/M0012-capability-negotiation | e38b119ac9c9248cdc040594e0d8169dd34b9dac | branch M0012 anterior | Draft/open |
| #23 | fix/M0012-webview2-package-hash | 228b95695a488d9967de312311a25ff2c0ecb857 | mission/M0012-discovery-integration | Draft/open, mergeable |
| #24 | test/M0012-browser-ui-explicit-launch | f6964aefed04d463d886ea8eee9d889bf595e509 | mission/M0012-discovery-integration | Draft/open, mergeable |
| #25 | docs/M0012-browser-implementation-audit | 8cee03fdc8d89ce4621150aa65f37d15bca51932 | mission/M0012-discovery-integration | Draft/open, mergeable |
| #26 | test/M0012-browser-runtime-smoke | b19195f0dbb73da4ed48fce91b698b3f67dfc57b | fix/M0012-webview2-package-hash | Draft/open, mergeable |

A branch main permanece em SHA 4940282a88f95b113654cf379df26d96cdd484f2. Não houve merge, fechamento ou mudança de Draft para Ready.

### Novas validações

- **#1638 / run 51937937750**, PR #23, HEAD 228b95695a488d9967de312311a25ff2c0ecb857: RustSec/SBOM FAIL pelos advisories paste 1.0.15 e ttf-parser 0.25.1; jobs Windows x64 e Windows 11 ARM64/target x64 ainda in_progress.
- **#1644 / run 51939185954**, PR #24, HEAD f6964aefed04d463d886ea8eee9d889bf595e509: jobs Windows x64, Windows 11 GUI ARM64/target x64 e RustSec/SBOM in_progress na última consulta. O teste UI agora usa viewport normal 1600x1800 e content_scroll.scroll_to_bottom() antes de exigir o painel e o botão Browser.
- **#1643 / run 51938790851**, PR #26, HEAD b19195f0dbb73da4ed48fce91b698b3f67dfc57b: RustSec/SBOM FAIL pelos advisories conhecidos; jobs Windows x64 e GUI ARM64/target x64 in_progress na última consulta. O job GUI precisa executar -BrowserSession, capturar a janela WebView2 isolada, fechá-la e validar remoção ou DACL protegida do perfil.
- A saída de logs de jobs ainda in_progress pode não estar disponível. Não inferir sucesso por ausência de log nem de status final.

### Escopo da PR #26

A feature ci-browser-session-smoke e variável CAPRI_CI_BROWSER_SESSION_SMOKE fazem o composition root solicitar a abertura de uma sessão https://example.com/ somente no build/runner CI. O script identifica o HWND pelo título “Capri — Navegador isolado” e pelo PID, captura essa janela separadamente, envia WM_CLOSE, verifica que a janela principal continua ativa e aguarda cleanup do diretório Session-*. Se persistir, só aceita DACL protegida com usuário atual, SYSTEM e Administrators; não remove manualmente nem amplia permissões.

Esse smoke não valida DNS pinning/rebinding, conteúdo da página, autenticação, cookies nem crash recovery. A PR #24 continua responsável pelo teste UI→Application via recorder. FR-014 e Browser continuam sem PASS até resolver residual DNS e concluir os testes runtime.



## Snapshot live — 2026-12-26 — PRs #23–#26

Estado consultado no GitHub:
- PR #23 Draft/open, base `mission/M0012-discovery-integration`, HEAD `228b95695a488d9967de312311a25ff2c0ecb857`, mergeable. CI #1638 / run `51937937750`: **Windows x64 SUCCESS; Windows 11 ARM64 host / x64 target SUCCESS; RustSec/SBOM FAIL**. Os dois jobs Windows completaram. O log ARM64 confirma SHA-512 por metadados NuGet oficiais e DLL WebView2 x64 preparada com validação PE/Authenticode. Smoke da janela principal terminou ExitCode 0. O gate total permanece vermelho por RustSec.
- PR #24 Draft/open, base M0012, HEAD `bdd3b3d71c5d55afc0e8d783d0c4f3f394b6c1dc`, mergeable. CI #1649 / run `51939990235` estava `in_progress`; audit R5 já falhou pelos advisories, e os dois jobs Windows ainda estavam ativos. O teste GPUI foi atualizado para fazer primeiro draw, scroll-to-bottom, segundo draw e então conferir painel/botão Browser. A falha #1644 (viewport/scroll sem primeiro layout) permanece no histórico, não como resultado do HEAD atual.
- PR #25 Draft/open, base M0012, HEAD documental `ce5e18eacadea30c329bb93f20d53d939812b6cc`, mergeable. Contém revisão estática, correções factuais, handoff e prompt de continuidade; continua apenas documental.
- PR #26 Draft/open, base `fix/M0012-webview2-package-hash`, HEAD `a696003658b1f41965212eb8ec06bd5d0899ee53`, mergeable. CI #1650 / run `51940109284` estava `in_progress`; RustSec/SBOM já falhou e os dois jobs Windows estavam ativos. O fixture exige janela WebView2 separada, NavigationCompleted success, origem HTTPS example.com/, título Example Domain, captura, WM_CLOSE sem encerrar janela principal e cleanup ou DACL protegida de perfil.
- Main SHA `4940282a88f95b113654cf379df26d96cdd484f2`; nenhuma PR foi mesclada/fechada ou marcada Ready.

### Gate de dependências R5

O audit global continua bloqueado por RUSTSEC-2024-0436 (`paste 1.0.15`, unmaintained) e RUSTSEC-2026-0192 (`ttf-parser 0.25.1`, unmaintained). O lockfile associa `paste` ao grafo AVIF `rav1e`/imagem; `ttf-parser` está no grafo de renderização/fontes GPUI e outros renderizadores. Nenhuma allowlist, waiver ou redução de `--deny warnings` foi feita. Sem correção upstream compatível ou decisão humana formal, R5 permanece OPEN.


## Atualização M0012 — smoke Browser e upstream R5 — 2026-12-26

| ID | Estado | Evidência / próximo controle |
|---|---|---|
| M0012-R5 | **OPEN — AUDIT BLOCKED / UPSTREAM REMEDIATION REQUIRED** | CI #1638 e #1650 geraram e validaram SBOMs, mas cargo audit --deny warnings falhou por RUSTSEC-2024-0436 (paste 1.0.15) e RUSTSEC-2026-0192 (ttf-parser 0.25.1). RustSec declara sem versão patched. O primeiro está no grafo AVIF/rav1e; o segundo é dependência GPUI 0.3.0. pastey é uma alternativa potencial que exige provar compatibilidade de macro/alias/licença; skrifa é alternativa para parser de fontes, mas não drop-in e requer migração upstream GPUI. Não adicionar patch/override ad hoc.
| M0012-R6 | **PARTIALLY MITIGATED — RUNTIME SMOKE PASS / DNS OPEN** | CI #1650 / run 51940109284: janela WebView2 separada, NavigationCompleted success, https://example.com/, title Example Domain, captura e fechamento PASS no Windows 11 ARM64 host / x64 target. Perfil ficou retido por arquivos bloqueados; DACL protegida e principals permitidos foram verificados. DNS rebinding de sub-recursos, Win10 22H2, host x64 Browser e crash recovery seguem abertos.
| M0012-R2/R8 | **OPEN — RESOLVER/CANCELATION RESIDUAL** | Smoke Browser não altera nem fecha o risco do resolvedor DNS do SO bloqueante. Requer arquitetura de rede que valide/pine IP por conexão e testes de cancelamento/crash. |

### Execuções recentes
- #1638 / run 51937937750, PR #23: Windows x64 PASS, Windows 11 ARM64 host/x64 target PASS; RustSec FAIL.
- #1650 / run 51940109284, PR #26: Windows x64 PASS, GUI ARM64/x64 PASS com Browser runtime smoke; RustSec FAIL. Artifact 17909895653, SHA-256 5b05150195c8da1fa3a20ef6849036cf9ae0daf9eeae000cfbc98cfc674a799c.
- #1651 / run 51963505573, PR #24, HEAD dbc1b2bf864faa3575f12601507260a5478bc15a: em andamento na última consulta. Browser panel foi reposicionado antes do inventário MCP para tornar o teste de clique visível sem scroll sintético.
- Nenhuma allowlist RustSec, waiver ou redução de --deny warnings foi introduzida. Nenhum PR foi mesclado; main permaneceu inalterada.

## Atualização de implementação do filtro source-aware — PR #27 — 2026-12-26

- PR #27 Draft/open, branch `fix/M0012-webview2-source-kind-fail-closed`, base `fix/M0012-webview2-package-hash`, HEAD atual `4a4c8c58f5bfec62480ce73bf3ea7efd91d6c764`.
- Vendor local do `windows-webview 0.101.0` no snapshot upstream `microsoft/windows-rs@cdb96e7fe28ed59414ae756b7f5bd627a6d6f189`; licenças MIT/Apache preservadas.
- A alteração em `protocol.rs` exige `ICoreWebView2_22` e usa `AddWebResourceRequestedFilterWithRequestSourceKinds` com source kinds ALL e resource context ALL; o erro QueryInterface agora propaga e não existe fallback para a API legada.
- CI #1657 / run `51966455977` demonstrou uma falha de configuração do vendoring: faltavam features `std` e `proc-macros` de `windows-core`, provocando macros `implement_decl_sta` ausentes e erros COM em cascata. Ajustado o manifest para ativar essas features e normalizado o lockfile. Também removido o diagnóstico temporário e restaurados os comandos `--locked`.
- CI #1658 / run `51967123207`, no HEAD atual, estava em execução nos jobs Windows x64, GUI ARM64/x64 e RustSec/SBOM na última consulta. Nenhum PASS do wrapper é reivindicado até compilar nos dois alvos e executar os testes.
- A mudança remove o fallback legado, mas não prova ainda que iframe cross-origin/service workers/shared workers chegam ao callback no Runtime efetivo. A CI #1650 anterior validou apenas a navegação top-level `example.com`.

## Atualização do teste de UI — PR #24 — 2026-12-26

- A inspeção dos testes GPUI mostrou que `debug_bounds` requer `debug_selector`; `.id(...)` sozinho não cria o seletor consultável pelo teste.
- O painel `mcp-isolated-browser-panel` e o botão `browser-open-session` agora têm seletores de depuração explícitos. O teste usa `runtime_with_reviewable_mcp_tools()`, o mesmo fixture da cobertura MCP que já passa, em vez do registro MCP vazio.
- PR #24 continua Draft/open. CI #1656 / run `51966208078`, HEAD `3dda0b5512dac9bc1f6389f721e6c21f437f44d7`, ainda estava executando os dois jobs Windows; RustSec/SBOM falhou pelos advisories já conhecidos.
- Não promover o teste de UI a PASS até que o teste `browser_launch_requires_explicit_click_and_delegates_typed_https_url` passe no x64 e no ARM64 host/x64 target.



## Atualização posterior — 2026-12-26 — Browser runtime #1650 e correção do teste UI

### PR #26 — evidência runtime confirmada

CI #1650 / run `51940109284`, HEAD `a696003658b1f41965212eb8ec06bd5d0899ee53`:
- Job Windows 11 ARM64 host / x64 target: **SUCCESS**.
- Job Windows x64 MSVC: **SUCCESS**.
- Log: `PASS: WebView2 NavigationCompleted success; source=https://example.com/; title=Example Domain.`
- Captura separada da janela Browser produzida.
- WM_CLOSE fechou a janela Browser; processo principal saiu com ExitCode=0.
- O perfil permaneceu no disco após o fechamento; script validou DACL protegida com apenas usuário atual, SYSTEM e Administrators. Isso comprova ACL segura, não cleanup efetivo.
- Artifact GUI: https://github.com/lmacrifilho-prog/Capri/actions/runs/51940109284/artifacts/17909895653
- RustSec/SBOM permanece FAIL; quatro SBOMs CycloneDX foram geradas e publicadas.

### PR #24 — correção do teste GPUI

- CI #1644 e #1649 falharam na asserção de que `mcp-isolated-browser-panel` estava montado; o teste tentava trocar de rota depois do primeiro render e depender de scroll/layout.
- O teste agora inicializa `CapriRootView` diretamente em `AppRoute::McpServers`, desenha a árvore inicial e testa o contrato de lançamento explícito, sem pretender validar navegação lateral.
- HEAD atual: `013149aa5155f1aca53082c187e24be0d3efd3be`.
- CI #1659 / run `51967334595` foi criada para esse HEAD e estava queued na última consulta. Não declarar PASS até concluir os jobs Windows e inspecionar o teste específico.

### Segurança e governança

- `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`.
- PRs #23–#26 continuam Draft; nenhuma mesclagem/Ready foi feita.
- PR #26 comprova navegação top-level em runner, mas não DNS pinning/rebinding de sub-recursos, redirects adversariais, autenticação ou crash recovery.
- R5 continua bloqueado por RUSTSEC-2024-0436 (`paste 1.0.15`) e RUSTSEC-2026-0192 (`ttf-parser 0.25.1`); não criar allowlist/waiver nem enfraquecer audit.
- FR-014 e Browser não podem ser promovidos a PASS global antes da resolução do DNS residual e dos critérios de lifecycle/segurança.


## Snapshot live — UI PASS ARM64, release fork exata e teste cross-origin — 2026-12-26

- **PR #24** Draft/open, HEAD `013149aa5155f1aca53082c187e24be0d3efd3be`, base `mission/M0012-discovery-integration`. CI #1659 / run `51967334595`: GUI Windows 11 ARM64 host/x64 target **SUCCESS**. Logs confirm `147 passed` Application tests and `34 passed` GPUI tests; o teste `browser_launch_requires_explicit_click_and_delegates_typed_https_url` passou. Artifact GUI #17919577207, 28 arquivos, SHA-256 `da9221192f04e9dea0f351c89440d5afb81e055fa5d96d486fa0af48b85ba761`. Job Windows x64 ainda `in_progress`; RustSec/SBOM FAIL pelos dois advisories.
- **PR #27** Draft/open, HEAD `f729cfaac9ac5fce18e87d1cd57e2755efd3b9c7`, base `fix/M0012-webview2-package-hash`. O fork foi substituído pela fonte exata do pacote publicado `windows-webview 0.101.0`, upstream commit `ac9f713f12ba61f08ad93636c7b5d602988b8320` (VCS metadata .cargo_vcs_info.json). Só `protocol.rs` altera comportamento: exige `ICoreWebView2_22` e source kinds ALL + resource context ALL; QueryInterface failure não cai no filtro legado. CI #1663 / run `51968279917`: RustSec/SBOM FAIL; jobs Windows x64 e GUI ARM64/x64 ainda `in_progress` na última consulta. Não existe PASS do wrapper até as duas compilações encerrarem.
- **PR #28** Draft/open, HEAD `6fa7eae51715bc970d59be33dc729124389159d3`, base `fix/M0012-webview2-source-kind-fail-closed`. CI #1664 / run `51968734796` estava em progresso. O fixture injeta iframe para `https://example.org/` depois da navegação inicial `example.com`; o handler aplica BrowserNavigationPolicy, registra marcador local e responde HTML estático. PowerShell exige a URI exata, provando que a requisição cross-origin alcançou o callback sem ir à rede externa.
- **PR #26** permanece Draft/open, HEAD `a696003658b1f41965212eb8ec06bd5d0899ee53`; CI #1650 já passou os dois jobs Windows e comprovou navegação top-level, captura e fechamento. O perfil foi retido com DACL protegida.
- `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`; nenhuma PR foi mesclada ou marcada Ready.
- Browser ainda não fecha FR-014: o novo teste #28 cobrirá iframe cross-origin se passar, mas workers, DNS pinning/rebinding, host x64 Browser, Windows 10 22H2, cleanup físico e crash recovery continuam sem prova. R5 permanece aberto por paste/ttf-parser.


## Atualização live — UI PASS, source-kind fail-closed e fixture cross-origin — 2026-12-26

- **PR #24 / CI #1659** — HEAD `013149aa5155f1aca53082c187e24be0d3efd3be`: Windows x64 PASS; Windows 11 ARM64 host/x64 target PASS; teste `browser_launch_requires_explicit_click_and_delegates_typed_https_url` PASS. GUI runner: 147 testes Application e 34 GPUI aprovados. Artifact `17919577207`, 28 arquivos, SHA-256 `da9221192f04e9dea0f351c89440d5afb81e055fa5d96d486fa0af48b85ba761`. RustSec/SBOM FAIL apenas pelos advisories transitivos; PR permanece Draft.
- **PR #27 / CI #1663** — HEAD anterior `f729cfaac9ac5fce18e87d1cd57e2755efd3b9c7`: GUI Windows 11 ARM64 host/x64 target SUCCESS com build release e smoke da janela principal; o job x64 foi cancelado por um novo commit que remove warnings redundantes. O log mostrou que o wrapper compilou e a API source-kind-aware passou no GUI runner. HEAD atual `63cd645091e7848cf8b0f21d3bab06b55b951f7a` remove dois blocos unsafe redundantes no cast COM; CI #1665 / run `51969538585` está ativa nos dois jobs Windows e RustSec.
- **PR #28 / CI #1664** — HEAD `6fa7eae51715bc970d59be33dc729124389159d3`, base #27: fixture injeta iframe cross-origin para `https://example.org/`, marca localmente o evento source-aware e responde HTML estático, sem rede externa. O PowerShell exige a URI exata no marcador. CI #1664 / run `51968734796` estava em andamento nos jobs Windows; RustSec/SBOM já havia falhado pelos advisories conhecidos.
- **Fonte do fork #27:** pacote publicado `windows-webview 0.101.0`, VCS commit `ac9f713f12ba61f08ad93636c7b5d602988b8320`; somente o helper de registro do filtro em `protocol.rs` é alterado para exigir `ICoreWebView2_22` sem fallback legado. A primeira tentativa com master posterior foi descartada por incompatibilidade de macros; não é a base atual.
- **Segurança ainda aberta:** o fixture #28 prova somente iframe cross-origin. Service workers/shared workers continuam por testar. DNS rebinding/TOCTOU e pinning ao socket não foram implementados. Runtime smoke #1650 mantém prova top-level e lifecycle em Windows 11 ARM64/x64, mas perfil físico ficou retido com DACL protegida. Win10 22H2, host x64 Browser, crash recovery e cleanup físico seguem pendentes.
- **R5:** cargo audit continua FAIL por RUSTSEC-2024-0436 (paste 1.0.15) e RUSTSEC-2026-0192 (ttf-parser 0.25.1). Nenhuma allowlist/waiver ou relaxamento do gate.
- Todas as PRs #22–#28 permanecem Draft/open. Main continua `4940282a88f95b113654cf379df26d96cdd484f2`. M0012 segue `IN_PROGRESS / NOT_READY_FOR_DONE` e FR-014 continua Must.


## Atualização de execução e lifecycle — 2026-12-26

- **PR #24 / CI #1659 / run 51967334595:** encerrada. Windows x64 MSVC e Windows 11 ARM64 host / x64 target **SUCCESS**. O teste `browser_launch_requires_explicit_click_and_delegates_typed_https_url` passou; o runner GUI registrou 147 testes Application e 34 GPUI aprovados. O único job vermelho foi RustSec/SBOM, pelos dois advisories listados abaixo. PR permanece Draft.
- **PR #27 / CI #1665 / run 51969538585:** Windows x64 e GUI ARM64 host / x64 target **SUCCESS**; RustSec/SBOM falhou apenas no passo de audit. A alteração exige `ICoreWebView2_22` e mantém o filtro source-kind-aware sem fallback legado.
- **PR #28 / CI #1664 / run 51968734796:** Windows x64 e GUI ARM64 host / x64 target **SUCCESS**; RustSec/SBOM falhou apenas no audit. O smoke confirma que o iframe cross-origin `https://example.org/` alcança o callback source-aware e recebe resposta HTML local; não prova DNS pinning, service workers ou shared workers.
- **PR #23 / branch `fix/M0012-webview2-package-hash`:** HEAD atualizado para `e712ae532254444bdf27a891104f3e1e574035d7`. Adicionada limpeza de perfil WebView2 com até nove tentativas, intervalo de 250 ms, somente para os erros Win32 32/33 (sharing/lock violation); NotFound é idempotente. Erros de ACL/permissão não são repetidos, a DACL não é alterada e o fallback mantém o diretório protegido em caso de falha. Incluídos testes unitários para retry transitório e falha imediata de permissão.
- **Validação da limpeza:** CI #1666 / run 51988170787 falhou apenas porque `cargo fmt --check` apontou uma linha em branco adicional; isso foi corrigido no commit `e712ae5`. CI #1667 / run 51988312526 foi disparada no HEAD corrigido e está **IN_PROGRESS** nos dois jobs Windows e no audit RustSec/SBOM. Não declarar PASS antes do encerramento.
- **PR #26 / CI #1650 / run 51940109284:** smoke de runtime WebView2 segue comprovado para navegação top-level em `https://example.com/`, título `Example Domain`, captura da janela isolada e WM_CLOSE sem encerrar a janela principal. O perfil ficou retido com DACL protegida; o novo helper de retry ainda precisa de comprovação no smoke Browser real. PR permanece Draft.
- **R5 / dependências:** `ttf-parser 0.25.1` é alcançado pelo GPUI 0.3.0 e o advisory RUSTSEC-2026-0192 não lista versão corrigida; `paste 1.0.15` aparece por uma cadeia opcional de AVIF (`image → ravif → rav1e`) e não aparece no grafo de dependências normal/build Windows x64 verificado, embora continue no lockfile auditado. O cargo-audit continua com `--deny warnings`; não adicionar waiver, allowlist ou exclusão artificial. Tratar remoções/upgrades somente com substituição compatível e validação completa.
- **Estado de fechamento:** M0012 continua `IN_PROGRESS / NOT_READY_FOR_DONE`; FR-014 permanece Must e Browser permanece parcial. DNS rebinding/TOCTOU e pinning ao socket, redirects adversariais, workers, crash recovery, cleanup físico no Browser runtime e cobertura adicional de plataformas ainda não estão comprovados. CR-0001 continua DRAFT — AWAITING HUMAN DECISION.
- **Governança:** todas as PRs continuam Draft/open; nenhuma mesclagem foi feita. `main` permanece em `4940282a88f95b113654cf379df26d96cdd484f2`.


## Atualização de continuidade — 2026-12-26 (18:28 UTC)

- **PR #23 / CI #1668 / run 51988850828:** HEAD `a2432abe8d40a36840a37d5da512141892ced9f0`. O cleanup usa retry limitado para Win32 32/33, NotFound idempotente e falha imediata em ACL/permissão. A etapa RustSec terminou FAIL apenas no audit; SBOM foi gerada, validada e enviada. Os dois jobs Windows permanecem IN_PROGRESS na etapa de validação/build. O HEAD precisa completar Windows x64 e ARM64 host/x64 target antes de ser considerado validado.
- **PR #26 — Browser runtime smoke:** HEAD atualizado a `0764f0ab7f9dd1b0ded4cb51d3af4514d4e92a2c` com o mesmo helper e os testes unitários, preservando a instrumentação BrowserSession. Nenhuma nova execução CI foi associada ao SHA nas consultas; portanto a remoção física do perfil WebView2 ainda não foi comprovada neste HEAD. CI #1650 do HEAD anterior segue evidência válida de navegação top-level, screenshot, WM_CLOSE e DACL restrita, mas o perfil persistiu.
- **PR #29 / CI #1670 / run 51989459600:** HEAD atual `f78ea94416e82401c031d58ff809e10547f404aa`. A primeira tentativa #1669 foi cancelada quando o commit seguinte corrigiu uma divergência de Rustfmt; o HEAD anterior não chegou aos testes funcionais. A execução #1670 está IN_PROGRESS nos dois jobs Windows e no audit. O incremento rejeita literais IPv6 de transição/especiais (IPv4-compatible, 6to4, Teredo/protocol-assignment, NAT64, site-local, discard-only e documentação), e adiciona vetores negativos/positivos; **não resolve DNS nem fixa IP no socket**.
- **R5:** o audit no #1668 permanece vermelho por RUSTSEC-2024-0436 (`paste 1.0.15`) e RUSTSEC-2026-0192 (`ttf-parser 0.25.1`). Os avisos são de crates não mantidos, sem versões corrigidas indicadas; `ttf-parser` é dependência ativa via GPUI, enquanto `paste` está no lockfile pela cadeia AVIF opcional e fora do grafo Windows x64 normal/build inspecionado. Manter `cargo audit --deny warnings`; sem waiver, allowlist ou ocultação.
- **Segurança Browser:** o gate DNS rebinding/TOCTOU com pinning ao socket permanece aberto; também pendem redirects adversariais, service/shared workers, crash recovery, cobertura de Win10 22H2/host x64 Browser e cleanup real do perfil no BrowserSession após o novo helper.
- **Governança:** PRs #23–#29 permanecem Draft/open. Nenhum merge foi executado. `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`. M0012 permanece `IN_PROGRESS / NOT_READY_FOR_DONE`; FR-014 continua Must; CR-0001 continua DRAFT — AWAITING HUMAN DECISION.


## Atualização de evidências M0012 — 2026-12-26

- **R5 / supply chain:** CI #1668 e #1670 concluíram os dois alvos Windows, mas o audit continua falhando por RUSTSEC-2024-0436 (`paste 1.0.15`) e RUSTSEC-2026-0192 (`ttf-parser 0.25.1`). As SBOMs foram geradas/validadas/publicadas. RustSec não indica versões corrigidas. `pastey 0.2.3` e `macro_paste 1.1.34` são alternativas candidatas para prova isolada de compatibilidade, não substituições aprovadas. GPUI 0.3.0 continua dependente de `ttf-parser ^0.25`; migração para `skrifa` é trabalho de stack/upstream. Não usar ignore/waiver ou override sem validação.
- **Risco DNS/Browser:** PR #29 passou a CI nos dois targets e a suíte `browser_navigation_policy` cobriu os novos vetores IPv6. Isso endurece somente IPs literais; não fecha resolução DNS, rebinding/TOCTOU ou pinning ao socket. Redirects, workers, crash recovery e matriz de SO permanecem abertos.
- **Cleanup/lifecycle:** PR #26 HEAD `c6626b5d5a3589a2a49e63ee3f681e2ffdbc5bde` acrescentou dois testes unitários de limite/idempotência, mas não há CI para esse SHA. A prova física de remoção do perfil continua NOT_VERIFIED; o runner #1650 observou perfil retido com DACL protegida.
- **Governança:** CR-0001 continua DRAFT — AWAITING HUMAN DECISION; FR-014 continua Must. Nenhum risco crítico foi aceito ou rebaixado.

## Atualização de risco PR #26 e WebView2 proxy — 2026-12-26

- PR #26 voltou a `mergeable=true` após sincronização sem perda de histórico; HEAD atual `7beddce1045a92380130376fce5897b361d8ac50`. CI #1673 / run `52025293874` é a validação atual, ainda em execução no snapshot. Falha rustfmt #1671 corrigida; #1671/#1672 canceladas. Cleanup real segue NOT_VERIFIED.
- Browser proxy: Microsoft não recomenda browser flags em produção; `proxy-server` afeta só HTTP/HTTPS e `proxy-bypass-list` permite bypass direto para hosts listados. Não usar flag Chromium como fronteira única. WebResourceRequested suporta `GetDeferral` e resposta fornecida pelo host, mas Request pode estar sem alguns headers tardios; relay completo precisa preservar semântica HTTP e bloquear canais fora da API.
- PR #27 tem source-kind-aware filter sem fallback legado e CI #1665 passou nos dois alvos, mas o código está em branch Draft separada. Integração runtime e BrowserSession abrangente seguem por provar.

## R5 — análise precisa do caminho de dependências — 2026-12-26

A inspeção do manifesto publicado de `gpui 0.3.0` em Docs.rs corrigiu a hipótese inicial sobre AVIF:

- GPUI declara `image 0.25.1` com `default-features = false` e habilita explicitamente bmp/dds/exr/ff/gif/hdr/ico/jpeg/png/pnm/qoi/rayon/tga/tiff/webp; **não habilita `avif`**. Fonte: https://docs.rs/crate/gpui/0.3.0/source/Cargo.toml, bloco `[dependencies.image]`.
- O manifesto do `image 0.25.10` define `default-formats` incluindo `avif`, e `avif` habilita `ravif`; mas GPUI desliga os defaults e não pede AVIF. Fonte: https://docs.rs/crate/image/0.25.10/source/Cargo.toml.
- Por isso, o caminho `gpui -> image -> ravif -> rav1e -> paste` está registrado no Cargo.lock por dependências opcionais, mas não é ativado pelo conjunto de features do GPUI 0.3.0. Isto é consistente com a inspeção do grafo de produção Windows x64 na CI. **Não remover nem substituir `paste` só por causa deste ramo opcional sem validar também todos os demais feature sets**; o audit de lockfile continuará sinalizando o pacote.
- Em contraste, GPUI depende diretamente de `ttf-parser = "0.25"`, sem opcionalidade. Fonte: mesmo manifesto GPUI, bloco `[dependencies.ttf-parser]`. O advisory RustSec não informa versão corrigida e recomenda `skrifa` como alternativa, mas não é uma troca drop-in comprovada para o font stack atual.
- RustSec classifica ambos advisories como INFO/unmaintained e registra nenhuma versão patched: [RUSTSEC-2024-0436](https://rustsec.org/advisories/RUSTSEC-2024-0436.html) e [RUSTSEC-2026-0192](https://rustsec.org/advisories/RUSTSEC-2026-0192).

**Decisão operacional R5:** não introduzir waiver, ignore, allowlist, override ou downgrade da auditoria. Classificar `paste` como pacote presente no lockfile por feature opcional não ativada no GPUI 0.3.0; continuar tentando resolver a origem de lockfile de modo upstream/compatível, e manter `ttf-parser` como dependência ativa de GPUI bloqueadora de R5 até migração/adaptação upstream para parser mantido ou decisão formal de risco.

## R5 — follow-up upstream font stack — 2026-12-26

A análise do upstream revelou uma rota verificável para remover `ttf-parser` do grafo de texto sem substituir APIs manualmente:

- O GPUI atual no commit `dae5f99965b8da7f845223060411f6ad9058de72` já usa `skrifa 0.50` e `resvg/usvg 0.51`; seu manifesto não tem mais dependência direta `ttf-parser`. Ainda assim, seu Cargo.lock inclui `ttf-parser 0.25.1` por `cosmic-text 0.19.0 -> fontdb 0.23.0` (usado pelo text backend WGPU/cosmic-text).
- A upstream cosmic-text PR [#526 — chore: bump fontdb to 0.24](https://github.com/pop-os/cosmic-text/pull/526) foi mergeada em 20-09-2026. O manifesto atual de cosmic-text na branch main declara `fontdb = "0.24"`; a mudança do fontdb 0.24 remove sua dependência em `ttf-parser`. A release publicada `cosmic-text 0.19.0` consultada ainda declara `fontdb 0.23`, portanto apontar somente para a release não basta.
- **Candidato a teste isolado:** pin de GPUI e cosmic-text para revisões upstream explícitas que contenham, respectivamente, migração para skrifa/usvg 0.51 e merge #526. Exige atualizar Cargo.lock e executar matriz Windows/Linux/macOS, incluindo screenshot e text-system golden tests. Não implementar via override sem lockfile regenerado e provas.
- `paste` permanece diferente: o caminho de `ravif/rav1e` é opcional e desativado no GPUI por `image default-features=false` e formatos explícitos sem AVIF; mas o pacote opcional ainda aparece no Cargo.lock e o audit estrito o sinaliza. A solução para o audit completo requer upstream remover/modernizar essa aresta do manifesto de `image` ou estratégia equivalente revisada; não fingir que a ausência no target Windows equivale a remoção do lock.

O commit upstream GPUI consultado é uma referência de investigação, não atualização incorporada à Capri.