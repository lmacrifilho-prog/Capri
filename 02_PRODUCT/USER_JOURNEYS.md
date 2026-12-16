# Jornadas do usuário — Capri 1.0

## J1 — Primeira inicialização

Usuário instala e inicia Capri, entende o status da configuração, escolhe/configura um provedor e recebe indicação clara de onde as credenciais ficam armazenadas. Erros devem orientar recuperação sem expor segredo.

**Aceitação:** primeira execução não presume credencial; configuração inválida é explicada; saída/fechamento não perde dados não salvos sem aviso.

## J2 — Conversa normal

Usuário cria conversa, envia mensagem, recebe resposta streaming ou completa, cancela quando suportado, navega no histórico e retoma uma conversa.

**Aceitação:** estados idle/sending/streaming/completed/cancelled/failed são distintos; mensagens não duplicam em retry; histórico mantém ordem e integridade.

## J3 — Ferramenta controlada

Modelo solicita ferramenta. Capri apresenta nome, justificativa, parâmetros relevantes, nível de risco e efeito. Política valida e decide; após executar, resultado é mostrado com status.

**Aceitação:** schema inválido é rejeitado; ferramenta sem permissão não executa; ação sensível pede aprovação; resultado é auditável.

## J4 — Instalar/usar Skill

Usuário importa ou habilita uma Skill. Capri mostra origem, descrição, versão, capacidades/permissões e risco. A Skill é inspecionada antes de aprovação; nenhuma ação ocorre apenas por instalação.

**Aceitação:** origem desconhecida não ganha confiança automaticamente; revogação é disponível; conteúdo adversarial não altera política superior.

## J5 — Delegar tarefa a agentes

Usuário cria tarefa, vê plano/subtarefas, status, limites e operações; pode pausar/cancelar; outputs são revisados antes de ação externa.

**Aceitação:** recursos e profundidade limitados; falha de subagente não faz tarefa parecer concluída; estado é recuperável/auditável.

## J6 — Inspecionar desktop

Usuário autoriza modo read-only. Capri mostra aplicação/janela alvo e informação coletada. Capturas são minimizadas e não persistem além da política.

**Aceitação:** nenhum clique/tecla/alteração de estado ocorre neste modo; limite read-only é testado.

## J7 — Ação controlada no desktop

Usuário seleciona alvo, revisa ação e confirma. Capri executa uma etapa, verifica pós-condição e interrompe em divergência.

**Aceitação:** alvo ambíguo bloqueia; ação irreversível requer confirmação; cancelamento e kill switch funcionam.

## J8 — Diagnosticar a própria Capri

Usuário abre o painel de desenvolvimento/operação, vê componentes, tarefas, logs sanitizados, configurações e falhas, podendo exportar diagnóstico seguro.

**Aceitação:** não expõe tokens/prompt privado por padrão; não permite alterar segurança por caminho lateral; status corresponde a dados reais.
