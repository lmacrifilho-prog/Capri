# ADR-CAPRI-011 — Enforcement central de policy e Effect Dispatcher único

- Estado: APPROVED — decisão técnica no âmbito de M0003.
- Data: 2026-12-14.
- Responsáveis/aprovador: Engenharia Capri; limites de produto conforme DEC-012.
- Missões relacionadas: M0003, M0009, M0010, M0011, M0012, M0013, M0014, M0015, M0017.

## Contexto e problema

Modelos, Skills, agentes e servidores externos podem solicitar tools com side effects. A UI não é fronteira de segurança, e aprovar genericamente uma conversa ou ferramenta permitiria replay, mudança de alvo ou elevação de privilégio.

## Drivers

NFR-001, FR-009, FR-010, FR-012–FR-015; deny-by-default, menor privilégio, auditabilidade e aprovação humana em contexto.

## Opções consideradas

### A — Policy na UI
Simples, mas contornável por outro caminho interno e sujeita a estado obsoleto.

### B — Policy central no Application Core e dispatcher único
Toda operação com efeito externo passa por um ponto de enforcement backend que revalida contexto e aprovação.

### C — Cada adapter decide suas permissões
Defesa em profundidade é útil, mas políticas divergentes tornam o enforcement inconsistente; adapter não deve ser a única autoridade.

## Decisão

Adotar B, com defesa em profundidade nos adapters:
1. Registry e schema validam a tool ID/version/input.
2. Target e recursos são canonicalizados e identificados.
3. Policy calcula actor, capability, data scope, risk e side effects.
4. Approval, quando exigida, é vinculada a OperationIntent imutável.
5. Dispatcher revalida policy, contexto, version, arguments/target digest e expiry.
6. Approval é consumida atomicamente uma vez.
7. Adapter executa com capability mínima, deadline e cancellation.
8. Output é validado/limitado/sanitizado e auditado.

Provider egress possui verificação separada: a intenção explícita do usuário em enviar uma mensagem autoriza o contexto selecionado, não arquivos extras, clipboard ou histórico irrestrito.

## Consequências positivas

Não há autorização baseada apenas no texto do modelo ou em botão UI. Replay, stale target e privilege escalation tornam-se verificáveis em contrato e testes.

## Consequências negativas/trade-offs

Dispatcher e aprovação são partes críticas; indisponibilidade da policy bloqueia ação. Digest/target fingerprint e consumo atômico exigem implementação rigorosa.

## Segurança/privacidade/compatibilidade

Fail-closed para policy failure, capability desconhecida, target ambíguo, approval expirado/replay, schema inválido ou output excessivo. READ_ONLY ainda respeita data scope. Destructive requer preview e recuperação aplicável.

## Plano de migração/rollback

M0009 implementa o contrato de tool registry/policy/dispatcher; M0012 e Computer Use reutilizam o mesmo contrato sem bypass. Qualquer exceção exige CR.

## Evidências e fontes

- 03_ARCHITECTURE/TOOL_EXECUTION_MODEL.md
- 03_ARCHITECTURE/DATA_FLOWS.md
- 03_ARCHITECTURE/SECURITY_BOUNDARIES.md
- 01_GOVERNANCE/SECURITY_RULES.md
- 02_PRODUCT/REQUIREMENTS.md, NFR-001

## Revisão futura / gatilho

Rever se existir um novo canal de side effect, adapter privilegiado ou alteração aprovada do modelo de capacidades.
