# Registro de decisões — Capri

Este documento preserva decisões do usuário e decisões técnicas futuras. Não sobrescrever decisão histórica: marcar SUPERSEDED e referenciar a nova.

| ID | Tema | Decisão vigente | Estado |
|---|---|---|---|
| DEC-001 | Produto | Capri será uma aplicação desktop própria | APPROVED |
| DEC-002 | Stack | Rust como linguagem principal e GPUI como framework de UI | APPROVED |
| DEC-003 | IA de desenvolvimento | ChatGPT no navegador conduz o trabalho com arquivos persistentes | APPROVED |
| DEC-004 | Repositório | Repositório do produto privado no GitHub | APPROVED |
| DEC-005 | Git | Branch por missão, Pull Request e merge com aprovação humana | APPROVED |
| DEC-006 | Plataforma | Windows 10 22H2 é a matriz-base solicitada; Windows 11 secundário | APPROVED WITH RISK |
| DEC-007 | Painel | Capri terá painel próprio de desenvolvimento/operação integrado | APPROVED |
| DEC-008 | Playbook | Guia exclusivo em Markdown, sem software gerenciador | APPROVED |
| DEC-009 | Escopo | Conduzir desenvolvimento até Capri 1.0 | APPROVED |
| DEC-010 | Acesso GitHub | Integração direta com GitHub, quando conectada/autorizada, em vez de fluxo manual como padrão | APPROVED WITH ACCESS CHECK |

## Contexto especial: DEC-006

A decisão de testar compatibilidade com Windows 10 22H2 é preservada. A decisão não declara que o sistema mantém suporte de segurança regular. A Microsoft indica fim do suporte geral em 14/10/2025 para as edições listadas; políticas LTSC/ESU são separadas. M0002/M0004/M0017 devem decidir posicionamento de release e registrar risco residual. Qualquer mudança para Windows 11 como plataforma mínima requer Change Request e aprovação.

## Contexto GPUI

Rust + GPUI é decisão aprovada. M0004 selecionou `gpui = "=0.3.0"` e `gpui_platform = "=0.3.0"` pareados; Rust 1.100.1/MSVC x64 foi validado em smoke CI. GPUI permanece pré-1.0 e sem garantia de MSRV; o build real do par no workspace da aplicação é gate M0005. Não usar wildcard nem presumir estabilidade.

## Template para decisão futura

Registrar: ID, data, solicitante, contexto, opções, trade-offs, decisão, consequências, segurança, privacidade, compatibilidade, evidências, aprovador e gatilho de revisão. Use `08_TEMPLATES/ADR_TEMPLATE.md`.


## DEC-011 — Revisão formal do AC-M0001-02

- **Data:** 2026-12-14.
- **Solicitante/aprovação:** usuário; autorização explícita recebida: “AUTORIZO A REVISÃO FORMAL DO AC-M0001-02”.
- **Contexto:** a API GitHub e as ferramentas conectadas permitiram inspecionar refs e objetos remotos, mas não disponibilizaram o workspace original nem uma fotografia local anterior de `git status`. Não há evidência para declarar a working tree local limpa ou inventariar alterações locais não publicadas.
- **Alternativas consideradas:**
  1. Manter o texto original e deixar M0001 bloqueada por um estado local inacessível.
  2. Redefinir o critério para o estado remoto Git, mantendo o estado local como limitação explícita e não verificada.
- **Decisão aprovada:** adotar a alternativa 2. AC-M0001-02 passa a exigir a identificação do branch principal e commit-base, referências/branches remotas preexistentes, histórico remoto e PRs existentes, além de evidência de que referências remotas preexistentes não foram perdidas, sobrescritas ou reescritas durante M0001.
- **Limite explícito:** working tree local, arquivos não commitados e alterações não publicadas ficam fora do escopo deste critério quando o workspace original não estiver acessível. Permanecem `NOT_VERIFIED`; não se afirma que estejam limpos.
- **Evidência observada:** `main` permaneceu em `87746ec1822ac9d6ae9d87d529ceab2cfd3a5710`; `docs/import-playbook-2.1.0` permaneceu em `56d31f350ba9161059c60a101303184768c3b167`; PR #1 permaneceu fechada sem merge. A branch documental M0001 foi criada a partir do HEAD original, sem reescrever as referências anteriores.
- **Consequência:** AC-M0001-02 pode ser avaliado como `PASS` dentro do escopo revisado, pois o estado remoto publicado foi preservado. A limitação local é aceita apenas como exclusão de escopo da inspeção M0001; qualquer trabalho futuro que interaja com um workspace local deve obter uma nova fotografia explícita antes de modificá-lo.
- **Estado:** APPROVED. Esta decisão não autoriza merge, alteração de `main`, implementação de código, criação de workflow ou início de M0002.

## DEC-012 — Aprovação da baseline de requisitos Capri 1.0

- **Data:** 2026-12-14 (America/Sao_Paulo).
- **Solicitante/aprovação:** usuário/responsável de produto; aprovação explícita recebida: “Aprovei AC-M0002-07”.
- **Contexto:** a versão `CAPRI-1.0-RB-0.1` foi submetida para revisão na PR #4. O usuário aprovou expressamente o critério AC-M0002-07, que exige revisão, aprovação e versionamento da baseline.
- **Decisão aprovada:** ratificar `CAPRI-1.0-RB-0.1` como baseline de requisitos aprovada da Capri 1.0. O estado da baseline passa a `APPROVED`; o AC-M0002-07 passa a `PASS`.
- **Limite da aprovação:** a aprovação ratifica o conteúdo e os limites de produto descritos na baseline. Não transforma decisões de implementação ainda abertas (provider/model nominal, mecanismo de storage, catálogo inicial de tools, formato de pacote, etc.) em escolhas concluídas. Restrições já expressas na baseline — por exemplo, ausência de execução arbitrária de scripts por padrão, integração externa desabilitada por padrão, Computer Use em modos delimitados e telemetria de conteúdo desativada por padrão — passam a ser requisitos aprovados. Qualquer exceção ou alteração de Must/escopo continua sujeita a Change Request e aprovação específica.
- **Consequência:** documentos de requisitos, matriz, evidência e estado devem identificar a baseline como aprovada. M0002 permanece em `IN_REVIEW` enquanto a PR #4 não for integrada; merge exige autorização humana separada.
- **Estado:** APPROVED.
