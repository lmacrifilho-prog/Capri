# Contexto atual da Capri — transição M0007 → M0008

**Atualizado:** 2026-12-18 (America/Sao_Paulo)
**Repo:** https://github.com/lmacrifilho-prog/Capri
**Main atual antes do merge:** 215d5e761eddf0e38ccab12f35755905bec025b1
**Branch de integração:** fix/M0007-connect-error-and-profile-lifecycle
**PR M0007:** https://github.com/lmacrifilho-prog/Capri/pull/6 — Ready for review; merge pendente.
**M0007:** DONE; 6/6 AC PASS; DEC-015 aceita R5 com risco residual.
**M0008:** READY após dependências M0006 e M0007 concluídas por evidência; implementação aguarda integração da PR #6 à main.

## Evidência de M0007

- CI #423: https://github.com/lmacrifilho-prog/Capri/actions/runs/50291432430 — 2/2 SUCCESS.
- CI #425: https://github.com/lmacrifilho-prog/Capri/actions/runs/50293771857 — 2/2 SUCCESS; 102 testes por runner, Rustfmt, Clippy -D warnings, release build e smoke nativo.
- Código funcional validado em Windows x64 MSVC e Windows 11 ARM64 com aplicação x64.
- AC-M0007-01..06: 6/6 PASS, fichas individuais em 07_STATE/EVIDENCE/M0007/.
- DEC-015: R5 aceito com risco residual; connect/write síncronos seguem deadline-bounded e não são interrompidos no meio. O worker pode permanecer ocupado até retorno/timeout; OutcomeUnknown impede evidência tardia.
- Limitações mantidas: sem smoke Ollama real, sem Windows 10 22H2 ou Windows x64 gráfico nativo, sem logoff/login físico de LocalMachine; auditoria automática ampla de supply chain fica para M0017.

## Próxima missão — M0008: Conversação, contexto e histórico

Documento: 05_MISSIONS/M0008_CONVERSACAO_CONTEXTO_E_HISTORICO.md.

Objetivo: entregar fluxo central de conversa com contexto explícito, histórico persistente e cancelamento. Sete critérios iniciais NOT_VERIFIED:
- AC-01: envio e recebimento ponta a ponta;
- AC-02: ordem e consistência após restart;
- AC-03: estados streaming/completed/cancelled/failed distinguíveis;
- AC-04: contexto minimizado e explicável;
- AC-05: resposta parcial cancelada nunca exibida como completa;
- AC-06: falhas não corrompem conversa nem travam a UI;
- AC-07: política de exclusão e anexos testada/documentada.

A UI de Conversas ainda é placeholder do shell. M0007 fornece provider gateway para discovery/configuração/teste, mas não equivale a um adapter completo de geração de conversa.

## Decisões e riscos a preservar

- Ollama local permanece o provider inicial aprovado por DEC-013; discovery e teste M0007 não enviam conteúdo de chat.
- Streaming/capabilities só podem ser usados quando a API realmente suportar e a evidência confirmar.
- B-002 permanece OPEN: retenção, criptografia adicional, backup/restore e exclusão do histórico precisam de política explícita.
- B-007 permanece OPEN: definir troca do modelo ativo após startup, respeitando requests em andamento e estado da conversa; não fazer hot-swap implícito.
- Não implementar exclusão irreversível, limpeza de derivados/índices ou política de anexos sem decisão aprovada.
- Sem sync/telemetria de conteúdo por padrão; não colocar secrets no histórico ou no SQLite de perfis.
- Providers autenticados continuam desabilitados até integração própria do cofre.

## Próxima ação imediata

1. Confirmar que a PR #6 foi integrada e que a main contém o merge commit.
2. Confirmar estado atual de CI da branch principal após o merge; não assumir resultados por herança.
3. Criar branch exclusiva de M0008 a partir da main integrada.
4. Ler as entradas obrigatórias listadas na missão M0008 e executar apenas essa missão.
5. Tratar B-002/B-007 como decisões abertas; começar por inspeção arquitetural e desenho de contratos, sem ações destrutivas ou mudança de escopo.