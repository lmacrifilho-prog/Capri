# Baseline de requisitos — Capri 1.0

**ID:** CAPRI-1.0-RB-0.1  
**Versão:** 0.1 — aprovada em 2026-12-14  
**Estado:** APPROVED  
**Missão de origem:** M0002 — Requisitos e critérios de aceitação da 1.0  
**Data:** 2026-12-14  
**Produto:** aplicativo desktop local Capri, Rust + GPUI (DEC-001/002).

> Esta versão foi explicitamente aprovada pelo responsável de produto por meio da aprovação do AC-M0002-07 em 2026-12-14. A aprovação ratifica os requisitos, prioridades e limites descritos aqui; não encerra escolhas de implementação que permanecem listadas em `OPEN_PRODUCT_DECISIONS.md`.

## 1. Objetivo e fronteira do produto

Capri 1.0 é uma aplicação desktop local para conversar com modelos configurados pelo usuário, manter contexto e histórico locais, acionar tools/Skills e agentes sob limites, usar integrações externas explicitamente configuradas e oferecer observação/ação assistida do desktop, além de um painel operacional integrado.

O usuário permanece autoridade sobre permissões e aprovações. Conteúdo de modelos, páginas, arquivos, Skills, agentes, MCP e ferramentas externas é dado não confiável. Uma solicitação do modelo nunca é autorização para produzir efeito externo.

A baseline define comportamento observável e resultados de produto. Ela não escolhe crates, protocolos concretos, banco de dados, SDK, versão GPUI, serviço de instalação ou implementação física; esses itens pertencem à M0003 ou missões posteriores.

## 2. Priorização

- **Must:** indispensável para declarar a 1.0; precisa de evidência aprovada antes do release.
- **Should:** importante, mas a ausência pode ser aceita por release notes e decisão de risco explícita.
- **Could:** opcional; não bloqueia 1.0 e não pode ser apresentado como entregue.
- **Pending decision:** proposta ainda sem autoridade de baseline. Não entra como decisão aprovada até confirmação humana.

## 3. Requisitos funcionais

| ID | Prioridade | Requisito e condição verificável | Missão/AC principal |
|---|---|---|---|
| FR-001 | Must | A aplicação deve iniciar e encerrar sem perder silenciosamente estado já confirmado; falha de inicialização deve informar causa acionável. | M0005 / AC-M0005-01,02,05 |
| FR-002 | Must | Shell deve expor navegação prevista, estados vazio/loading/error, foco e navegação por teclado nos fluxos principais. | M0006 / AC-M0006-01,03,04,05 |
| FR-003 | Must | Usuário deve configurar e selecionar ao menos um par provider/model efetivamente suportado e identificado; configuração inválida não pode ser ativada. | M0007 / AC-M0007-01,02,05,06 |
| FR-004 | Must | Usuário deve criar conversa, enviar mensagem e receber resposta completa ou streaming quando suportado; mensagens devem permanecer ordenadas. | M0008 / AC-M0008-01,02,03 |
| FR-005 | Must | Histórico deve persistir localmente, sobreviver ao restart e permitir exclusão conforme política divulgada; sincronização em nuvem não é automática. | M0008 / AC-M0008-02,07 |
| FR-006 | Must | Usuário deve solicitar cancelamento; o estado final deve distinguir cancelado, cancelamento solicitado, falha e conclusão tardia incerta. | M0008 / AC-M0008-03,05,06 |
| FR-007 | Must | Capri deve oferecer registry de tools com IDs estáveis, schemas, origem, versão, capabilities e classe de risco. | M0009 / AC-M0009-01,02 |
| FR-008 | Must | Tool desconhecida, input inválido, output inválido ou excessivo deve ser rejeitado/limitado antes de contaminar execução ou conversa. | M0009 / AC-M0009-01,06 |
| FR-009 | Must | Toda operação com efeito colateral deve passar por policy; ações sensíveis exigem aprovação específica, válida e vinculada ao alvo/parâmetros/efeito. | M0009 / AC-M0009-02,03,04; M0014 / AC-M0014-01,02,03 |
| FR-010 | Must | Operações relevantes devem produzir audit events sanitizados, correlacionáveis e sem credenciais ou conteúdo privado por padrão. | M0009 / AC-M0009-07; M0015 / AC-M0015-03 |
| FR-011 | Must | Importar/listar/inspecionar Skill não executa conteúdo; origem, versão, hash/integridade, licença e capabilities devem ser apresentados antes da ativação. | M0010 / AC-M0010-01,02,03 |
| FR-012 | Must (limitado) | Skill aprovada só pode invocar capabilities registradas e autorizadas pelo registry/policy; execução de script arbitrário não é permitida por padrão e requer sandbox e aprovação específica se proposta. | M0010 / AC-M0010-03,04,06,07 |
| FR-013 | Must | Agentes/tarefas devem possuir estados explícitos, dependências sem ciclos, limites finitos de profundidade/concorrência/budget, cancelamento e tratamento de falha parcial. | M0011 / AC-M0011-01,02,03,04,05,06,07 |
| FR-014 | Must (limitado) | Integrações browser/MCP devem ser adicionadas/configuradas explicitamente, desabilitadas por padrão, com ferramentas/escopos revisados e revogação. | M0012 / AC-M0012-01,02,03,04,05,06,07 |
| FR-015 | Must (modos delimitados) | Computer Use deve separar OBSERVE, sem mutação, e ASSISTED_ACTION, uma ação por vez com preview, aprovação e verificação posterior. AUTOMATION_SESSION não é incluída por padrão. | M0013 / AC-M0013-01..06; M0014 / AC-M0014-01..07 |
| FR-016 | Must | Painel próprio deve refletir estado real do runtime, tarefas, permissões, logs sanitizados e operações, sem caminho alternativo que contorne policy. | M0015 / AC-M0015-01..06 |
| FR-017 | Should | Usuário pode exportar diagnóstico sanitizado, com preview de conteúdo e sem secrets por padrão. | M0015 / AC-M0015-03 |
| FR-018 | Must | Release deve identificar versão/commit, origem e integridade do artefato, com instalação/desinstalação testadas e documentação de recuperação. | M0018 / AC-M0018-01..06; M0019 / AC-M0019-02,04 |
| FR-019 | Must como decisão | Voz/avatar deve ter decisão formal INCLUDE ou DEFER antes do release; decisão DEFER significa explicitamente fora da 1.0, não entregue. | M0016 / AC-M0016-01..05 |

## 4. Requisitos não funcionais

Todos os NFRs abaixo são **Must** para o release, com implementação e evidência atribuídas às missões relacionadas.

| ID | Categoria | Requisito verificável | Missão/AC principal |
|---|---|---|---|
| NFR-001 | Segurança | Acesso é deny-by-default; ferramenta não registrada, capability não concedida, approval ausente/expirado/reutilizado e tentativa sem revalidação no backend são bloqueados. | M0003 / AC-M0003-03,05; M0009 / AC-M0009-02,03,04; M0017 / AC-M0017-03,04 |
| NFR-002 | Privacidade | Histórico permanece local por padrão; não há sync/telemetria de conteúdo sem consentimento; secrets são separados do histórico e armazenados em mecanismo seguro do SO; logs/exports mascaram segredos; exclusão cobre dados derivados dentro da política declarada. | M0003 / AC-M0003-04,05; M0008 / AC-M0008-04,07; M0015 / AC-M0015-03; M0017 / AC-M0017-04 |
| NFR-003 | Confiabilidade | Falhas de provider/rede/storage têm estado e mensagem próprios; retry automático só ocorre quando idempotência é garantida; não há duplicação nem corrupção silenciosa de conversa. | M0007 / AC-M0007-04,06; M0008 / AC-M0008-06; M0017 / AC-M0017-02 |
| NFR-004 | Responsividade | Rede, disco, parsing, criptografia e operações longas não bloqueiam a thread de renderização; testes verificam UI responsiva durante operação e cancelamento. Metas numéricas só após definir hardware/workload de referência. | M0005 / AC-M0005-04; M0006 / AC-M0006-04; M0017 / AC-M0017-02 |
| NFR-005 | Observabilidade | Operações possuem estados explícitos e correlation ID; logs podem ser exportados sanitizados; status do painel corresponde ao runtime real. | M0009 / AC-M0009-07; M0011 / AC-M0011-06; M0015 / AC-M0015-01,02,03 |
| NFR-006 | Recuperação | Cancelamento/shutdown são propagados quando suportados; operação parcial/incerta nunca é exibida como completa; migração mantém backup e recovery testado antes de escrita incompatível. | M0008 / AC-M0008-03,05,06,07; M0011 / AC-M0011-04,05,07; M0018 / AC-M0018-04 |
| NFR-007 | Compatibilidade | Matriz de teste inclui Windows 10 22H2 x64 e Windows 11 x64, registrando edição/build/hardware; compatibilidade técnica é distinguida de suporte de segurança do fornecedor. | M0004 / AC-M0004-06; M0017 / AC-M0017-05; M0018 / AC-M0018-06 |
| NFR-008 | Manutenibilidade | Contratos e fronteiras permitem testar domínio sem GPUI/rede; dependências direcionais são verificadas e decisões arquiteturais possuem trade-offs. | M0003 / AC-M0003-01,02,07; M0005 / AC-M0005-06; M0017 / AC-M0017-04 |
| NFR-009 | Distribuição | Artefato é identificável por versão/commit e integridade verificável; instalação, upgrade, desinstalação e preservação/remoção de dados são testados. | M0018 / AC-M0018-01,02,03,04,06; M0019 / AC-M0019-02,06 |
| NFR-010 | Licenças/supply chain | Dependências e componentes distribuídos têm versão/revisão e licença verificadas, avisos atendidos e fonte/proveniência identificáveis. | M0004 / AC-M0004-01,05; M0012 / AC-M0012-03; M0017 / AC-M0017-04; M0018 / AC-M0018-02 |

## 5. Escopo funcional da 1.0

### Incluído

- Desktop nativo Windows, Rust + GPUI.
- Shell, navegação, acessibilidade e diagnóstico básico.
- No mínimo um provider/model real, listado e testado; a lista nominal será aprovada e versionada em M0007.
- Conversa, streaming quando suportado, cancelamento, contexto minimizado e histórico local.
- Tools registradas com schemas, validação, policy e auditoria.
- Skills declarativas inspecionáveis, sem execução por importação e sem scripts arbitrários por padrão.
- Agentes/tarefas com budgets finitos, cancelamento, estados e recuperação.
- Integrações browser/MCP apenas configuradas e aprovadas; sem conexão ampla automática.
- Computer Use em OBSERVE e ASSISTED_ACTION limitado; sem sessão autônoma persistente por padrão.
- Painel de operação/desenvolvimento integrado.
- Instalação, documentação e artefatos verificáveis.
- Decisão documentada para voz/avatar antes do release.

### Excluído da 1.0 por padrão

- Execução irrestrita de shell, scripts, binários ou comandos sugeridos por modelo.
- Controle desktop oculto, contínuo ou sem preview/aprovação por operação.
- Bypass de UAC, autenticação ou controles de segurança de aplicativos.
- AUTOMATION_SESSION persistente de Computer Use.
- Sync automático de conversas/arquivos para nuvem própria.
- Captura, retenção ou telemetria de conteúdo por padrão.
- Marketplace público com execução automática de Skills/agents.
- Suporte universal a qualquer provider, modelo, protocolo MCP, navegador, Windows build ou hardware.
- ARM64 até decisão e testes específicos.
- Importação/exportação geral de conversas até decisão própria.
- Updater automático até decisão de distribuição em M0018.
- Voz/avatar até decisão INCLUDE/DEFER em M0016; proposta atual: DEFER, pendente de aprovação.

## 6. Critérios de aceitação transversais

1. Nenhuma operação sensível ocorre apenas porque o modelo a solicitou.
2. Toda ação externa informa alvo, efeito e estado; quando sensível, exige aprovação vinculada à operação exata.
3. Negação, cancelamento, timeout e falha são resultados distintos de sucesso.
4. Dados externos e output de agente/Skill/tool não elevam privilégios nem alteram policy.
5. O produto não declara uma capacidade se ela não estiver implementada, habilitada e validada.
6. Todo requisito Must tem missão, AC e teste/validação rastreáveis na matriz.
7. O release apresenta suporte, limitações, dependências e riscos residuais de forma explícita.

## 7. Regras quantitativas e medição

Não se estabelecem números arbitrários para startup, memória, latência, FPS, tamanho do histórico ou throughput nesta baseline. M0017 deve medir workloads definidos em hardware registrado e propor thresholds com amostras, percentis e tolerâncias. Em contrapartida, limites de segurança (profundidade, concorrência, tamanho, timeout e budgets) não podem ser ilimitados: os valores e caps efetivos devem ser definidos e testados em M0003/M0009/M0011 antes da implementação correspondente.

## 8. Decisões pendentes

Ver `OPEN_PRODUCT_DECISIONS.md`. As decisões pendentes não são tacitamente aprovadas por este documento. A baseline está aprovada. Escolhas de implementação ainda pendentes, ou exceções que alterem escopo, segurança, privacidade, custo ou experiência, exigem decisão específica e Change Request quando aplicável.

## 9. Fontes e precedência

- `PRODUCT_VISION.md`, `V1_SCOPE.md`, `REQUIREMENTS.md`, `USER_JOURNEYS.md`.
- `ACCEPTANCE_TRACEABILITY.md`.
- `01_GOVERNANCE/DECISION_LOG.md`, `SECURITY_RULES.md`, `PRIVACY_AND_DATA_HANDLING.md`, `HUMAN_APPROVALS.md`.
- `03_ARCHITECTURE/` — documentos são direção de referência; decisões físicas pertencem à M0003.
- `04_ROADMAP/PHASE_GATES.md`.

Em conflito, prevalecem segurança/privacidade/autorização, decisões humanas aprovadas e contratos de governança. Esta baseline 0.1 foi aprovada em 2026-12-14 e complementa, sem substituir, DEC-001 a DEC-012.
