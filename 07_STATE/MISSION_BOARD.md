# Quadro de missões — Capri

**Atualizado:** 2026-12-17  
**Repositório de trabalho:** https://github.com/lmacrifilho-prog/Capri  
**Main integrada:** 215d5e761eddf0e38ccab12f35755905bec025b1  
**Branch ativa:** mission/M0007-provider-configuration-lifecycle  
**PR M0007:** #5 — Draft, sem merge.

| ID | Fase | Estado | Progresso | Dependência | Observação |
|---|---|---|---:|---|---|
| M0001 | P00 | DONE | 100% (6/6) | — | Diagnóstico |
| M0002 | P00 | DONE | 100% (7/7) | M0001 | Baseline |
| M0003 | P00 | DONE | 100% (7/7 documental) | M0002 | Arquitetura/ADRs |
| M0004 | P01 | DONE | 100% (6/6) | M0003 | Ambiente Windows reproduzível |
| M0005 | P01 | DONE | 100% (6/6 PASS) | M0004 | Fundação GPUI |
| **M0006** | P02 | **DONE** | **100% (6/6 AC PASS)** | M0005 | PR #1 merged; CI de PR #11 e CI pós-merge #12 SUCCESS |
| **M0007** | P02 | **IN_PROGRESS** | **Implementação parcial; 0/6 AC PASS** | M0005, M0003 | PR #5 Draft; DEC-013 aprova Ollama local e modelos dinâmicos; SQLite schema 2 persiste digest SHA-256 e revalida tags; edição de perfil, evidência persistida, auditoria end-to-end e Persist de providers autenticados permanecem pendentes; CI do HEAD atual aguardando |
| M0008–M0019 | P02–P06 | BLOCKED | 0% | Conforme missão | Não iniciar antes de dependências e gates |

## M0006 — integração concluída
- Repositório destino: lmacrifilho-prog/Capri.
- PR #1: https://github.com/lmacrifilho-prog/Capri/pull/1 — merged.
- Commit de merge na main: 215d5e761eddf0e38ccab12f35755905bec025b1.
- CI de PR run #11: https://github.com/lmacrifilho-prog/Capri/actions/runs/49873647312 — SUCCESS no HEAD 3bbd163b1617d45f4944775294a5bb89c8bb09db.
- CI pós-merge run #12: https://github.com/lmacrifilho-prog/Capri/actions/runs/49877130375 — SUCCESS no merge commit; job GUI skipped conforme filtro para evento push.
- Artefato do smoke: ID 17036736064, cinco PNGs e arquivo de métricas inspecionados. SHA-256 do ZIP: 40dcf2c75149dcaf4e6a2c183c6121b482525a39416aca854d6d79cdece8c428.
- Limitações: runner gráfico Windows 11 Enterprise ARM64 com aplicação x64 emulada; Windows x64 nativo e Windows 10 22H2 não demonstrados; DPI físico 96; escala 1,5× simulada; foco via mensagens Win32 não comprova teclado físico ou auditoria de leitor de tela.

## M0007 — trabalho atual
- Escopo: configuração e ciclo de vida dos provedores.
- Branch: mission/M0007-provider-configuration-lifecycle.
- PR #5: https://github.com/lmacrifilho-prog/Capri/pull/5.
- Critérios AC-01 a AC-06 permanecem NOT_VERIFIED. Ver fichas em 07_STATE/EVIDENCE/M0007/.
- DEC-013 aprovou PD-M0002-01: Ollama local como provider inicial, modelos dinâmicos e sem modelo global fixo. Escopo CREDENTIALW.Persist (Session/Local/Enterprise) permanece OPEN para providers autenticados.


### M0007 — validação de CI e evolução em 2026-12-17
- Run #114 (push): SUCCESS no HEAD de código `94380c6036ec4d80fcdfc4f563446f0b9598b04e`; job GUI SKIPPED pela condição do evento.
- Run #115 (pull_request): SUCCESS no mesmo HEAD; jobs Windows x64 e Windows 11 desktop smoke SUCCESS.
- Artefato #115: ID `17052542527`, SHA-256 `46ae683e99581a72b60d5dcbe5242a1fd39c693db2df4ea665df691bae742e5d`; seis PNGs e métricas inspecionados.
- Evidência: `07_STATE/EVIDENCE/M0007/CI-RUN-114-115-2026-12-16.md`.
- Run #152: [SUCCESS](https://github.com/lmacrifilho-prog/Capri/actions/runs/49918338832) no HEAD `11c6dfbe09d3c597a7c601243914a9dbad2a32cf`, evento `pull_request`, ambos os jobs SUCCESS; artefato ID `17054624766`, SHA-256 `a5d989770ae99f1597c3891ec978bca90ae5e4be719c226abaf235bfb2be4cb5`; seis PNGs e métricas inspecionados individualmente. Evidência acrescentada em `CI-RUN-114-115-2026-12-16.md`.


### M0007 — redaction e CI #166 (2026-12-17)
- `ProviderEndpoint::Debug` agora retorna `ProviderEndpoint([redacted])`; testes verificam ausência de host/caminho e redaction completo do ProviderProfile.
- Commits: implementação `6304a3fad007e70acb1a64ba3c95a17301f5a922`; ajuste Rustfmt `9589b52d1710e6d34e2721f3a0d44236bcecbce2`.
- Run [#166](https://github.com/lmacrifilho-prog/Capri/actions/runs/50114046209) SUCCESS; Windows x64 e Windows 11 GUI smoke SUCCESS. Run #165 push SUCCESS no job x64; GUI SKIPPED por filtro de evento.
- 64 testes workspace passaram (28 Application, 15 Desktop/GPUI, 12 Domain, 9 Infrastructure); Rustfmt, Clippy e release builds passaram.
- Artifact ID `17146375275`, SHA-256 `3e7682f0567475c9971da870512e753001c36e40f78d114aacfad8eb17e0a2df`; seis PNGs inspecionados individualmente. Evidência `CI-RUN-166-2026-12-17.md`.
- M0007 segue IN_PROGRESS, 0/6 AC PASS; AC-03 segue NOT_VERIFIED por faltarem auditorias de logs/config/export e decisão Persist.

### M0007 — composição do provider gateway (2026-12-17)
- SQLite já está composto em apps/capri-desktop/src/main.rs pelo windows_provider_profile_storage::open_default_repository(); não é correto manter o registro anterior de SQLite não composto.
- A composição Windows injeta OllamaLocalProviderAdapter nas portas de descoberta, validação e teste de conexão. O startup não faz chamadas de rede.
- A tela Provedores permite descoberta explícita do Ollama em 127.0.0.1:11434, apresenta modelos candidatos/capabilities reportadas, cria perfis pendentes e oferece teste sem enviar mensagens, desativação e remoção apenas dos metadados.
- A evidência de conexão não é persistida e não promove perfil a Ready. Edição de perfil e lifecycle completo continuam pendentes.
- Runs #276, #282, #292 e #303 falharam em validações anteriores (rustfmt, tipos ou fronteira arquitetural); as correções correspondentes estão no HEAD atual `4e7d58a15a202439a5d0c414d29becb189879fdc`. Run [#308](https://github.com/lmacrifilho-prog/Capri/actions/runs/50155058224) (pull_request) está em execução nos jobs Windows x64 e Windows 11 GUI; aguardar conclusão, inspecionar capturas/artefato e não reutilizar evidência de HEAD antigo.
- AC-M0007-01..06 permanecem NOT_VERIFIED; provider/model nominal da versão 1.0 (PD-M0002-01) e escopo CredentialPersistence (ADR-CAPRI-013) não foram decididos.

### M0007 — digest imutável e migração SQLite — 2026-12-17

- O digest do Ollama vem de `GET /api/tags` como 64 caracteres SHA-256 hexadecimais sem prefixo. A Capri normaliza para `sha256:<hex>`, persiste em descriptor/perfil e compara novamente no teste de conexão.
- Descoberta reconsulta o inventário após /api/show e rejeita snapshots mistos. Teste de conexão reconsulta /api/tags antes/depois de /api/show.
- SQLite schema 2 adiciona model_digest; migração v1→v2 mantém perfis antigos com NULL, sem criar identidade inferida. Teste de migração verifica a preservação.
- Testes cobrem digest ausente/mutável, mismatch na Application e migração v1. O resultado final depende da CI no HEAD atual e inspeção do artefato Windows GUI.
- ACs M0007 permanecem NOT_VERIFIED; M0008+ seguem bloqueadas.
