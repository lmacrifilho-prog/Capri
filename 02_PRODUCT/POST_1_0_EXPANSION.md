# Baseline de expansão — CAPRI-POST1-EXP-0.1

**Estado:** APPROVED pela DEC-021 / CR-0002 em 2026-12-30.  
**Natureza:** escopo de produto pós-Capri 1.0. Não substitui CAPRI-1.0-RB-0.1.

## Resultado pretendido

Evoluir a Capri para uma aplicação Rust + GPUI eficiente e adaptativa, com UX consistente, adaptação de recursos, análise/inferência nativa de modelos e computação distribuída segura.

## Capacidades aprovadas para investigação e evolução

1. Auditoria de desempenho e baseline de CPU, RAM, startup, GPUI, agentes, I/O, SQLite, rede, dependências e builds.
2. Revisão visual, acessibilidade, Design System e otimização GPUI.
3. Estudo seletivo do DeskDive condicionado a licença, threat model e compatibilidade.
4. CAR: Hardware Profiler, Resource Governor, Inference Profiler e autotuning.
5. Model Analyzer, Memory Planner, storage streaming, expert cache e análise de precisão.
6. Primeiro motor de inferência local Rust com comparação ao Ollama.
7. Distributed Compute Fabric com Device Registry, Node Agent e Resource Broker autenticados.
8. Inferência distribuída task/pipeline/model sharding; tensor parallelism somente quando medido.
9. Android Mobile Node sem root, bootloader desbloqueado ou ROM modificada.
10. Colab temporário opcional por mecanismos oficiais e permitidos.
11. Scheduler adaptativo, benchmarks, checkpoints, recuperação e fallback local.

## Limites

- Núcleo novo da Capri em Rust; GPUI permanece UI desktop.
- Preservar modular monolith e quatro crates/boundaries.
- Policy Engine e Effect Dispatcher únicos e autoritativos.
- Least privilege, deny-by-default, aprovação humana, auditabilidade, cancellation, budgets e fail-closed preservados.
- Nós remotos sem acesso amplo a filesystem, secrets, processos, shell ou desktop.
- Métricas desconhecidas são UNKNOWN; GPU/NPU só suportadas após verificação.
- Benchmarks antes/depois obrigatórios; sem ganhos inventados.
- Modelo original imutável; derivados com proveniência/hash/licença.
- Não incorporar GPL sem revisão e decisão específica.
- Proibida evasão de cotas Colab, rotação de contas, keepalive, proxy ou hosting não permitido.
- Nenhuma despesa/serviço pago automático.
- DEC-013/018 permanecem: sem hot-swap durante geração; seleção automática exige decisão específica.
- Nenhum merge, release, publicação ou ação destrutiva sem autorização.

## Conclusão global

Cada missão tem ACs PASS/FAIL/NOT_VERIFIED, evidências reproduzíveis, CI, auditoria de licenças/SBOM, riscos tratados e handoff. Capacidades não suportadas devem ser declaradas, nunca simuladas.
