# Referência rápida — Capri

**Playbook 2.1.0.** O usuário abre um chat novo após cada missão; o contexto deve ser transferido explicitamente.

## Estado inicial
- Missão liberada: M0001 (inspeção read-only).
- Produto: desktop Rust + GPUI.
- Windows: 10 22H2 como alvo de compatibilidade escolhido; Windows 11 secundário.
- GitHub: padrão privado quando aplicável; exceção vigente para Capri: DEC-019 aceita expressamente visibilidade pública deste repositório. Integração direta quando conectada/autorizada; branch por missão; PR; merge humano.
- IA de desenvolvimento: ChatGPT no navegador.
- Painel próprio integrado à Capri.
- Playbook apenas Markdown; sem runtime de gestão.

## Estados
BLOCKED = dependência pendente; READY = dependências DONE e escopo liberado; IN_PROGRESS = execução iniciada; IN_REVIEW = critérios em revisão; DONE = critérios obrigatórios aprovados; DEFERRED = adiamento autorizado, não equivale a DONE.

## Critérios
PASS, FAIL, NOT_VERIFIED, N/A_APPROVED. Sem evidência não há PASS. N/A exige justificativa e aprovação.

## Encerramento
Revisar diff/Git, rodar validações, preencher evidências, atualizar estado/board/riscos/backlog/decisões e escrever próximo prompt.

## Troca de chat
Ao concluir missão, não iniciar a próxima no mesmo chat. Atualizar CURRENT_CONTEXT, criar handoff e regenerar NEXT_SESSION_PROMPT com contexto integral para novo chat. Missão incompleta/bloqueada gera prompt de retomada da mesma missão. Ver `06_WORKFLOW/CHAT_HANDOFF_PROTOCOL.md`.