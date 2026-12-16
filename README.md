# Capri — AI Development Playbook

**Versão documental:** 2.1.0  
**Natureza:** manual operacional, especificação de trabalho e memória persistente para IA  
**Formato:** Markdown puro. **Não é software, não possui CLI, banco de dados ou automação executável.**

## Propósito
Este repositório é o manual que orienta uma IA a conduzir o desenvolvimento da aplicação desktop **Capri**, do diagnóstico inicial à release 1.0, com processo previsível, rastreável e verificável entre sessões independentes.

## Decisões estabelecidas
- Produto desktop Capri; escopo deste playbook: Capri 1.0.
- Produto implementado em Rust + GPUI.
- IA de desenvolvimento: ChatGPT no navegador.
- Repositório privado no GitHub; integração direta quando disponível e autorizada.
- Branch por missão, Pull Request e merge somente com aprovação humana.
- Windows 10 22H2 como alvo histórico/de compatibilidade a validar; Windows 11 secundário.
- Painel próprio de desenvolvimento/operação integrado à Capri.
- Playbook exclusivamente Markdown.

## Avisos técnicos
O suporte regular geral do Windows 10 terminou em 14/10/2025 para as edições abrangidas; LTSC e ESU têm políticas específicas. Diferencie compatibilidade técnica de suporte de segurança. GPUI é pré-1.0 e pode ter breaking changes; fixe revisão e valide APIs da versão usada.

## Como começar
1. Leia `AGENTS.md` e `AI_RULES.md`.
2. Leia `00_START_HERE/START_HERE.md`.
3. Leia governança, decisões, requisitos e arquitetura.
4. Consulte `07_STATE/PROJECT_STATE.md` e `MISSION_BOARD.md`.
5. Leia `06_WORKFLOW/CHAT_HANDOFF_PROTOCOL.md`.
6. Copie o conteúdo integral de `09_PROMPTS/NEXT_SESSION_PROMPT.md` como primeira mensagem de um chat novo.
7. Execute apenas M0001, em modo read-only.

## Regra operacional
**Uma missão ativa por vez. Nenhuma conclusão sem evidências.**

## Estrutura
`00_START_HERE/` início; `01_GOVERNANCE/` governança; `02_PRODUCT/` produto; `03_ARCHITECTURE/` arquitetura; `04_ROADMAP/` roadmap; `05_MISSIONS/` 19 missões; `06_WORKFLOW/` processos; `07_STATE/` estado/handoffs; `08_TEMPLATES/` modelos; `09_PROMPTS/` prompts; `10_REFERENCES/` fontes.

## Limites
Este pacote não implementa Capri, não prova acesso ao GitHub e não afirma que testes do produto passaram. É um guia documental. A primeira missão deve descobrir o estado real antes de qualquer mudança.

## Continuidade entre chats
O usuário abre novo chat após cada missão. Nenhuma missão depende do histórico anterior. Ao encerrar, atualizar CURRENT_CONTEXT, criar handoff histórico e regenerar NEXT_SESSION_PROMPT como prompt completo, preenchido e pronto para colar. Para missão incompleta, gerar prompt de retomada. Não escrever apenas “continue de onde paramos”.