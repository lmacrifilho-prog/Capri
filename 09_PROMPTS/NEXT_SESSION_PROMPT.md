# PROMPT DE CONTINUIDADE — CAPRI / FECHAMENTO M0009

Repo: https://github.com/lmacrifilho-prog/Capri  
Branch: mission/M0009-controlled-tool-execution  
PR #8: Draft, aberta, base mission/M0008-conversation-context-history, sem merge.  
PR #7: Draft, aberta, sem merge.  
Main: 4940282a88f95b113654cf379df26d96cdd484f2, inalterada.  
Último commit de código: 618f277dc733672e04b84eea8ec855709c0bc732.  
Confirme HEAD real via GitHub antes de agir.

## Missão ativa

Fechar M0009 — Registro e execução controlada de ferramentas, sem começar M0010 e sem mesclar PRs.

## Implementação existente

- Domain contracts/manifests/schemas.
- Application registry, policy deny-by-default, approval service/ledger single-use e dispatcher com revalidação backend.
- Timeout/cancelamento/limites e executor read-only text-metrics.
- SQLite audit metadata-only, persistência em arquivo/reopen e bootstrap Windows com diretório protegido.
- Bootstrap não concede grants; falhas storage/factory mantêm dispatcher indisponível.
- Port de aprovação e testes backend existem. Modal/broker GPUI ainda não foi integrado; nenhuma tool sensível pode ser habilitada antes disso.

## Primeira ação obrigatória: CI #564

Consultar https://github.com/lmacrifilho-prog/Capri/actions/runs/51147020392.  
HEAD de código esperado: 618f277dc733672e04b84eea8ec855709c0bc732.

Verificar os dois jobs:
1. Windows x64 MSVC / Rust 1.100.1.
2. Windows 11 Enterprise desktop / native GUI smoke.

Se algum falhar, obter log, corrigir o diagnóstico real na branch da missão e validar novamente. Não marcar PASS por inferência. Se ambos passarem, baixar e inspecionar o artefato Windows 11; confirmar janela Capri válida e fechamento limpo.

## ACs e fichas individuais

Fichas em 07_STATE/EVIDENCE/M0009/:
- AC-M0009-01.md — schema/tool desconhecida.
- AC-M0009-02.md — deny-by-default.
- AC-M0009-03.md — approval válido, exato e single-use.
- AC-M0009-04.md — backend revalida/revogação.
- AC-M0009-05.md — timeout/cancelamento/limites.
- AC-M0009-06.md — output schema/bytes.
- AC-M0009-07.md — audit metadata-only e persistência.

Atualizar cada ficha para PASS apenas com teste específico + CI correspondente. Manter NOT_VERIFIED se faltar evidência. Registrar que não há teste dedicado de estresse para limite de quatro workers.

## Gates e governança

- Broker/modal visual de aprovação ainda pendente. A política atual mantém permissões vazias; não registrar ou habilitar tool Sensitive/Destructive até existir UI de aprovação que mostre ação, alvo, consequência e escopo e exija decisão explícita.
- Atualizar mission report, PROJECT_STATE, MISSION_BOARD, RISK_REGISTER, BACKLOG e este prompt.
- Manter PR #8 Draft e main inalterada. Não fazer merge, fechar PR, release ou iniciar M0010 sem autorização específica.
