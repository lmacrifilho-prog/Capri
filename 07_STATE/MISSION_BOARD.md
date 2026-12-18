# Quadro de missões — Capri

**Atualizado:** 2026-12-17  
**Repositório de trabalho:** https://github.com/lmacrifilho-prog/Capri  
**Main integrada:** `215d5e761eddf0e38ccab12f35755905bec025b1`  
**Branch ativa:** `fix/M0007-connect-error-and-profile-lifecycle`  
**PR M0007:** [#6 Draft — aberta, sem merge](https://github.com/lmacrifilho-prog/Capri/pull/6)

| ID | Fase | Estado | Progresso | Dependência | Observação |
|---|---|---|---:|---|---|
| M0001 | P00 | DONE | 100% (6/6) | — | Diagnóstico |
| M0002 | P00 | DONE | 100% (7/7) | M0001 | Baseline |
| M0003 | P00 | DONE | 100% (7/7 documental) | M0002 | Arquitetura/ADRs |
| M0004 | P01 | DONE | 100% (6/6) | M0003 | Ambiente Windows reproduzível |
| M0005 | P01 | DONE | 100% (6/6 PASS) | M0004 | Fundação GPUI |
| **M0006** | P02 | **DONE** | **100% (6/6 AC PASS)** | M0005 | PR #1 merged; CI pré/pós-merge concluídas |
| **M0007** | P02 | **IN_PROGRESS** | **4/6 AC PASS** | M0005, M0003 | PR #6 Draft; AC-02 UI E2E e AC-03 auditoria de segredos pendentes |
| M0008–M0019 | P02–P06 | BLOCKED | 0% | Conforme missão | Não iniciar antes de dependências e gates |

## M0007 — estado atual

- HEAD: `75ee6a50c77060a35b724365d58a777d7e99cfb8`.
- DEC-013 aprova Ollama local como provider inicial; modelos instalados são descobertos dinamicamente; nenhum modelo global fixo.
- Implementados: descriptor com API/digest/capabilities, edição de perfil com revisão monotônica, evidência persistida e transição Ready transacional, SQLite schema v4, gateway Ollama local e UI GPUI.
- CI [#50186653669](https://github.com/lmacrifilho-prog/Capri/actions/runs/50186653669): 2/2 jobs SUCCESS; 98 testes passaram em cada ambiente Windows; Rustfmt, Clippy e release build aprovados.
- Artefato GUI ID `17178640636`, SHA-256 `4fd63f6f5625427abf09ec99ae01242ee14ca6c2352fa771f0a593d9bc7ccb8a`; seis PNGs e métricas inspecionados.
- AC-01, AC-04, AC-05 e AC-06: PASS. AC-02 e AC-03: NOT_VERIFIED.

## Evidências por critério

- `07_STATE/EVIDENCE/M0007/AC-M0007-01.md` — PASS.
- `07_STATE/EVIDENCE/M0007/AC-M0007-02.md` — NOT_VERIFIED; falta fluxo integrado completo por UI.
- `07_STATE/EVIDENCE/M0007/AC-M0007-03.md` — NOT_VERIFIED; falta auditoria de segredos em todas as superfícies.
- `07_STATE/EVIDENCE/M0007/AC-M0007-04.md` — PASS.
- `07_STATE/EVIDENCE/M0007/AC-M0007-05.md` — PASS.
- `07_STATE/EVIDENCE/M0007/AC-M0007-06.md` — PASS.
- Relatório: `07_STATE/EVIDENCE/M0007/CI-RUN-50186653669-2026-12-17.md`.

## Próximo trabalho

1. Fechar o teste de integração UI para criar/editar/testar/listar/desativar/remover com runtime composto e storage/ACL reais.
2. Fazer auditoria end-to-end de logs/config/export/backup/crash dumps e decidir Persist.
3. Só depois reavaliar AC-02/03 e o fechamento da M0007. Não promover a missão para DONE enquanto qualquer AC obrigatório permanecer NOT_VERIFIED.


A CI documental #50189107851 gerou o artefato GUI `17178876709`; a tela Provedores foi capturada vazia. AC-02/03 não foram promovidos. Evidência: `07_STATE/EVIDENCE/M0007/CI-RUN-50189107851-2026-12-17.md`.
