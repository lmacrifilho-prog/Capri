# Capri — AI Development Playbook

**Versão documental:** 2.1.0  
**Natureza:** manual operacional, especificação de trabalho e memória persistente para IA  
**Formato:** Markdown puro. Não é software, não possui CLI, banco de dados ou automação executável.

## Propósito

Este repositório contém o sistema documental que orienta uma IA a conduzir o desenvolvimento da aplicação desktop **Capri**, do diagnóstico inicial à release 1.0. O processo deve ser previsível, rastreável, verificável e continuável entre sessões independentes.

## Como começar

1. Leia integralmente `AGENTS.md` e `AI_RULES.md`.
2. Leia `00_START_HERE/START_HERE.md`.
3. Leia o contrato operacional, decisões, Definition of Done e política de segurança em `01_GOVERNANCE/`.
4. Leia visão, escopo, requisitos e plataforma em `02_PRODUCT/`.
5. Consulte `07_STATE/PROJECT_STATE.md` e `07_STATE/MISSION_BOARD.md`.
6. Leia `06_WORKFLOW/CHAT_HANDOFF_PROTOCOL.md`.
7. Use `09_PROMPTS/NEXT_SESSION_PROMPT.md` como primeira mensagem do chat de execução.
8. Execute somente M0001, inicialmente em modo de inspeção.

## Decisões atuais

- Produto desktop: Rust + GPUI.
- IA de desenvolvimento: ChatGPT no navegador.
- Repositório: privado no GitHub.
- Fluxo Git: branch por missão, Pull Request e merge somente com aprovação humana.
- Alvos: Windows 10 22H2 como alvo de compatibilidade a validar e Windows 11 como alvo secundário.
- Painel próprio integrado à Capri.
- Uma conversa nova após cada missão; cada prompt deve carregar o contexto completo, sem depender do histórico anterior.

## Estrutura

Consulte `PACKAGE_INVENTORY.md` para o inventário integral dos 123 documentos e `05_MISSIONS/INDEX.md` para as 19 missões.

## Regra central

**Uma missão ativa por vez. Nenhuma conclusão sem evidências.** O playbook não implementa a Capri: ele orienta e registra seu desenvolvimento. Compatibilidade técnica com Windows 10 não deve ser confundida com suporte de segurança ativo. A versão GPUI deve ser fixada e verificada contra documentação/código upstream correntes.
