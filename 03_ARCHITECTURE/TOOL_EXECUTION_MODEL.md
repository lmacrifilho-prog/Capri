# Modelo de execução de ferramentas — M0003

## Pipeline único e obrigatório

Discovery → Registry → schema validation → canonical target resolution → Policy Evaluation → approval (se exigido) → backend authorization recheck → single-use consume → Effect Dispatcher → timeout/cancel → output validation/sanitization → Audit → response.

## Manifesto de tool

Cada tool declara id/version imutáveis, description/origin, input/output schema e limites, capabilities e data scopes requeridos, risk class (READ_ONLY, LOW_RISK, SENSITIVE, DESTRUCTIVE ou UNKNOWN), efeitos colaterais e recursos/targets, acesso filesystem/network/process/desktop, timeout/cancellation/concurrency/idempotency, approval policy e recuperação aplicável, hash/integrity, license e ownership.

UNKNOWN deve ser negado até classificação. Tool desconhecida, versão duplicada, schema inválido ou output excessivo é rejeitado.

## OperationIntent

Snapshot imutável de actor/contexto, tool ID/version/hash, target/resource fingerprint, argument digest e data scope, capabilities solicitadas, risk class e side effects, policy version, deadline, correlation ID e idempotency key se aplicável.

Approval autoriza apenas esse digest. Não existe approval genérica por tool, por conversa ou para a sessão inteira na baseline.

## Approval record

Uma aprovação contém approver, intent ID/digest, decisão, timestamp, expiração, nonce/opaque handle, consumo e revogação. Expira e só pode ser consumida uma vez. Dispatcher revalida target, policy, tool version, arguments e context; alterações invalidam approval.

## Enforcement

UI é apenas a superfície de consentimento. O dispatcher deve ser a única porta para adapters com efeitos externos. Nenhum outro módulo recebe acesso direto a APIs mutáveis ou shell. Se Policy Engine falhar ou ficar indisponível, negar.

## Classes e confirmação

- READ_ONLY: não altera estado externo, mas ainda precisa de data-scope e target access.
- LOW_RISK: efeito limitado e reversível; policy define quando confirmação explícita é necessária.
- SENSITIVE: consentimento contextual obrigatório, operação exata e backend recheck.
- DESTRUCTIVE: preview detalhado, confirmação explícita e recuperação/backup quando aplicável.
- UNKNOWN: deny.

## Testes obrigatórios em M0009/M0017

Input malformado, JSON profundo/excessivo, tool não registrada, permissão negada, approval ausente/expirada/replay/stale, troca de target/argumento, policy service indisponível, timeout, cancelamento, side effect duplicado, output malicioso e logs sem secret.
