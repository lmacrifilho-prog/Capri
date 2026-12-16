# Evidência consolidada — M0002 Acceptance Matrix

- **Missão:** M0002 — Requisitos e critérios de aceitação da 1.0.
- **Baseline aprovada:** `CAPRI-1.0-RB-0.1` (DEC-012, 2026-12-14).
- **Data:** 2026-12-14 (America/Sao_Paulo).
- **Repositório:** `macrifilho13-netizen/Capri`.
- **Base remota:** `main` em `6ad03478ae23a64c860ed96446a3ef36ee9e7c99`.
- **Branch:** `mission/M0002-requirements-baseline`.
- **Working tree local original:** `NOT_VERIFIED`.

## Resultado por critério

| Critério | Estado | Evidência observável | Limite |
|---|---|---|---|
| AC-M0002-01 | PASS | `02_PRODUCT/REQUIREMENT_BASELINE_1_0.md` e `REQUIREMENTS.md`: IDs FR-001..FR-019 e NFR-001..NFR-010; requisitos Must individualizados e com critérios/missão. | Os requisitos estão aprovados; implementação e testes permanecem atribuídos às missões futuras. |
| AC-M0002-02 | PASS | `V1_SCOPE.md`: Must, Should, Could, exclusões e regras de CR. | Escopo aprovado; mudanças exigem CR. |
| AC-M0002-03 | PASS | `USER_JOURNEYS.md`: J1–J8 documentam sucesso, erro, cancelamento e autorização. | São critérios documentais, não execução funcional. |
| AC-M0002-04 | PASS | `REQUIREMENTS.md`, `PLATFORM_SUPPORT.md`, `ERROR_CATALOG_AND_MESSAGES.md`: controles verificáveis, lifecycle Windows e estados de erro explícitos. | Testes reais pertencem às missões de implementação/QA. |
| AC-M0002-05 | PASS | `ACCEPTANCE_TRACEABILITY.md`: cada FR/NFR Must aponta missão, AC e teste/evidência futura. | Os ACs de implementação continuam NOT_VERIFIED até serem executados. |
| AC-M0002-06 | PASS | `OPEN_PRODUCT_DECISIONS.md` e `DECISION_REGISTER.md`: 13 temas pendentes com dono e próximo passo. | Propostas não são decisões aprovadas. |
| AC-M0002-07 | PASS | Aprovação explícita do usuário: “Aprovei AC-M0002-07”, recebida em 2026-12-14; DEC-012 registra a ratificação de `CAPRI-1.0-RB-0.1` como baseline aprovada. | PR #4 ainda aguarda merge autorizado; isso não invalida a aprovação da baseline nem autoriza integração automática. |

## Verificações documentais realizadas

- [x] Leitura da missão M0002 e das regras de governança/DoD/aprovação.
- [x] Revisão da visão de produto e do catálogo de requisitos existente.
- [x] Revisão das jornadas, arquitetura de referência e políticas de segurança/privacidade.
- [x] Conferência dos critérios das missões M0003–M0019 para atribuir rastreabilidade.
- [x] Conferência de que decisões sem aprovação foram mantidas como propostas.
- [x] Conferência da matriz de compatibilidade/lifecycle Windows por fonte oficial Microsoft.
- [x] Verificação de que M0002 não adicionou código, Cargo manifests, workflows ou dependências.

## Não executado / não aplicável nesta missão

- Build, Cargo, rustfmt, clippy e testes da aplicação.
- Testes reais de UI, provider, storage, tools, Skills, agents, Browser/MCP, Computer Use ou instalador.
- Execução local ou inspeção da working tree original.

Motivo: a M0002 é uma missão de requisitos/documentação; o snapshot remoto auditado em M0001 não contém aplicação Rust/GPUI nem toolchain/manifests para validar. A ausência desses testes não é apresentada como PASS.

## Conclusão

**7/7 critérios de aceitação estão PASS.** A baseline `CAPRI-1.0-RB-0.1` está aprovada. M0002 permanece `IN_REVIEW` até a integração da PR #4, que requer autorização de merge separada. Nenhuma autorização para M0003 é inferida.
