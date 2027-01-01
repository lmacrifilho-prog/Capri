# Requisitos de produto e sistema — Capri 1.0

**Baseline aprovada:** `CAPRI-1.0-RB-0.1` (ratificada em 2026-12-14 por aprovação do AC-M0002-07).  
**Regra:** nenhum requisito descrito aqui conta como implementado apenas por estar documentado. O status de implementação permanece 0,0% no snapshot remoto auditado em M0001.

## 1. Requisitos funcionais

| ID | Prioridade | Requisito | Critério verificável resumido | Missão principal |
|---|---|---|---|---|
| FR-001 | Must | Iniciar e encerrar a aplicação previsivelmente | Startup válido abre shell; falha apresenta erro acionável; shutdown não perde estado confirmado | M0005 |
| FR-002 | Must | Shell e navegação consistentes | Rotas previstas abrem; foco/teclado funcionam; estados vazio/loading/error são distintos | M0006 |
| FR-003 | Must | Configurar provider/model suportado | Ao menos um par real é enumerado/testado; config inválida não ativa; capabilities são verificadas | M0007 |
| FR-004 | Must | Criar conversa e trocar mensagens | Mensagens mantêm ordem; resposta completa ou streaming válido aparece sem duplicação | M0008 |
| FR-005 | Must | Persistir e excluir histórico local | Conversas sobrevivem a restart e exclusão alcança conteúdo/derivados previstos na política | M0008 |
| FR-006 | Must | Cancelar geração/operação | Cancelamento é propagado; conclusão tardia/indeterminada não é reportada como parada confirmada | M0008 |
| FR-007 | Must | Registry de ferramentas | Tool possui ID, versão, schemas, origem, risco e capabilities; descoberta não executa | M0009 |
| FR-008 | Must | Validar inputs/outputs de tools | Nome/schema/input/output inválido ou excessivo é rejeitado/limitado com status explícito | M0009 |
| FR-009 | Must | Policy e aprovação por risco | Operação sensível sem aprovação válida é negada; backend revalida contexto e alvo | M0009 |
| FR-010 | Must | Auditoria sanitizada | Evento registra operação/decisão/resultado e correlation ID sem token ou payload privado por padrão | M0009 |
| FR-011 | Must | Importar e inspecionar Skills com segurança | Import/list/preview não executa; origem/integridade/capabilities aparecem antes da ativação | M0010 |
| FR-012 | Must, limitado | Invocar Skills autorizadas | Skills só invocam tools/capabilities registradas; scripts arbitrários permanecem bloqueados salvo sandbox aprovada | M0010 |
| FR-013 | Must | Orquestrar agents/tasks com limites | DAG inválida é rejeitada; budgets finitos, cancelamento e falha parcial têm estado correto | M0011 |
| FR-014 | Must, agregado | Integrar browser/MCP explicitamente | FR-014-MCP e FR-014-BROWSER devem estar PASS; nada conecta sem configuração/aprovação | M0012 + M0017A |
| FR-014-MCP | Must (slice) | Integrar MCP explicitamente e sob revisão | Servidores/tools são inventariados, revisados, limitados, revogáveis e nunca ativados sem policy; AC-M0012-01..07 | M0012 |
| FR-014-BROWSER | Must (slice) | Navegador isolado com controle de sessão e arquivos | Perfil efêmero, proxy obrigatório, sem sessão pessoal; seletores HTML/FSA bloqueados no browser process e lifecycle comprovado | M0017A |
| FR-015 | Must, modos delimitados | Computer Use controlado | OBSERVE não muta; ASSISTED_ACTION exige alvo, preview, approval e pós-condição por ação | M0013/M0014 |
| FR-016 | Must | Painel operacional integrado | Painel reflete runtime real e usa mesmos controles/policy do produto | M0015 |
| FR-017 | Should | Exportar diagnóstico sem secrets | Preview/export sanitiza tokens e dados privados e identifica o conteúdo incluído | M0015 |
| FR-018 | Must | Documentação e release identificáveis | Versão/commit/origem/integridade/documentação e instalação/desinstalação verificadas | M0018/M0019 |
| FR-019 | Must como decisão | Decidir voz/avatar | Registro formal INCLUDE ou DEFER com efeitos sobre escopo/DAG; DEFER significa fora da 1.0 | M0016 |

## 2. Requisitos não funcionais

| ID | Categoria | Prioridade | Critério verificável |
|---|---|---|---|
| NFR-001 | Segurança | Must | Tentativas não registradas, sem permission, sem approval, com approval expirado/replay ou sem backend recheck são negadas. |
| NFR-002 | Privacidade | Must | Sem sync/telemetria de conteúdo por padrão; histórico local; secrets separados em storage seguro do SO; logs/exports sanitizados; exclusão conforme política. |
| NFR-003 | Confiabilidade | Must | Falhas de rede/provider/storage não corrompem conversa nem geram duplicação; retry só com idempotência comprovada. |
| NFR-004 | Responsividade | Must | I/O, parsing, rede e operações longas fora do render thread; cenário de busy/cancel sem congelamento de UI. |
| NFR-005 | Observabilidade | Must | Estados explícitos e correlation ID; painel reflete estado real; logs diagnósticos não expõem conteúdo sensível. |
| NFR-006 | Recuperação | Must | Cancelamento/shutdown e migração deixam estado explícito; backup/restore e retomada não repetem side effect incerto. |
| NFR-007 | Compatibilidade | Must | Testes reais em Windows 10 22H2 x64 e Windows 11 x64, com edição/build/hardware; lifecycle warning correto. |
| NFR-008 | Manutenibilidade | Must | Domínio testável sem UI/rede; dependências seguem direção aprovada; contratos e decisões documentados. |
| NFR-009 | Distribuição | Must | Artefato versionado, integridade verificável; instalação, upgrade e remoção testados; dados preservados conforme política. |
| NFR-010 | Licenças/supply chain | Must | Dependências e binários com versão/revisão, licença, avisos e proveniência avaliados antes de distribuição. |

## 3. Cenários de aceitação mínimos

- **FR-003:** Given configuração sem credencial ou inválida, When o usuário tenta ativar, Then Capri informa o erro e não marca o provider como conectado.
- **FR-004/006:** Given uma geração em andamento, When o usuário cancela, Then UI mostra estado de cancelamento; resposta incompleta não recebe status de conclusão.
- **FR-005:** Given conversa confirmada e persistida, When aplicação reinicia, Then ordem e conteúdo permanecem; após exclusão, os dados definidos pela política deixam de aparecer e não são reintroduzidos por índice/backup derivado sem aviso.
- **FR-008/009:** Given tool desconhecida, schema inválido ou approval ausente, When o modelo solicita execução, Then chamada é negada antes de efeito externo.
- **FR-011/012:** Given Skill recém-importada, When é listada/inspecionada, Then nenhum código é executado e capacidades não ficam habilitadas até aprovação.
- **FR-013:** Given DAG cíclica ou budget excedido, When é submetida, Then é rejeitada/encerrada no limite e não reportada como sucesso.
- **FR-014-MCP:** Given MCP não configurado/revisado, When a conversa solicita integração, Then nada se conecta automaticamente; apenas servidores e tools revisados/autorizados ficam disponíveis, com revogação.
- **FR-014-BROWSER:** Given runtime/política Browser sem capability comprovada, When uma navegação é solicitada, Then a sessão não navega; file chooser e FSA pickers são negados antes de diálogo nativo até prova de cancelamento no processo do navegador.
- **FR-015:** Given OBSERVE, When a inspeção ocorre, Then nenhum input mutável é enviado; Given ASSISTED_ACTION, When usuário não confirma preview, Then ação não ocorre.
- **NFR-002:** Given logs/export, When são gerados, Then tokens e conteúdo privado estão ausentes por padrão.
- **NFR-007:** Given teste de compatibilidade, When um ambiente Windows é avaliado, Then edição, build, arquitetura e lifecycle são identificados no relatório.

## 4. Regras gerais

1. Requisito Must não pode ser removido, rebaixado ou aceito como exceção sem Change Request e aprovação humana.
2. Provider/model só conta como suportado quando par e capabilities estiverem enumerados, testados e datados.
3. Não criar metas numéricas de performance sem hardware/workload e método reproduzível.
4. Critério de segurança ou privacidade não pode ser substituído por mock ou mensagem de UI; precisa de validação no backend.
5. Rastreabilidade individual está em `ACCEPTANCE_TRACEABILITY.md`.

## Desdobramento aprovado de FR-014 — DEC-022

- `FR-014-MCP`: Must; missão M0012; 7/7 AC PASS no slice MCP. O encerramento de M0012 não declara Browser entregue.
- `FR-014-BROWSER`: Must; missão M0017A; permanece pendente e indisponível/fail-closed até validação do runtime suportado de produção, perfil isolado e bloqueio dos seletores HTML/File System Access no processo do navegador.
- O requisito agregado FR-014 só passa quando os dois sub-requisitos passarem. Esta divisão não rebaixa nem exclui capacidade da baseline 1.0.
