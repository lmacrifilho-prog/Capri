# Gates por fase

## G0 — Diagnóstico

Inventário do repositório, branch/commit, working tree, build/tests/CI, arquitetura encontrada, código reaproveitável, lacunas e riscos. Nenhum arquivo do produto modificado em M0001.

## G1 — Requisitos

Escopo Must/Should/Could, exclusões, casos de uso, critérios verificáveis, requisitos não funcionais, decisões pendentes e matriz de rastreabilidade. Aprovação humana de itens que mudem expectativa do produto.

## G2 — Arquitetura

Contexto, componentes, dependências, dados, fluxos, threat model, storage, provider/tool/skill/agent contracts, integração Windows, GPUI, decisões e plano de migração.

## G3 — Fundação

Ambiente de build limpo, versões fixadas, GPUI mínima com janela funcional, smoke test em alvo real e CI mínima. Não liberar por um único build em máquina não identificada.

## G4 — Núcleo

Shell, provider, conversa, histórico e cancelamento integrados; erros tratados; UI responsiva; testes de domínio e walkthrough.

## G5 — Extensibilidade

Tools e Skills não executam sem policy; agentes têm budgets; MCP isolado, inventário/revisão e revogação funcionam; testes negativos passam. Browser não é liberado por G5 e permanece fail-closed até M0017A/G7.

## G6 — Controle

Modo read-only não muta; ação exige aprovação; pós-condição verificada; painel mostra estado real; kill switch e logs protegidos.

## G7 — Release candidate

M0017A Browser PASS; auditoria de licenças/crates internas (R5), supply chain, DNS nativo (R2/R8), threat review, testes integrados/regressão, compatibilidade e riscos residuais resolvidos ou formalmente aceitos. M0017 não inicia sem M0017A DONE.

## G8 — Distribuição

Instalação, upgrade, rollback quando suportado, desinstalação, assinatura/hash e documentação validados.

## G9 — 1.0

Checklist fechado, release notes, known issues, matriz real de suporte e aprovação humana para publicar.

## Gate Browser independente — DEC-022

FR-014-BROWSER é Must e pertence a M0017A. Nenhuma falha de runtime é contornada por fallback permissivo. M0012 DONE (MCP) não implica Browser DONE. M0017A deve concluir antes do gate G7/M0017.
