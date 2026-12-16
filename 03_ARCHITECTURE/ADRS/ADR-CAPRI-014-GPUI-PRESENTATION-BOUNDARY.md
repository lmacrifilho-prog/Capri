# ADR-CAPRI-014 — GPUI isolada na fronteira de apresentação

- Estado: APPROVED — decisão arquitetural; baseline selecionada em M0004, build do workspace real pendente em M0005.
- Data: 2026-12-14.
- Responsáveis/aprovador: Engenharia Capri.
- Missões relacionadas: M0003, M0004, M0005, M0006.

## Contexto e problema

Rust + GPUI é uma decisão de produto aprovada por DEC-002. GPUI continua pré-1.0 e em evolução; depender de seus tipos dentro do domínio tornaria mudanças de UI mais arriscadas.

## Drivers

NFR-004, NFR-008, testabilidade do domínio, responsividade, compatibilidade Windows e evolução do framework.

## Opções consideradas

### A — GPUI permeia domínio e services
Acoplamento elevado, testes de domínio dependem de framework e migração fica difícil.

### B — GPUI somente no capri-desktop/Presentation
Application e Domain usam contratos próprios; a UI projeta estado e envia commands/queries.

### C — Trocar framework
Contraria DEC-002 e não é necessário para resolver o problema atual.

## Decisão

Adotar B. GPUI é a camada de shell/apresentação e composition root. Não importar GPUI nos crates Domain ou Application. View não executa I/O, SQL, provider ou ação de sistema; recebe eventos tipados e usa use cases.

A baseline M0004 seleciona `gpui = "=0.3.0"` e `gpui_platform = "=0.3.0"`, ambos pareados na mesma release, publicados sob Apache-2.0 e ainda pré-1.0. A toolchain-base é Rust `1.100.1`, target `x86_64-pc-windows-msvc`, MSVC `14.44.35207` e Windows SDK `10.0.26100.0`. A versão GPUI é um pin de crate exato, não um commit de repositório; o par real será adicionado ao manifest do workspace e compilado em M0005. A documentação upstream não garante MSRV; logo, a compatibilidade com Rust 1.100.1 só será confirmada por build de M0005.

## Consequências positivas

Domínio testável sem janela, adapters substituíveis, UI não é fronteira de segurança e mudanças de framework ficam concentradas.

## Consequências negativas/trade-offs

Requires application/presentation contracts and state projection; exact async/window APIs remain subject to pinned GPUI revision.

## Segurança/privacidade/compatibilidade

A UI não é autorização; backend revalida. Não bloquear render thread. Acessibilidade, DPI, teclado e Windows serão validados em M0005/M0006.

## Plano de migração/rollback

M0004 fixa os pins de crate/toolchain. M0005 adiciona o par ao workspace real, compila a versão escolhida e prova uma janela mínima. M0006 valida shell e UX. Não escolher API não verificada nesta missão.

## Evidências e fontes

- https://docs.rs/gpui/latest/gpui/
- https://github.com/zed-industries/gpui
- https://docs.rs/crate/gpui/0.3.0
- https://docs.rs/crate/gpui_platform/0.3.0
- https://gpui.rs/docs/reference/versioning/
- 03_ARCHITECTURE/GPUI_UI_GUIDELINES.md
- DEC-002 em 01_GOVERNANCE/DECISION_LOG.md

## Revisão futura / gatilho

Rever em caso de mudança de GPUI, quebra de API, limitação de compatibilidade ou decisão formal de trocar framework via CR.
