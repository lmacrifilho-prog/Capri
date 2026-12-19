# Evidência de mitigação — M0008-R2, M0008-R3 e M0008-R4

**Repositório:** lmacrifilho-prog/Capri  
**Branch:** `mission/M0008-conversation-context-history`  
**Commit funcional validado:** `7a8ea66f0666d5a64cf4e0cc8857776fd4d146d0`  
**CI:** [#50397034238 — 2/2 SUCCESS](https://github.com/lmacrifilho-prog/Capri/actions/runs/50397034238)  
**Jobs:** Windows x64 `155489637026`; Windows 11 Enterprise ARM64/app x64 `155489637597`.

## M0008-R2 — Ollama real

**Estado:** MITIGATED — a instalação do computador do usuário não foi observada.

- `scripts/dev/test-ollama-real.ps1` baixa e executa o instalador oficial Windows do Ollama.
- O runner instalou a distribuição oficial, iniciou a API local, baixou `qwen2.5:0.5b` (397 MB) e confirmou o modelo no `ollama list`.
- O teste opt-in `real_ollama_runtime_streams_a_response_when_configured` redescobriu o modelo, validou digest/identidade, criou perfil Ready e executou streaming pela implementação Capri em `POST /api/chat`.
- Resultado: `1 passed; 0 failed; 0 ignored; 52 filtered out`; log: `PASS: real Ollama installed, model pulled, model identity verified and /api/chat streamed through Capri.`

**Residual:** esta é evidência de integração real no runner Windows controlado. Não comprova versão, modelo, RAM, GPU, permissões, endpoint ou configuração da instalação pessoal do usuário. O runner utilizou Ollama oficial e o modelo de smoke indicado; não é benchmark de desempenho.

## M0008-R3 — Orçamento e truncamento de contexto

**Estado:** MITIGATED — estimativa deliberadamente conservadora.

- Janela Ollama: 4.096; reserva resposta: 768; reserva template: 256; entrada: 3.072.
- Estimativa usa bytes UTF-8 mais 16 unidades por mensagem, não tokenizer específico.
- Seleciona mensagens Completed da conversa atual do fim para o início, truncando as mais antigas primeiro.
- Rejeita a requisição se a mensagem mais recente sozinha excede o orçamento, com estado/aviso explícito.
- UI e árvore de acessibilidade expõem o orçamento e as regras.

**Testes aprovados:** `context_budget_truncates_oldest_completed_messages_and_keeps_latest`, `context_budget_rejects_a_latest_message_that_cannot_fit`, `context_budget_counts_utf8_bytes_and_message_framing_reserve`, além de testes de pertencimento, estado e redaction.

**Residual:** o limite superior não é contagem exata de tokens para todos os modelos. Pode ser conservador em excesso e rejeitar textos que um tokenizer concreto aceitaria. Uma implementação tokenizer-aware exigiria capacidade/detalhe por modelo e validação própria.

## M0008-R4 — Composer GPUI

**Estado:** MITIGATED — interação automatizada; UAT manual permanece pré-release.

- Teste `conversation_composer_accepts_text_and_dispatches_keyboard_send_action` usa GPUI `TestApp`, digita `hello`, aciona `Ctrl+Enter` e verifica que a ação chega à lógica de envio e que, com runtime intencionalmente não composto, a UI preserva o rascunho e apresenta o aviso correto.
- O teste passou na suíte Desktop library nos dois runners Windows: 25/25.
- O smoke da janela nativa no Windows 11 também passou: captura, resize/DPI, navegação por Tab/Enter, foco/seleção e fechamento limpo.

**Residual:** não foi feita interação manual por pessoa com mouse/teclado físico na rota Conversas nem um envio concluído por meio de um perfil Ollama configurado no ambiente do usuário. O teste GPUI cobre digitação/atalho/feedback/estado do composer, não substitui UAT humano do caminho completo de geração.

## Resultado consolidado

Os três riscos passam de OPEN para MITIGATED com os limites acima. Nenhum deles deve ser descrito como prova do computador do usuário, tokenizer exato ou UAT manual concluído.
