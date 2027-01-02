# Prompt de continuidade — Capri — M0013 — 2027-01-02

Use exclusivamente https://github.com/lmacrifilho-prog/Capri. Não use nem consulte macrifilho13-netizen/Capri.

## Primeira etapa — reconciliação remota obrigatória

Antes de editar:
1. Consulte `main`, a branch `mission/M0013-uia-read-only-inspection`, PR #42, branches/PRs relevantes e os workflows atuais.
2. Releia `07_STATE/PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md`, esta missão, ADR-CAPRI-015, arquitetura de Computer Use, política de dependências/licenças e o handoff mais recente.
3. Compare com os artefatos/logs do GitHub Actions; os registros de execução deste arquivo são snapshots, não autoridade sobre estado remoto atual.
4. Preserve alterações concorrentes: reconsulte o HEAD e blob SHA imediatamente antes de cada escrita. Não sobrescreva um HEAD que tenha avançado.

## Ponto de partida confirmado nesta sessão

- Repositório oficial: `lmacrifilho-prog/Capri`.
- `main`: `4940282a88f95b113654cf379df26d96cdd484f2`, inalterada.
- Branch de trabalho: `mission/M0013-uia-read-only-inspection`.
- Código HEAD observado: `2dc7b60b756d3dc6bf51b1850cb6928add66564f`.
- PR #42: aberta, Draft, não mesclada; base `mission/M0013-computer-use-read-only-isolated` em `246057218530243df0738c1962e5cb8cd51e60cf`.
- Missão M0013: `IN_PROGRESS`, 0/6 AC PASS e 6/6 NOT_VERIFIED.
- M0003, M0004 e M0009 estão DONE por evidência. M0012 não é dependência; não reabrir missões concluídas.
- CI #2052 (push) e #2053 (PR) estavam `in_progress` no HEAD `2dc7b60` na última consulta. Reconsultar antes de qualquer alteração de código.

## Implementação atual e revisão

- Worker COM MTA, enumeração/revalidação de janelas e inspeção UIA read-only já estão implementados; a correção Busy versus WorkerUnavailable da linha anterior já foi entregue. Não repetir.
- Commit `7691cce` adicionou Windows Graphics Capture 2.1.0 para um único frame BGRA8 limitado, sem cursor e sem input. A captura existe no código; não declarar funcional até o smoke real passar.
- Commit `2dc7b60` corrigiu Rustfmt/import detectados em #2051.
- Finding aberto: `copy_bgra_frame` chama `FrameBuffer::as_nopadding_buffer(&mut Vec)`; quando não há padding, a API pode retornar o slice bruto sem preencher o Vec destino. Corrigir com cópia explícita por linha a partir de `as_raw_buffer()`, usando checked arithmetic, tamanho de linha/row pitch, rejeição de buffer truncado e limpeza da cópia temporária.
- Adicionar testes unitários tight/no-padding, padded e truncated; revalidar no Windows x64 e no Windows 11 live capture smoke.
- O cabeçalho de `windows_computer_use.rs` ainda diz que captura é Unsupported; atualizar junto à implementação, sem deixar documentação contraditória.
- A dependência `windows-capture = "=2.1.0"` é nova, declarada MIT e introduz bindings `windows 0.101.x`, coexistindo com `0.62.x` (UIA) e `0.61.x` (GPUI/zed-scap). Completar revisão transitive/license/maintenance/advisories/SBOM; não supor ausência de risco.
- Cargo.lock versionado não foi reconciliado. O artefato #2051 gerado por Cargo tem Cargo.lock de 169346 bytes e SHA-256 `0a877e3117fa0c1281067745d756dd0fc3057b64feeb80ae45a033417829e267`. Estabilizar resolução e confirmar reprodução antes de versionar; não editar checksums manualmente.
- Vendor UIA tem unsafe COM upstream confinado; crates Capri first-party usam `forbid(unsafe_code)`. Não alegar que dependências externas não contêm unsafe.

## Próximas ações

1. Obter status finais/logs/artefatos de #2052 e #2053 no HEAD exato e registrar só os resultados realmente executados.
2. Quando não houver CI ativa que possa ser cancelada, corrigir cópia de frames no-padding/padded e adicionar os testes; preservar fila/timeout e evitar bloquear indefinidamente o worker MTA.
3. Rodar CI completa Windows x64 + Windows 11, incluindo UIA smoke e WGC live capture; inspecionar os artefatos e a limpeza do processo.
4. Revisar dependências e lockfile com o Cargo e auditoria do grafo; evitar alterações manuais ou atualização em lote.
5. Revalidar a guarda estrutural read-only, a política de password fields, ausência de input e não persistência. Investigar a integração do observer na composition root GPUI sem introduzir ações.
6. Produzir evidência individual AC-M0013-01..06. Manter NOT_VERIFIED até prova direta por critério; OCR local e composição GPUI ainda não demonstrados.

## Restrições obrigatórias

Preservar Rust + GPUI, arquitetura em camadas, Policy Engine, deny-by-default, fail-closed e guardas existentes. Não introduzir `unsafe`, execução arbitrária de scripts, foco, clique, teclado, mouse, Invoke, Select, SetValue ou API mutável em OBSERVE. Não enfraquecer teste, workflow ou policy. Não alterar `main`, mesclar, publicar release, alterar acesso, promover PR #42 de Draft ou executar ação sensível sem autorização explícita. Não reabrir missões concluídas.

Não fazer trabalho local fictício: registrar Cargo/testes locais como NÃO EXECUTADOS quando o workspace não estiver disponível. Evidência remota deve sempre ser ancorada no SHA do run.


## Última fotografia — M0013 / CI #2060 (2027-01-02)

- Branch de código executada: `mission/M0013-uia-read-only-inspection`; SHA executado: `74ff48830147f95ae035d8797f809e66c23f5b4a`. A PR #42 continua aberta/Draft, base `mission/M0013-computer-use-read-only-isolated`.
- Run #2060 / PR event: o job Windows 11 ARM64/x64 concluiu SUCCESS; o job Windows x64 ainda estava in_progress. Run #2059 / push event também tinha job Windows x64 in_progress; seu job GUI foi skipped por evento push.
- O teste UIA vivo e o teste WGC vivo passaram no Windows 11. Consulte `07_STATE/EVIDENCE/M0013/CI-RUN-2060-WIN11-UIA-WGC-2027-01-02.md`.
- A correção do BGRA row-pitch foi validada: tight, padded, truncated e live capture. R10 CLOSED.
- Não confundir o smoke vivo read-only com o harness de navegação: UIA/WGC são executados antes de Tab/Enter no processo da fixture. O adapter não invocou input APIs.
- Cargo.lock permanece não sincronizado no repositório apesar de resolução reproduzível entre runners. R9 de supply-chain também continua aberto.
- M0013 permanece IN_PROGRESS, 0/6 AC PASS, 6/6 NOT_VERIFIED. Próximo trabalho: aguardar e inspecionar #2059/#2060 x64; depois atualizar lockfile de forma controlada, completar auditoria de dependências e elaborar provas individuais dos ACs. Sem merge, sem alteração em main, sem mudança de Draft.
