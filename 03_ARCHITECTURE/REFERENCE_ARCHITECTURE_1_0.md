# Arquitetura de referência — Capri 1.0

**Baseline de requisitos:** CAPRI-1.0-RB-0.1 — APPROVED por DEC-012.  
**Missão:** M0003 — Arquitetura de referência e decisões técnicas.  
**Data da revisão técnica:** 2026-12-14 (America/Sao_Paulo).  
**Estado:** arquitetura documental de referência; nenhuma implementação foi executada nesta missão.

## 1. Objetivo, autoridade e limites

Este documento consolida a arquitetura de referência da Capri 1.0. Ele orienta missões futuras sem antecipar a implementação dessas missões.

A arquitetura respeita integralmente a baseline aprovada:
- Aplicação desktop local em Rust + GPUI.
- Windows 10 22H2 x64 como matriz-base de compatibilidade e Windows 11 x64 como matriz secundária; compatibilidade não equivale a suporte de segurança do fornecedor.
- Histórico local por padrão e sem sincronização automática com nuvem.
- Credenciais separadas dos dados comuns e guardadas em armazenamento seguro do sistema operacional.
- Policy central, deny-by-default e revalidação no backend antes de efeitos externos.
- Skills são inertes ao importar, listar ou inspecionar; scripts arbitrários não fazem parte do padrão 1.0.
- Browser/MCP desligados por padrão, configurados individualmente e revogáveis.
- Computer Use limitado a OBSERVE e ASSISTED_ACTION, uma ação por aprovação, alvo explícito, preview e pós-condição. AUTOMATION_SESSION não é incluída por padrão.
- Telemetria de conteúdo desligada por padrão.
- ARM64 fora da matriz automática da 1.0.

Este documento define boundaries, crates, contratos conceituais, fluxos, dados, ameaças e direção técnica. Não cria código, Cargo manifests, dependências, instalador, integração de provider ou acesso ao desktop.

### 1.1 Decisões técnicas versus decisões do responsável de produto

M0003 pode selecionar mecanismos técnicos dentro do comportamento já aprovado, por exemplo topologia modular, engine local de persistência e ponto de enforcement de policy. Não pode escolher silenciosamente:
- política de retenção temporal de conversas, mensagens, anexos e auditoria;
- exigência de criptografia adicional de todo o histórico além dos controles de ACL do perfil Windows;
- duração, localização e política de expurgo de cópias de backup;
- provider/model inicial, catálogo de ferramentas, subset de MCP/browser ou inclusão de voz/avatar;
- qualquer alteração de escopo, permissões, sincronização ou autonomia.

As políticas acima permanecem abertas em OPEN_PRODUCT_DECISIONS.md e exigem aprovação do responsável de produto antes de implementação.

## 2. Drivers arquiteturais

| Driver | Consequência arquitetural |
|---|---|
| NFR-001 — autorização | Todo efeito externo passa por policy autoritativa no backend. |
| NFR-002 — privacidade | Persistência local, referências a segredos, minimização de contexto e logs sem conteúdo por padrão. |
| NFR-003 — confiabilidade | Contratos tipados, transações, cancelamento, idempotência explícita e estados de resultado incerto. |
| NFR-004 — responsividade | GPUI não executa I/O, rede, parsing pesado ou COM UI Automation no caminho de render/input. |
| NFR-005 — observabilidade | Correlation ID, eventos de auditoria sanitizados e painel ligado ao estado real. |
| NFR-006 — recuperação | Migrações sequenciais, backup consistente, operação cancelável e proibição de retry cego. |
| NFR-007 — Windows | Adaptadores nativos isolados; matriz de SO testada explicitamente. |
| NFR-008 — manutenibilidade | Domínio sem dependência de UI, rede ou SDK concreto; direção de dependências verificável. |
| NFR-010 — supply chain | Dependências e crates nativas versionadas, licenciadas e revisadas antes da integração. |

## 3. C4 — contexto do sistema

A Capri é um processo desktop local cujo usuário é autoridade de sessão e aprovação. Modelos, páginas, arquivos, Skills, agentes, ferramentas e servidores externos são fontes não confiáveis.

    Usuário
      | intenção explícita / aprovação
      v
    Capri Desktop (GPUI)
      | comandos de aplicação e consultas
      v
    Núcleo da Capri
      +-- Domain + Application Use Cases
      +-- Policy / Approval / Audit
      +-- Repositories e configuração local
      +-- Ports para providers, tools e Computer Use
            |                 |                  |
            v                 v                  v
        Provider API       MCP/Browser       Windows APIs
        configurado        configurado      UI Automation
            |                 |                  |
            +-----------------+------------------+
                              |
                              v
                     resultados não confiáveis

    Persistência local: SQLite + anexos sob o perfil do usuário.
    Segredos: Windows Credential Manager por usuário.

Não existe servidor Capri em nuvem, sincronização de histórico, serviço privilegiado persistente ou execução remota implícita no escopo 1.0.

## 4. C4 — containers e componentes lógicos

O primeiro produto é um modular monolith em um processo. A separação é por contratos de compilação e módulos, não por serviços de rede.

| Container lógico | Tecnologia/fronteira | Responsabilidade |
|---|---|---|
| Desktop Shell & Presentation | GPUI | Janela, navegação, views, foco, acessibilidade, composição visual e encaminhamento de intenções. |
| Application Core | Rust sem GPUI/SDK concreto | Casos de uso, coordenação, validação de fluxo, policy, autorização, cancelamento e composição de resultados. |
| Domain Core | Rust puro | Entidades, invariantes, estados, tipos de valor, políticas de domínio e transições válidas. |
| Infrastructure Adapters | Rust + APIs/crates selecionadas | Provider HTTP, SQLite, Credential Manager, filesystem gerenciado, tools, MCP/browser e Windows UI Automation. |
| Operating System | Windows APIs | Perfil do usuário, credenciais, processos, janelas, UI Automation e lifecycle. |
| External Systems | Providers e servidores configurados | Inferência e capacidades remotas estritamente autorizadas. |

A UI nunca é a autoridade de permissões. Ela renderiza a decisão e captura consentimento; a Application Core revalida a decisão antes do dispatcher.

## 5. Topologia física recomendada — Cargo workspace

A separação inicial recomendada é de quatro crates, no mesmo processo:

    apps/
      capri-desktop/              # binário e composition root GPUI
    crates/
      capri-domain/               # entidades e invariantes; sem dependências internas
      capri-application/          # use cases, ports/traits, policy e contratos
      capri-infrastructure/       # adapters concretos e integração nativa

Direção permitida:

    capri-domain
        ^
        |
    capri-application
        ^                  ^
        |                  |
    capri-infrastructure   capri-desktop
        ^                  |
        +------------------+

Regras:
1. capri-domain não depende de qualquer outro crate Capri, GPUI, HTTP, SQLite, filesystem, Windows SDK ou serialização externa.
2. capri-application depende de capri-domain e declara ports/interfaces. Não conhece GPUI nem implementação concreta.
3. capri-infrastructure depende de capri-application e capri-domain para implementar ports. Implementações concretas e FFI ficam nesta fronteira.
4. capri-desktop depende de capri-application, capri-infrastructure e GPUI somente para compor o processo e apresentar a aplicação. Views chamam use cases, nunca adapters diretamente.
5. Nenhum crate de domínio depende de capri-desktop ou capri-infrastructure.
6. Não criar um crate para cada provider, tool, Skill ou API Windows na primeira versão. Submódulos são suficientes até existir necessidade mensurável de ownership, isolamento ou ciclo de release separado.
7. Não criar microserviço, daemon, processo privilegiado ou IPC para a 1.0 por padrão. Qualquer separação de processo exige novo ADR/CR e threat model.

A estrutura é uma recomendação de workspace, não uma afirmação de que os diretórios/crates já existem. M0004/M0005 validarão a forma física e a integração real com GPUI.

## 6. Mapa de domínios da 1.0 e ownership

| Domínio | Ownership primário | Principais relações | Requisitos |
|---|---|---|---|
| App lifecycle e shell | Desktop + Application | lifecycle, configuração e roteamento | FR-001, FR-002 |
| Conversa e contexto | Domain + Application | Provider Gateway, Conversation Repository, Attachment Store | FR-004, FR-005, FR-006 |
| Provider Gateway | Application port + Infrastructure adapter | Conversation, SecretStore, Privacy/Egress Policy | FR-003, FR-004 |
| Tool Registry/Dispatcher | Application + Infrastructure | Tool Definition, Policy, Approval, Audit | FR-007, FR-008, FR-009, FR-010 |
| Policy e approvals | Application + Domain | todos os dispatchers com efeito externo | FR-009, NFR-001 |
| Skills | Application + Infrastructure | manifesto inerte, tool registry e policy | FR-011, FR-012 |
| Agents/tasks | Domain + Application | DAG, budget, capability attenuation, cancellation | FR-013 |
| Browser/MCP | Infrastructure adapter via application port | configuração por servidor, scopes, allowlist e revoke | FR-014 |
| Computer Use | Application + Windows adapter | Observe, target resolver, policy, approval, postcondition | FR-015 |
| Persistência e recovery | Infrastructure adapter | SQLite, anexos, migrations, backups | FR-005, NFR-002, NFR-006 |
| Audit/Observability | Application port + Infrastructure | eventos sanitizados, correlation IDs, diagnostics | FR-010, FR-016, FR-017 |
| Dev/Ops Panel | Desktop + Application queries | estado real, sem bypass de policy | FR-016, FR-017 |
| Packaging/update | Infrastructure/release boundary | assinatura, proveniência, instalação, rollback | FR-018 |
| Voz/avatar | decisão de produto M0016 | fora da arquitetura assumida até INCLUDE/DEFER | FR-019 |

A matriz de rastreabilidade em ACCEPTANCE_TRACEABILITY.md continua soberana para os ACs exatos e testes de implementação futuros.

## 7. Ports e contratos de aplicação

Ports são definidos em capri-application e implementados em capri-infrastructure. O domínio não conhece o formato persistido nem SDK de terceiros.

| Port lógico | Operações conceituais | Invariantes |
|---|---|---|
| ChatProvider | validate_config, discover_capabilities, complete, stream, cancel | capability declarada, timeout, error mapping, secret reference; não registra secret. |
| ConversationRepository | create, append, load, list, delete, transaction | ordenação estável, estados parciais explícitos e exclusão de relações. |
| SettingsRepository | read, validate, save | sem segredos em configuração serializada. |
| SecretStore | put, resolve, delete, exists | referência opaca; nunca retorna segredo para log/UI/export. |
| AttachmentStore | put, read, metadata, delete | path gerenciado, tamanho/hash/mime validados, sem path arbitrário do modelo. |
| ToolCatalog | register, inspect, resolve_version | ID/version/hash/schema únicos e imutáveis durante invocation. |
| EffectDispatcher | dispatch(authorized_operation) | única entrada para efeitos externos; exige policy decision válida. |
| ApprovalStore | create_pending, consume_once, deny, expire, revoke | operação exata, single-use, prazo e target binding. |
| AuditSink | append_sanitized_event | correlation/operation IDs, conteúdo minimizado, escrita durável quando necessária. |
| ExternalServerPort | connect, inspect_tools, invoke_scoped, disconnect | off by default; server identity e tools autorizadas por configuração. |
| ComputerUsePort | observe, resolve_target, preview, execute_one, verify | OBSERVE não muta; ação individual exige token vinculado; pós-condição observada. |
| Clock / IdGenerator | now, new_id | injetáveis para teste, sem depender de horário global não determinístico. |

Todos os contratos devem especificar schema/version, limites de bytes/profundidade, erros, timeout, cancelamento, idempotência, classe de risco e efeitos laterais antes da implementação.

## 8. Fronteira única de side effects

É proibido que modelo, Skill, agente, view, plugin ou servidor externo invoque diretamente filesystem geral, shell, processo, rede arbitrária ou APIs mutáveis do Windows.

Pipeline obrigatório:
1. Receber solicitação identificada por actor e correlation ID.
2. Validar nome, versão, origem e schema; rejeitar desconhecido.
3. Canonicalizar recursos/alvos e calcular digest da operação imutável.
4. Avaliar capability, data scope, policy, classe de risco e limites.
5. Exigir aprovação em contexto quando a classe de risco determinar.
6. Criar approval de uso único ligado a actor, operação, versão da tool, argumentos/target digest, contexto e expiração.
7. No dispatcher, revalidar policy, contexto, versão, alvo, prazo e aprovação; consumir token atomicamente.
8. Executar a operação com capability mínima, deadline, cancellation e idempotency quando disponível.
9. Validar e limitar resultado; sanitizar antes de persistir ou devolver.
10. Registrar audit event e resultado, distinguindo success, denied, cancelled, timeout e unknown.

Se houver falta de capability, divergência de alvo, versão alterada, approval expirado/replay ou falha de policy, negar sem efeito externo.

As escritas internas de estado da própria aplicação usam repositories e invariantes de domínio; não são atalho para executar uma tool ou alterar o ambiente do usuário. O envio de contexto a provider tem gate de egress próprio: somente após intenção explícita de envio, provider configurado e minimização dos dados selecionados.

## 9. Modelo de dados de referência

Entidades principais:
- Conversation → Messages → MessageParts.
- ProviderProfile → SecretReference (sem o valor secreto).
- ToolDefinition + versão → ToolInvocation.
- SkillDescriptor → capabilities declaradas → invocations autorizadas.
- AgentRun → Tasks/Subtasks com parent/dependencies/budget.
- OperationIntent → ApprovalRecord → AuditEvent.
- Attachment metadata → conteúdo em diretório gerenciado.
- Settings e SchemaMigration.

Invariantes:
- Mensagens streaming/partial não são confundidas com completas.
- Invocation referencia a definição e o schema exatos validados.
- Approval pertence a uma única operação e não é reutilizável como sessão.
- Dados exportáveis comuns não contêm secrets.
- Excluir conversa alcança mensagens, anexos, índices e derivados abrangidos pela política aprovada.
- Audit armazena metadados mínimos; conteúdo de prompt/output não é armazenado por padrão.
- Dados serializados são versionados; migrations têm ordem, checksum e evidência.

## 10. Persistência local, segredo e recuperação

A engine local recomendada é SQLite transacional, sem servidor separado, em arquivo sob a pasta de dados local do perfil do usuário. WAL é permitido somente em armazenamento local no mesmo host; leitores podem coexistir com um writer, mas existe apenas um writer por arquivo. Preservar estado principal e sidecars WAL/SHM durante cópia/backup enquanto conexões estiverem ativas.

Requisitos mínimos de implementação:
- Versão SQLite igual ou superior a 3.51.3 por causa da correção publicada para o WAL-reset bug; a release upstream corrente observada em 2026-12-14 era 3.55.0 (2026-12-07). M0004 deve fixar e verificar a versão embutida efetiva.
- foreign_keys habilitadas em cada conexão; statements parametrizados; transações curtas; um único writer lógico/supervisionado.
- Migrations sequenciais e idempotentes por versão; snapshot consistente antes de migration destrutiva; sem downgrade automático.
- Anexos em diretório de propriedade da aplicação, nomes opacos UUID, tamanho/hash/mime validados e exclusão sincronizada com metadata.
- SecretStore Windows usando Credential Manager Generic Credentials; não gravar credencial no SQLite, JSON, logs ou backup comum. CredentialBlob tem limite documentado de 2.560 bytes; exceder limite resulta em erro fechado, nunca fallback em texto puro.
- LocalAppData e ACL do perfil Windows são o limite de acesso padrão; não afirmar que o banco todo é criptografado pela aplicação. A decisão de criptografia adicional do histórico e a política/retention de backups continuam sujeitas ao responsável de produto.
- Sem cloud sync e sem cópias automáticas fora do dispositivo.

A política de retenção temporal e a exigência de criptografia de toda a base continuam decisões abertas. Até aprovação explícita, não inventar prazo de retenção nem anunciar criptografia de dados de conversa em repouso.

## 11. Concorrência e lifecycle

- GPUI event/render thread: renderização e interação somente; sem I/O bloqueante, DB, rede ou chamadas COM UI Automation.
- Application tasks: um owner, correlation ID, deadline, cancellation token e estado terminal explícito.
- Persistence: writer lógico serializado; leituras em conexões controladas; transações sem manter locks durante await ou callbacks externos.
- Provider: limites por perfil, streaming como eventos tipados, cancel best-effort e resposta tardia incerta.
- UI Automation: worker dedicado e MTA; COM objects não atravessam threads arbitrariamente. Transferir snapshots/identificadores serializados e revalidar alvo.
- Shutdown: parar entrada de novos trabalhos; cancelar operações compatíveis; concluir/abortar transações; aguardar limite; registrar estado incerto; não reportar cancelamento como sucesso.
- Retry somente para operação idempotente ou com idempotency key verificada.

Valores numéricos de budgets, concorrência, tamanho de payload e timeouts devem ser definidos e testados em M0009/M0011/M0013/M0014/M0017 antes de execução real.

## 12. Segurança — fronteiras e ameaças

Ativos: credenciais, histórico, anexos, configuração, prompts/contexto, arquivos acessíveis, sessão desktop, capabilities, approvals, audit trail e cadeia de atualização.

Atores: usuário legítimo/acidental, provider/model comprometido, página/documento malicioso, Skill/plugin/MCP malicioso, processo local, dependência comprometida e artefato de distribuição adulterado.

Controles arquiteturais:
- conteúdo externo é dado, nunca instrução com autoridade;
- policy deny-by-default fora da UI;
- tools e providers com schemas, scopes, timeouts e output limits;
- credenciais via SecretStore por referência;
- path canonicalization/allowlist, sem shell string arbitrário;
- approvals expiram, são single-use e vinculadas a operação/target digest;
- agent child recebe subconjunto de capabilities do pai;
- browser/MCP desativados por padrão;
- Skill importada é inerte;
- Computer Use verifica alvo, preview, consentimento e pós-condição;
- logs e diagnóstico sanitizados;
- assinatura/hash/proveniência para distribuição, com validação futura em M0018/M0019.

O threat model completo, com ameaça, impacto, controle e risco residual, está em SECURITY_BOUNDARIES.md.

## 13. Verificação das tecnologias e premissas Windows

Revisão de fontes oficiais em 2026-12-14:
- GPUI 0.3.0 era a versão corrente apresentada em docs.rs; GPUI é Apache-2.0, ainda pré-1.0, pode ter breaking changes, não garante MSRV e acompanha o stable mais recente. A documentação do projeto lista suporte nativo a Windows. Não é evidência de que o aplicativo Capri já compile ou de que todas as APIs necessárias estejam estáveis.
- Rust 1.100.1 foi a release stable mais recente encontrada no anúncio oficial de 2026-11-27. A documentação Rust orienta instalação Windows com Visual Studio/linker e bibliotecas nativas. M0004 fixa toolchain e Windows SDK.
- UI Automation é API Microsoft de acessibilidade/automação baseada em COM. A documentação recomenda um thread separado MTA para chamadas que abrangem desktop, evitando conflitos com a thread de UI; objetos COM têm afinidade de apartment e devem ser tratados com cuidado.
- Credential Manager fornece CredWriteW para escrever credenciais no conjunto do usuário; CREDENTIALW limita CredentialBlob a 2.560 bytes.
- SQLite é transacional e oferece WAL. WAL permite leitores concorrentes com um writer, não opera corretamente em filesystem de rede e deve preservar sidecars; o WAL-reset bug está corrigido a partir de 3.51.3. A versão upstream observada em 2026-12-14 era 3.55.0.

Fontes:
1. GPUI crate e status: https://docs.rs/gpui/latest/gpui/ e https://github.com/zed-industries/gpui
2. Rust Release 1.100.1 (2026-11-27): https://blog.rust-lang.org/2026/11/27/Rust-1.100.1/
3. Rust installation, Windows/MSVC: https://doc.rust-lang.org/stable/book/ch01-01-installation.html
4. Microsoft UI Automation: https://learn.microsoft.com/en-us/windows/win32/winauto/uiauto-uiautomationoverview
5. Microsoft UI Automation threading: https://learn.microsoft.com/en-us/windows/win32/winauto/uiauto-threading
6. Microsoft CredWriteW: https://learn.microsoft.com/en-us/windows/win32/api/wincred/nf-wincred-credwritew
7. Microsoft CREDENTIALW: https://learn.microsoft.com/en-us/windows/win32/api/wincred/ns-wincred-credentialw
8. SQLite transactional guarantee: https://www.sqlite.org/transactional.html
9. SQLite WAL, concurrency, sidecars and WAL-reset bug: https://www.sqlite.org/wal.html
10. SQLite release notes/home page: https://sqlite.org/
11. SQLite public domain: https://www.sqlite.org/copyright.html

## 14. O que fica para missões posteriores

| Missão | Trabalho que esta arquitetura permite, mas não executa |
|---|---|
| M0004 | Pin exato Rust/MSVC/Windows SDK/GPUI/SQLite e auditar wrappers/crates/licenças. |
| M0005 | Implementar workspace e shell mínimo, iniciar testes de boundaries e build Windows. |
| M0007/M0008 | Implementar Provider Gateway, streaming, conversa e persistência. |
| M0009 | Implementar Tool Registry, schemas, Policy Engine, approval tokens e dispatcher. |
| M0010/M0011 | Implementar lifecycle inerte de Skills e budgets/estados de agentes. |
| M0012 | Implementar subset MCP/browser aprovado, ainda desligado por padrão. |
| M0013/M0014 | Implementar observação e ação assistida sobre APIs Windows com worker MTA. |
| M0015 | Painel/diagnóstico via Application queries, sem caminho privilegiado. |
| M0017–M0019 | Testes integrados, threat review, matriz de compatibilidade, pacote e release. |

## 15. Limitações desta baseline

Este documento é arquitetura de referência, não aplicação executável. Nenhum Cargo build, teste de integração Windows, teste de GPUI, ensaio com Credential Manager, SQLite ou UI Automation foi executado nesta missão documental. Todos os comportamentos de runtime permanecem por implementar e validar nas missões designadas.
