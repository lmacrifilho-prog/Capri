# Roadmap — Programa de expansão Capri pós-1.0

**Baseline:** CAPRI-POST1-EXP-0.1. **Estado:** APPROVED pela DEC-021 em 2026-12-30.  
**CR:** https://github.com/lmacrifilho-prog/Capri/issues/33  
Este roadmap começa após M0019 e não altera ROADMAP.md da Capri 1.0 ou M0013–M0019.

| Fase | Objetivo | Missões | Gate |
|---|---|---|---|
| X00 | Diagnóstico e baseline | M0020 | Auditoria read-only |
| X01 | UX e referências | M0021–M0022 | Evidências visuais/licenças/threat model |
| X02 | Adaptação e cluster | M0023, M0027 | Resource Governor e nós autenticados |
| X03 | Análise de modelos/memória | M0024 | Parser fail-closed |
| X04 | I/O e precisão | M0025 | Integridade e qualidade |
| X05 | Inferência nativa | M0026 | Execução real end-to-end |
| X06 | Distribuição | M0028–M0030 | Provas reais ou unsupported documentado |
| X07 | Orquestração | M0031 | Scheduler/checkpoint/recovery |

## DAG

M0019 → M0020; M0020 → M0021, M0022, M0023; M0023 → M0024 → M0025 → M0026; M0020 e M0023 → M0027; M0026 e M0027 → M0028; M0027 → M0029 e M0030; M0028, M0029 e M0030 → M0031.

## Regras

- Uma missão por vez; DONE exige evidência.
- Otimizar componentes existentes antes de substituir provider/backend.
- Benchmarks identificam hardware/SO/toolchain/modelo/carga.
- Não presumir memória compartilhada entre máquinas.
- Android não exige root/ROM/bootloader desbloqueado.
- Colab usa apenas mecanismos oficiais; sem evasão de cotas.
- Nenhum nó remoto recebe acesso amplo ao host.
- Roadmap não autoriza secrets, permissões, gastos, merge ou release.
