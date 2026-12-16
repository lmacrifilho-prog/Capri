# ADR-CAPRI-010 — Monólito modular e quatro boundaries de crate

- Estado: APPROVED — decisão técnica no âmbito de M0003.
- Data: 2026-12-14.
- Responsáveis/aprovador: Engenharia Capri; restrições de produto conforme DEC-012.
- Missões relacionadas: M0003, M0004, M0005, M0007–M0015.

## Contexto e problema

A Capri precisa de UI GPUI, domínio testável, use cases, policy, storage e adapters Windows/providers. O repositório ainda não contém aplicação Rust/GPUI. A primeira estrutura não pode acoplar domínio a UI/infra nem fragmentar em muitos crates sem motivo.

## Drivers

Direção de dependências, testabilidade sem UI, um único processo local, build simples, segurança e evolução incremental.

## Opções consideradas

### A — Um crate único com módulos internos
Menor overhead inicial, mas fronteiras podem ser violadas sem controle de compilação e a composição mistura responsabilidades.

### B — Quatro crates no mesmo processo
Define fronteiras de compilação sem criar IPC, deployment distribuído ou processos privilegiados.

### C — Microserviços/processos por domínio
Isolamento mais forte, mas introduz IPC, autenticação local, lifecycle, deployment e nova superfície de ataque sem requisito 1.0 que o justifique.

## Decisão

Adotar B como topologia de referência:
- capri-domain;
- capri-application;
- capri-infrastructure;
- capri-desktop (binário GPUI e composition root).

Domain não depende de crates internas. Application depende de Domain e declara ports. Infrastructure implementa ports. Desktop depende de Application, Infrastructure e GPUI; views não chamam adapters diretamente.

## Consequências positivas

Domínio testável sem GPUI, adapters substituíveis, direção visível no Cargo graph e um processo local simples.

## Consequências negativas/trade-offs

Mais configuração de workspace e contratos explícitos entre crates. O composition root do Desktop conhece adapters para fazer dependency injection.

## Segurança/privacidade/compatibilidade

Nenhum daemon privilegiado, shell ou IPC entra por consequência desta decisão. Windows APIs ficam atrás de Infrastructure.

## Plano de migração/rollback

M0004 valida toolchain e licença; M0005 cria workspace mínimo. Se quatro crates causarem overhead desproporcional, os mesmos boundaries lógicos podem ser preservados em módulos temporariamente, com novo ADR antes de remover os limites.

## Evidências e fontes

- 03_ARCHITECTURE/REFERENCE_ARCHITECTURE_1_0.md
- 03_ARCHITECTURE/COMPONENT_MODEL.md
- 03_ARCHITECTURE/ARCHITECTURE_PRINCIPLES.md
- 02_PRODUCT/REQUIREMENT_BASELINE_1_0.md

## Revisão futura / gatilho

Rever quando houver necessidade comprovada de separar processo, crate com ciclo de release próprio, ownership independente ou isolamento adicional.
