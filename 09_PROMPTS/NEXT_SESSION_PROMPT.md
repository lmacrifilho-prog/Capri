# Continuidade do Capri — M0013 — 2027-01-02

Repositório exclusivo: https://github.com/lmacrifilho-prog/Capri  
Branch: `mission/M0013-uia-read-only-inspection`  
Código validado pela CI: `d9eb02b087f00cc87e6946ae8254b692e7a89b9b`  
`main`: `4940282a88f95b113654cf379df26d96cdd484f2`, inalterada.  
PR #42: aberta, Draft, não mesclada.

## Estado
M0013 — Computer Use — inspeção somente leitura: **IN_PROGRESS, 4/6 AC PASS, 0 FAIL, 2 NOT_VERIFIED**.

- PASS: AC-M0013-02, AC-M0013-03, AC-M0013-05, AC-M0013-06.
- NOT_VERIFIED: AC-M0013-01 (falta fingerprint/state before-after e event log independente na fixture) e AC-M0013-04 (falta provar retenção/egress e handoff GPUI/model).
- Evidências individuais: `07_STATE/EVIDENCE/M0013/AC-M0013-01.md` a `07_STATE/EVIDENCE/M0013/AC-M0013-06.md`.

## Já entregue — não repetir
CI PR #2067 / run 53309162611: 2/2 SUCCESS, Windows x64 e Windows 11 GUI. CI push #2066: x64 SUCCESS; GUI skipped por evento push. 320 testes passaram, zero falhas, 2 ignored; Rustfmt, Clippy -D warnings, Release e guard passaram.
UIA live: 19 elementos. WGC live: um frame BGRA8 1026×752 (3.086.208 bytes). Observer isolado sem input; screenshots/navegação em processos posteriores. Não alegar foreground activation.
Não repetir R10 (cópia BGRA row-by-row), isolamento observer, worker queue, smoke UIA/WGC ou CI #2066/#2067.

## Pendências e riscos
- R5: fixture real de controle password pendente.
- R7: Cargo.lock versionado é antigo. Cargo gerou artefato reproduzível de 169.346 bytes, SHA-256 `0a877e3117fa0c1281067745d756dd0fc3057b64feeb80ae45a033417829e267`. Incorporar saída autêntica e validar CI --locked; não editar checksum/versão manualmente.
- R9: concluir auditoria de transitivas, licenças, advisories, manutenção, origem e SBOM.
- R11: `windows-capture 2.1.0` recria FramePool após ContentSize change antes do callback Capri. A pesquisa `07_STATE/EVIDENCE/M0013/R11-BOUNDED-WGC-FRAMEPOOL-RESEARCH-2027-01-02.md` recomenda validar item.Size e todo ContentSize antes de criar/recriar; checked arithmetic BGRA8; falhar explicitamente acima do orçamento; preservar opções obrigatórias. xcap 0.11.0 não é substituto pronto (sem teto antes do resize e cursor-disable best-effort). Não trocar dependência/fazer fork sem revisão de licença/origem, auditoria R9 e decisão registrada.
- AC-01: criar fixture com fingerprint e event log before/after; zero eventos de input/mutação.
- AC-04: integrar como dado não confiável efêmero; demonstrar ausência de persistência, egress e logging.

## Próximo passo prioritário
Resolver R11 com uma alteração safe que intercepte a dimensão antes de qualquer criação/recriação. Não alegar teto físico de overhead do driver — limitar as dimensões/bytes nominais solicitados ao FramePool. R7 e R9 também continuam gates. Depois concluir AC-01/04 e fixture password.

## Restrições
Preservar Rust + GPUI, camadas, Policy Engine, deny-by-default e fail-closed. Não introduzir unsafe, scripts arbitrários ou APIs de input em OBSERVE. Não enfraquecer guardas, testes ou opções WGC. Não reabrir missões concluídas. Não alterar main, mesclar, publicar, alterar acesso/branch protection ou mover PR #42 de Draft sem autorização explícita. Usar somente este repositório e reconciliar a ponta remota antes de cada alteração.
