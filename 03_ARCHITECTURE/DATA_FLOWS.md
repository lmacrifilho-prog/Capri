# Fluxos de dados e operações — Capri 1.0

## Conversa e envio ao provider

1. Usuário aciona Send na UI.
2. Application valida estado de Conversation, provider profile e capability configurada.
3. Context Composer seleciona somente mensagens/anexos necessários; origem e classe de dados são preservadas.
4. Egress/Privacy Policy valida provider, configuração e escopo de dados.
5. SecretStore resolve a referência de segredo somente dentro do adapter de provider.
6. Provider Gateway envia request tipada, respeitando timeout, limites e capability real.
7. Streaming/response é validado e convertido em eventos internos.
8. Conversation Service persiste estados parcial/final conforme contrato.
9. UI recebe eventos sem bloquear a thread GPUI.
10. Erro/cancelamento/timeout/outcome incerto recebe status distinto e correlation ID.

A ação direta do usuário em Send autoriza o envio da mensagem preparada ao provider configurado. Não autoriza enviar arquivos adicionais, histórico inteiro, credenciais, clipboard ou conteúdo externo não selecionado.

## Tool invocation — efeito externo

1. Modelo solicita tool ID + versão + payload.
2. Parser resolve registry e valida input schema, profundidade, bytes e campos.
3. Target/recursos são resolvidos e canonicalizados.
4. Policy analisa actor, capabilities, origem, dados acessados, rede e side effects.
5. Se exigido, cria approval pendente para digest imutável da operação.
6. UI apresenta operação, target, dados, efeito e risco; usuário aceita ou nega.
7. Dispatcher revalida context/policy/version/target/digest e consome approval single-use.
8. Adapter executa uma única operação limitada com deadline e cancelamento.
9. Output valida schema, limite e sanitização; não recebe autoridade de instrução.
10. Audit registra decisão e resultado.

Nome desconhecido, schema inválido, versão alterada, approval expirado/replay, capability insuficiente ou target stale resultam em DENIED sem chamada ao adapter.

## Skill

Discover → Import inactive → Inspect manifest/integrity → Review requested capabilities → Enable explicitly → Resolve tools through registry → Policy per invocation → Audit → Disable/revoke.

Import, preview, indexação e listagem nunca executam código. O baseline não inclui scripts arbitrários.

## Agents/tasks

A task é criada com parent, DAG, budgets e capability subset. Orchestrator verifica ciclos, dependências, limite de concorrência, deadline e cancellation. Filho recebe subset das capabilities do pai, nunca ampliação. Output do filho é dado não confiável e precisa de validação. Falha parcial não marca parent como sucesso.

## Browser/MCP

Server permanece desconectado até configuração individual. Inspecionar identity, transport, endpoint, auth, tools/resources e scopes antes de habilitar. Toda invocação passa por Policy/Dispatcher; redirect, TLS, auth, payload e saída são validados. Revogação impede novas chamadas e invalida capabilities pendentes.

## Computer Use

Observe request → target/window enumeration → snapshot sanitizado → UIA tree (se disponível) → fallback OCR local e explicitamente delimitado somente quando UIA estiver ausente/incompleta → model proposal → Policy → preview + aprovação → revalidação → one action → postcondition → audit. OCR fornece somente candidatos de observação não confiáveis; não concede autorização nem constitui identidade semântica. OBSERVE não envia input mutável. Ambiguidade ou pós-condição desconhecida interrompe cadeia e devolve controle.

UI Automation é executada em worker COM MTA dedicado. Objetos COM não atravessam a fronteira para GPUI; a aplicação recebe snapshots e locator IDs serializados. OCR é local, efêmero e sem egress; screenshots e texto reconhecido não são retidos por padrão.

## Exclusão e backup

Delete Conversation → validar intenção/target → transação para mensagens/metadata/tasks/invocations → apagar attachment blobs referenciados → remover índices/caches derivados → audit metadata mínimo → verificar ausência. Backups, retenção e remoção de cópias exigem política definida; nunca afirmar exclusão global se snapshot/backup ainda existir.

## Dados não confiáveis

Páginas, arquivos, prompt/model output, tool output, Skill e agent output são payloads com origin tags. Não são concatenados em instruções privilegiadas nem podem alterar policy, permissões ou secrets. Sempre manter separação entre instruções do sistema, instruções do usuário e conteúdo externo.
