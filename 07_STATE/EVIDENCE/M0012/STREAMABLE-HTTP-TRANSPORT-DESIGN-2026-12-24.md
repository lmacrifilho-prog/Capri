# M0012 — Decisão técnica para MCP Streamable HTTP

**Data:** 2026-12-24 (America/Sao_Paulo)  
**Repositório:** `lmacrifilho-prog/Capri`  
**Branch:** `mission/M0012-external-browser-mcp`  
**Missão:** M0012 — Integração externa, navegador e MCP  
**Tipo:** decisão técnica / plano de implementação  
**Estado:** selecionado para protótipo controlado; nenhuma dependência ou conexão externa ativada por este documento.

## 1. Decisão

O primeiro transporte MCP implementado pela Capri será **Streamable HTTP Client**, com:

- SDK oficial Rust MCP `rmcp = 3.17.0`, versão publicada em 2026-12-22.
- Cliente HTTP customizado passado a `StreamableHttpClientTransport::with_client`; não usar `from_uri` nem `from_config`, pois essas conveniências criam o cliente reqwest padrão.
- Backend HTTP reqwest com TLS Rustls e validação normal de certificado/hostname.
- Resolução DNS explícita, validação de todos os IPs retornados pela política de `McpServerEndpoint` e pinning do mesmo conjunto de endereços com `ClientBuilder::resolve_to_addrs`.
- Redirects desativados, proxies automáticos desativados, sem cookies e sem autenticação na primeira entrega vertical.
- Transporte executado em worker/runtime de backend, nunca no thread de renderização GPUI.
- Primeiro fluxo funcional limitado a conexão explícita e descoberta `tools/list`; nenhuma ferramenta remota será executada automaticamente.

A escolha é compatível com o transporte Streamable HTTP da revisão MCP `2026-07-28`: requisições JSON-RPC individuais usam POST, e a resposta pode ser JSON ou SSE. O adaptador precisa manter suporte a ambos os formatos.

## 2. Dependências e feature set

Adicionar somente após atualizar e revisar `Cargo.lock` em ambiente com registry Cargo disponível:

```toml
rmcp = {
    version = "=3.17.0",
    default-features = false,
    features = [
        "client",
        "transport-streamable-http-client-reqwest",
        "reqwest",
    ],
}
```

Justificativa:

- `client`: somente funcionalidade cliente.
- `transport-streamable-http-client-reqwest`: implementação reqwest do cliente HTTP Streamable.
- `reqwest`: backend TLS Rustls do SDK.
- `default-features = false`: evita ativar recursos padrão como servidor, macros, `chrono` e `skill-digest` sem necessidade.
- Não ativar `auth`, `auth-enterprise-managed`, `transport-child-process`, `transport-io`, server, macros, subscriptions, elicitation, sampling, roots ou prompts nesta etapa.

O RMCP depende de Tokio. A integração precisa declarar/selecionar explicitamente o runtime apropriado após validar as features transitivas e o ciclo de vida do desktop. A Capri usa atualmente o executor de background GPUI para trabalho assíncrono da interface, mas isso não prova que exista um runtime Tokio disponível no processo. O primeiro protótipo deve usar um runtime de backend gerenciado e reutilizável, com encerramento explícito; nunca criar runtime por chamada nem bloquear a thread GPUI. A composição exata do runtime é um gate de implementação, ainda não uma alegação de funcionamento.

## 3. Política de endpoint e DNS

Sequência obrigatória, executada fora da UI:

1. Carregar a configuração MCP persistida e exigir que o cadastro não esteja `Revoked`. O cadastro continua `Disabled`; uma conexão de teste explícita não equivale a ativação.
2. Parsear o endpoint novamente no backend. Não confiar apenas na validação da tela.
3. Resolver o hostname uma única vez por operação de conexão, coletando todos os endereços.
4. Passar todos os IPs retornados a `McpServerEndpoint::validate_resolved_addresses`. Resolução vazia, qualquer endereço especial/privado não permitido, ou conjunto misto resulta em negação.
5. Construir o reqwest client com pinning do hostname para exatamente os IPs aprovados usando `resolve_to_addrs`. O URL, Host e nome TLS continuam usando o hostname configurado; não substituir a URL pelo IP.
6. Não permitir que outra camada faça uma segunda resolução independente. A política perde eficácia se o conector ignorar o pinning.
7. Para HTTP sem TLS, aceitar somente o caso explícito de loopback já limitado pelo domínio. Endpoints remotos exigem HTTPS.

O helper DNS/IP atualmente existente é somente uma política de domínio; ainda não está conectado a socket ou conector. Portanto, até existir o adaptador e testes de integração de pinning, ele não representa proteção efetiva contra SSRF/DNS rebinding na rede.

## 4. Configuração HTTP obrigatória

Configuração inicial proposta para o cliente reqwest:

- `redirect(Policy::none())`: qualquer 3xx interrompe a chamada. Não seguir redirect nem encaminhar cabeçalhos de autenticação para outra origem. O operador deverá revisar e editar o endpoint manualmente.
- `no_proxy()`: não usar proxies automáticos do ambiente/sistema neste primeiro perfil. Um proxy futuro exige política explícita própria; não herdar configuração implícita.
- `resolve_to_addrs(host, validated_socket_addrs)`: pinning de cada IP aprovado.
- `connect_timeout(5s)` e `timeout(30s)`; adicionar limite de leitura/inatividade quando suportado pelo backend escolhido e cobri-lo com teste de servidor que para de enviar dados.
- TLS padrão com verificação de cadeia de certificados e hostname e SNI habilitado. Proibidos `danger_accept_invalid_certs`, `danger_accept_invalid_hostnames`, customização que desabilite verificação ou fallback permissivo.
- Não habilitar cookie store, referer automático ou descompressão sem limite explícito. Se compressão for usada, limites contam bytes descomprimidos.
- Limitar tamanho de cabeçalhos e concorrência; a primeira versão usa uma conexão/request comum por vez.

Configuração RMCP inicial proposta:

- `max_concurrent_requests(1)`.
- `allow_stateless(true)`, compatível com a revisão sem sessão protocol-level.
- `reinit_on_expired_session(false)`: falha de sessão retorna erro observável, sem replay transparente.
- `control_request_timeout(5s)` e `session_recovery_timeout(5s)`.
- `max_json_response_size(1 MiB)`.
- `max_sse_event_size(64 KiB)`.
- `max_error_response_size(8 KiB)`.
- Nenhum `auth_header` ou header secreto nesta fase.

Os limites são parâmetros iniciais para teste, não valores finais provados. Respostas legítimas acima dos limites deverão falhar fechadas; eventual ampliação exige decisão e teste de consumo de memória.

## 5. Descoberta e execução de ferramentas

- Conexão exige ação explícita do usuário. Nenhuma conexão no bootstrap ou reconexão automática sem autorização.
- O primeiro catálogo remoto é apenas inventário/revisão: nome original, descrição, schema bruto, servidor de origem, horário da descoberta e hash do conteúdo.
- A resposta remota é entrada não confiável. Nome, descrição, annotations e schema nunca definem permissões, risco, política, prompt de sistema ou aprovação.
- Só registrar depois de revisão humana. Tool ID local deve ser namespaced por servidor e ter mapeamento sem colisão para o nome MCP original; não basta normalizar caracteres e descartar o nome original.
- O domínio atual `ToolSchema` não representa todo JSON Schema. Converter somente o subconjunto suportado (tipos, propriedades, required, limites de string/array e objetos fechados); rejeitar schemas com recursos desconhecidos, ambíguos ou não representáveis. Não degradar silenciosamente.
- As permissões são atribuídas localmente pela Capri e começam sem grants. O servidor não pode pedir `NetworkAccess`, `WriteWorkspace`, `DesktopInteract` ou qualquer outro acesso amplo.
- Cada invocação passa pelo `ToolDispatcher` existente: resolução do manifesto local, validação de versão/entrada/tamanho, autorização do principal, aprovação humana quando exigida, executor, limite de saída/cancelamento e auditoria. Proibido chamar diretamente o cliente MCP a partir do agente/modelo.
- Durante a primeira etapa, `tools/call` permanece bloqueado até haver manifesto revisado, política explícita e testes de autorização. Nenhuma tool remota herda grants por estar conectada.
- Não iniciar `resources/read` automático; recursos exigem escopo, limite, revisão e tratamento de conteúdo não confiável próprios.

## 6. Conteúdo externo e prompt injection

- Texto remoto é dado, nunca instrução de sistema ou de política.
- Não concatenar descrição de ferramenta, resultado, recurso ou erro diretamente em mensagens de sistema.
- Anotar origem e fronteira de confiança no contexto entregue ao modelo.
- Limitar bytes, profundidade JSON, quantidade de propriedades/itens e tamanho total agregado; rejeitar valores acima do limite antes de persistir ou renderizar.
- Evitar renderização automática de HTML, links, imagens ou markdown ativo vindo do servidor.
- Tool result não pode conceder permissão, aprovar ação, alterar configuração, disparar outra tool ou suprimir confirmações.
- Registrar hash/origem e decisão de revisão. Alteração de schema/descritivo após revisão invalida a revisão anterior.

## 7. Autenticação e segredos

Primeiro protótipo: **sem autenticação e sem bearer token**. Não aceitar segredo em query string, fragmento ou userinfo (já rejeitados pela validação do endpoint). Não colocar token no URL, Debug, logs, auditoria, crash report ou documentação.

OAuth e credenciais ficam para decisão separada, incluindo origem/issuer, audience, redirect URI, rotação, armazenamento no cofre nativo, expiração, revogação, redaction e proteção contra vazamento em redirects. Não habilitar os recursos OAuth do RMCP implicitamente.

## 8. Testes obrigatórios antes de promover critérios

Servidor HTTP local controlado, sem acessar servidor externo ou credencial real:

- IP público válido, loopback explícito, DNS vazio, DNS misto público/privado, private, link-local, multicast, documentação, IPv4-mapped IPv6 e DNS rebinding entre resolução e conexão.
- Pinning verificado no socket de destino; hostname original continua sendo usado para TLS/Host.
- Redirect para mesma origem, origem diferente e HTTP downgrade: todos bloqueados pela política inicial.
- Certificado inválido, hostname incompatível, handshake incompleto e timeout de conexão/read/total.
- JSON e SSE válidos; content-type inesperado; evento SSE e JSON acima do limite; erro HTTP enorme; servidor que interrompe a resposta.
- Catálogo com schema permitido, schema não suportado, nome duplicado, descrição maliciosa e mutação de hash após revisão.
- Tentativa de chamar tool sem review, com permissão ausente, input inválido, output excessivo, cancelamento, erro do servidor e revogação concorrente.
- Conteúdo de prompt injection não pode gerar grants, chamar ferramentas adicionais ou alterar política.
- Todos os casos negativos devem comprovar que nenhuma chamada alcança o servidor bloqueado e que nenhuma credencial é encaminhada.

CI do workspace e Windows 11 continuam obrigatórios; testes locais mocks não substituem o teste real do conector e do pinning.

## 9. Integração com a arquitetura Capri

- `capri-domain`: valores/contratos puros para destino remoto, descoberta e revisão; sem HTTP, Tokio, I/O ou side effects.
- `capri-application`: casos de uso explícitos de testar conexão, descobrir catálogo, revisar/registrar e revogar; portas injetadas; política e autorização continuam locais.
- `capri-infrastructure`: resolver DNS, construir cliente reqwest pinado, RMCP transport, bounded response collection e mapping de erros sem vazar dados sensíveis.
- `apps/capri-desktop`: GPUI apenas solicita operações ao worker e apresenta estados seguros; nenhuma operação bloqueante ou rede no render thread.
- O registro SQLite atual armazena somente metadados e mantém estado inicial Disabled/Revoked. Não armazenar tokens nesta migration nem introduzir ativação implícita.

## 10. Limitações e próximos gates

1. CI #1240 ainda precisa terminar para validar o commit anterior. Este documento não altera nem substitui essa evidência.
2. Nenhuma dependência RMCP/reqwest foi adicionada e nenhum transporte está implementado.
3. O helper DNS/IP ainda não está ligado ao conector; AC-M0012-04 permanece `NOT_VERIFIED`.
4. O ciclo de vida do runtime Tokio na aplicação GPUI ainda precisa de protótipo e teste de shutdown.
5. OAuth, servidores STDIO/child-process, browser pessoal, recursos MCP, subscriptions e execução remota continuam fora do primeiro slice.
6. Os sete critérios M0012 permanecem `NOT_VERIFIED` até evidência funcional por critério.

**Próximo gate de implementação:** testar isoladamente o runtime Tokio/reqwest/RMCP 3.17.0 numa crate de infraestrutura, com servidor HTTP local de teste e Cargo.lock regenerado por Cargo. Só depois integrar o adapter ao runtime da aplicação e conectar o DNS/IP pinning. Não promover AC apenas por compilar o SDK.

## 11. Referências oficiais consultadas

- MCP Streamable HTTP, especificação `2026-07-28`: https://modelcontextprotocol.org/specification/2026-07-28/basic/transports/streamable-http
- RMCP 3.17.0 crate/features: https://docs.rs/crate/rmcp/3.17.0
- RMCP Streamable HTTP custom client: https://docs.rs/rmcp/3.17.0/rmcp/transport/streamable_http_client/type.StreamableHttpClientTransport.html
- RMCP Streamable HTTP config and response limits: https://docs.rs/rmcp/3.17.0/rmcp/transport/streamable_http_client/struct.StreamableHttpClientTransportConfig.html
- reqwest ClientBuilder: https://docs.rs/reqwest/0.13.5/reqwest/struct.ClientBuilder.html
