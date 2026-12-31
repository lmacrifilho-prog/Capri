# Roadmap Capri 1.0

## Sequência e entregas

| Fase | Objetivo | Missões | Gate de saída |
|---|---|---|---|
| P00 Descoberta | estado real, requisitos e arquitetura | M0001–M0003 | G0, G1 e G2 aprovados |
| P01 Fundação | ambiente reprodutível e app GPUI mínima | M0004–M0005 | G3 build/test reproduzível |
| P02 Núcleo | shell, providers, conversa e histórico | M0006–M0008 | G4 fluxo básico utilizável |
| P03 Extensibilidade | tools, Skills, agents e MCP controlado | M0009–M0012 (MCP slice) | G5 MCP com contratos/policy; Browser permanece indisponível até M0017A |
| P04 Controle | Computer Use e painel integrado | M0013–M0015 | G6 observação/ação limitada e operacional |
| P05 Experiência ampliada | decisão voz/avatar | M0016 | decisão aprovada e impactos tratados |
| P06 Qualidade e release | Browser isolado, auditoria, instalação e 1.0 | M0017A–M0019 | G7–G9 aprovados; M0017 depende de M0017A |

## Princípios de planejamento

- A DAG é soberana em relação à ordem textual.
- Gate não é liberado por calendário nem por quantidade de commits.
- Funcionalidade dependente de credencial/provedor pode ter teste fake determinístico, mas deve possuir teste de integração real documentado quando a capacidade real fizer parte da release.
- M0001 read-only. Nenhuma implementação anterior à conclusão do diagnóstico.
- M0016 deve decidir `INCLUDE` ou `DEFER`; se `DEFER`, registrar formalmente que o recurso não faz parte da 1.0 e remover somente sua dependência de gate mediante CR aprovado, não fingir que existe.

## Caminho crítico

M0001 → M0002 → M0003 → M0004 → M0005 → M0006/M0007 → M0008 → M0009 → M0010 → M0011 → M0012 (MCP slice) → M0017A (Browser) → M0017 → M0018 → M0019; M0014/M0015 continuam dependências próprias de M0017. Computer Use read-only M0013 pode evoluir em paralelo quando as dependências forem concluídas; dependências da DAG prevalecem.

## Controle de progresso

Progresso documental por missão e progresso funcional do produto devem permanecer separados. M0001–M0003 podem avançar governança/planejamento sem aumentar artificialmente a porcentagem de implementação de funcionalidades.

## DEC-022 — separação definitiva MCP/Browser

M0012 fecha apenas FR-014-MCP e não será reaberta. FR-014-BROWSER é Must e fica em M0017A, antes da auditoria M0017. R5/licenças internas e R2/R8/DNS nativo devem ser resolvidos ou formalmente aceitos em M0017 antes de GO. Nenhuma transferência de risco equivale a aceite.
