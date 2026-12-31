# Índice mestre de missões Capri 1.0

## Regras de execução

- IDs são estáveis; nunca renumerar ou reutilizar.
- Executar uma missão por vez.
- `READY` só quando todas as dependências estiverem `DONE` por evidência.
- Se várias estiverem READY, selecionar menor ordem/ID salvo bloqueio documentado.
- `DEFERRED` não libera dependente automaticamente.
- Mudança de dependência requer Change Request e aprovação humana.
- `M0001` é read-only e deve preceder qualquer alteração no produto.

## Catálogo

| ID | Fase | Missão | Dependências | Estado inicial |
|---|---|---|---|---|
| M0001 | P00 | Inspeção do repositório e diagnóstico inicial | — | READY |
| M0002 | P00 | Requisitos e critérios de aceitação da 1.0 | M0001 | BLOCKED |
| M0003 | P00 | Arquitetura de referência e decisões técnicas | M0002 | BLOCKED |
| M0004 | P01 | Ambiente Windows reproduzível | M0003 | BLOCKED |
| M0005 | P01 | Fundação da aplicação GPUI | M0004 | BLOCKED |
| M0006 | P02 | Shell, navegação e estrutura visual | M0005 | BLOCKED |
| M0007 | P02 | Configuração e ciclo de vida dos provedores | M0005, M0003 | BLOCKED |
| M0008 | P02 | Conversação, contexto e histórico | M0006, M0007 | BLOCKED |
| M0009 | P03 | Registro e execução controlada de ferramentas | M0003, M0008 | BLOCKED |
| M0010 | P03 | Sistema de Skills | M0009 | BLOCKED |
| M0011 | P03 | Orquestração de agentes e tarefas | M0009, M0010 | BLOCKED |
| M0012 | P03 | Integração externa, navegador e MCP | M0009, M0011 | BLOCKED |
| M0013 | P04 | Computer Use: inspeção somente leitura | M0003, M0004, M0009 | BLOCKED |
| M0014 | P04 | Computer Use: interação controlada | M0013, M0011 | BLOCKED |
| M0015 | P04 | Painel integrado de desenvolvimento e operação | M0006, M0011, M0013 | BLOCKED |
| M0016 | P05 | Voz e avatar: decisão de inclusão | M0002, M0007, M0008 | BLOCKED |
| M0017 | P06 | Auditoria geral, segurança e testes de sistema | M0012, M0014, M0015, M0016 | BLOCKED* |
| M0018 | P06 | Empacotamento, instalação e documentação | M0004, M0005, M0017 | BLOCKED |
| M0019 | P06 | Release Capri 1.0 e encerramento | M0018 | BLOCKED |

`*` Se M0016 decidir `DEFER`, deve ser aprovado Change Request para remover a dependência funcional de M0017, mantendo M0016 concluída como decisão documental. Não marcar voz/avatar como implementada.

## DAG de dependências

```mermaid
flowchart TD
 M0001 --> M0002 --> M0003 --> M0004 --> M0005
 M0005 --> M0006 --> M0008
 M0005 --> M0007 --> M0008
 M0003 --> M0007
 M0003 --> M0009 --> M0010 --> M0011
 M0008 --> M0009
 M0009 --> M0012
 M0003 --> M0013 --> M0014
 M0004 --> M0013
 M0009 --> M0013
 M0011 --> M0014
 M0006 --> M0015
 M0011 --> M0015
 M0013 --> M0015
 M0002 --> M0016
 M0007 --> M0016
 M0008 --> M0016
 M0012 --> M0017
 M0014 --> M0017
 M0015 --> M0017
 M0016 --> M0017
 M0004 --> M0018
 M0005 --> M0018
 M0017 --> M0018 --> M0019
```

## Checklist de liberação

- [ ] Dependências conferidas por evidência.
- [ ] Branch e estado Git registrados.
- [ ] Missão escolhida está READY.
- [ ] Relatório e critérios da missão atualizados.
- [ ] Próxima missão só será iniciada após encerramento formal.


## Programa de expansão pós-1.0 — CAPRI-POST1-EXP-0.1

Aprovado pela DEC-021 / CR-0002 em 2026-12-30. Não altera a baseline Capri 1.0 nem renumera M0013–M0019. Todas as missões dependem da conclusão formal de M0019.

| ID | Fase | Missão | Dependências | Estado inicial |
|---|---|---|---|---|
| M0020 | X00 | Auditoria sistêmica, profiling e baseline | M0019 | BLOCKED |
| M0021 | X01 | Revisão visual completa, UX e Design System GPUI | M0020 | BLOCKED |
| M0022 | X01 | Estudo técnico e adaptação seletiva do DeskDive | M0020 | BLOCKED |
| M0023 | X02 | Capri Adaptive Runtime (CAR) | M0020 | BLOCKED |
| M0024 | X03 | Model Analyzer e Adaptive Memory Planner | M0023 | BLOCKED |
| M0025 | X04 | Storage Streaming, Expert Cache e precisão | M0024 | BLOCKED |
| M0026 | X05 | Native Rust Inference Engine | M0025 | BLOCKED |
| M0027 | X02 | Distributed Compute Fabric — fundação de cluster | M0020, M0023 | BLOCKED |
| M0028 | X06 | Distributed Inference, pipeline e model sharding | M0026, M0027 | BLOCKED |
| M0029 | X06 | Capri Mobile Node — Android sem root | M0027 | BLOCKED |
| M0030 | X06 | Provedor temporário Google Colab | M0027 | BLOCKED |
| M0031 | X07 | Scheduler distribuído, topologia e recovery | M0028, M0029, M0030 | BLOCKED |

### DAG do programa pós-1.0

- M0019 → M0020.
- M0020 → M0021, M0022, M0023.
- M0023 → M0024 → M0025 → M0026.
- M0020 e M0023 → M0027.
- M0026 e M0027 → M0028.
- M0027 → M0029 e M0030.
- M0028, M0029 e M0030 → M0031.

Uma missão por vez. Missões paralelas no grafo não autorizam execução concorrente. DONE exige evidência.
