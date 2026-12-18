# Estado persistente do projeto Capri

**Atualizado:** 2026-12-18  
**Repositório:** https://github.com/lmacrifilho-prog/Capri  
**Main integrada:** `4940282a88f95b113654cf379df26d96cdd484f2` (PR #6 integrada; M0008 ainda não mesclada).  
**Branch M0008:** `mission/M0008-conversation-context-history`; HEAD funcional validado `1f1de18dce5a152aa6ebb6f7d761e53c043de37c`.  
**PR #7:** Draft e aberta, não mesclada.  
**Working tree local:** `NOT_VERIFIED`.

## Estado das missões

- M0003: DONE.
- M0004: DONE.
- M0005: DONE, 6/6 PASS.
- M0006: DONE, 6/6 PASS.
- M0007: DONE, 6/6 PASS; PR #6 integrada.
- **M0008: DONE na branch, 7/7 AC PASS; CI #505 2/2 SUCCESS; PR #7 Draft, sem merge.**
- M0009: não iniciada.

## Fechamento de M0008

- AC-01..07 PASS. Fichas individuais em `07_STATE/EVIDENCE/M0008/`.
- CI #505: https://github.com/lmacrifilho-prog/Capri/actions/runs/50382768222; 145 testes do workspace por runner Windows x64 e Windows 11 Enterprise ARM64 com aplicação x64.
- Job IDs: `155439768204` (Windows x64) e `155439769133` (Windows 11 GUI).
- Artefato GUI: https://github.com/lmacrifilho-prog/Capri/actions/runs/50382768222/artifacts/17265167584. Relatório: `CI-RUN-50382768222-2026-12-18.md`.
- DEC-017 resolveu B-002 e foi aplicada a AC-07; DEC-018 resolveu B-007.
- Renomeação documentada em `FEATURE-M0008-CONVERSATION-RENAME.md`.
- Riscos R2/R3/R4 permanecem abertos e documentados: Ollama real, orçamento de tokens, teste manual do composer. R5 mitigado com limitações; R6 aceito com risco residual.
- `main` continua em `4940282a88f95b113654cf379df26d96cdd484f2`; PR #7 requer revisão e aprovação humana específica antes de merge.
