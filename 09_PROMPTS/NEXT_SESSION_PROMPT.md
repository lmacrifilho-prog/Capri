# PROMPT DE CONTINUIDADE — CAPRI / M0012

Continue exclusivamente a missão M0012 no repositório GitHub `lmacrifilho-prog/Capri`.

## Regra de entrada

Antes de qualquer escrita:
1. Leia `AGENTS.md`, `AI_RULES.md`, `README.md`, `QUICK_REFERENCE.md`.
2. Leia `01_GOVERNANCE/DECISION_LOG.md`, `02_PRODUCT/REQUIREMENTS.md`, `02_PRODUCT/ACCEPTANCE_TRACEABILITY.md`, `03_ARCHITECTURE/MCP_AND_BROWSER_INTEGRATION.md`, `04_ROADMAP/ROADMAP.md` e `06_WORKFLOW/CHAT_HANDOFF_PROTOCOL.md`.
3. Leia os documentos atualizados abaixo.
4. Reconfirme o estado real de GitHub: branch, HEAD, PR #32, `main`, workflows e artefatos. O snapshot deste prompt é o ponto de partida, não substitui consulta atual.
5. Uma missão por vez. Preserve alterações existentes. Nunca force-push, merge, feche PR ou publique release sem autorização humana específica.

## Produto e missão

Capri é desktop Rust + GPUI. Missão ativa: **M0012 — Integração externa, navegador e MCP**. Estado: `IN_PROGRESS / NOT_READY_FOR_DONE`.

O slice MCP tem 7/7 critérios PASS dentro do escopo documentado. Isso não conclui a missão inteira: FR-014 Browser permanece Must, R6 aberto, e ainda há gates de supply chain/licenças, risco DNS residual e decisão CR-0001 pendente.

## Estado GitHub observado em 2026-12-29

- Repositório: `lmacrifilho-prog/Capri`.
- Branch integrada: `integration/M0012-browser-supply-chain`.
- HEAD no snapshot: `f77b9f746a88b1224446f16ba60d2de1ed321c2a`.
- PR #32: Draft, aberta, mergeable, não mesclada; base `mission/M0012-discovery-integration`.
- `main`: `4940282a88f95b113654cf379df26d96cdd484f2`, inalterada.
- Último código relevante: commit `f41fdf669ec8fdd0480bdb1e4eec29b6e609cd49` extrai `run_bounded_dns_lookup` e incorpora teste determinístico de ownership do permit. Commit posterior `f77b9f746a88b1224446f16ba60d2de1ed321c2a` documenta evidências; não altera código.

## Execuções e evidências em aberto

1. **CI integrada da PR #32:** [run #52527845417](https://github.com/lmacrifilho-prog/Capri/actions/runs/52527845417), HEAD `f77b9f746a88b1224446f16ba60d2de1ed321c2a`. Na última consulta, Windows x64 e Windows 11 estavam em execução/inicialização e RustSec/SBOM estava em fila. Inspecione todos os jobs, logs e artefatos; não reutilize os resultados de execuções supersedidas.
2. **Feature graph:** [run #52527845515](https://github.com/lmacrifilho-prog/Capri/actions/runs/52527845515), HEAD `f77b9f746a88b1224446f16ba60d2de1ed321c2a`, ainda em andamento. A execução anterior #52527530000 passou no código `f41fdf6`; artefato #18146503299 indicou ausência de caminhos para `paste`, `ravif` e `rav1e` no grafo efetivo. Isso não substitui o audit global nem decisão de licença.
3. **Browser/WebView2:** branch experimental `research/M0012-webview2-session-mode-ordered`, HEAD `789ddaba9702968381a063f83baf8ece690bc36d`; [run #52526271656](https://github.com/lmacrifilho-prog/Capri/actions/runs/52526271656) ainda estava em `fmt/Clippy/test/build`; não existia resultado final do probe. A branch usa runtime Canary selecionado dinamicamente e Microsoft-signed, consulta o schema CDP do perfil WebView2 embutido e mantém o requisito de evento real browser-process. **Não integrar a experiência antes de CI concluída e artefatos inspecionados.**
4. **DNS isolado:** [run #52391503285](https://github.com/lmacrifilho-prog/Capri/actions/runs/52391503285) SUCCESS em Windows x64, Rust 1.100.1, fmt, Clippy `-D warnings`, testes workspace e Release build. O teste prova que o permit não é liberado enquanto o worker bloqueante continua ativo, que não ocorre fan-out e que há recuperação após o worker terminar. Não prova cancelamento forçado de `ToSocketAddrs`.

## Pendências e limites obrigatórios

- **R6 / FR-014 Browser:** só a forma de evento `Page.fileChooserOpened` com `type=openFile`, sem `backendNodeId` e sem `requestId` em modo cancel, pode satisfazer o gate atual. Comando CDP aceito ou schema de Edge separado não é prova suficiente. Não remover asserções e não liberar navegação se falhar.
- Mesmo com prova para HTML `input[type=file]`, ainda é necessário testar individualmente `showOpenFilePicker`, `showSaveFilePicker` e `showDirectoryPicker` em contexto seguro com user gesture.
- **R2/R8:** o worker do resolver continua não cancelável à força; o gate de uma vaga contém fan-out e o deadline limita o waiter. Manter risco residual e exigir mitigação melhor ou aceitação humana formal.
- **R5:** normalização estrita de 25 ocorrências de licenças de terceiros e audit/SBOM têm evidência positiva; os quatro pacotes Capri (`capri-desktop`, `capri-domain`, `capri-application`, `capri-infrastructure`) continuam sem decisão de licença do titular. Não escolher licença por inferência.
- **CR-0001:** DRAFT / AWAITING HUMAN DECISION. FR-014 continua Must. Não desmembrar ou rebaixar requisito sem aprovação explícita.
- **B-008:** GATED. Manter `tools/call`, `resources/read`, OAuth/bearer, STDIO, browser pessoal e grants Sensitive/Destructive desabilitados.
- Não marcar M0012 DONE com Browser, R5 ou R2/R8 pendentes. Não mesclar PR #32 nem alterar `main`.

## Primeiro passo

Consultar imediatamente os resultados mais recentes de #52527845417, #52527845515 e #52526271656. Inspecionar logs e artefatos. Se houver falha, identificar a causa concreta, corrigir somente na branch apropriada, e repetir os gates necessários. Após resultados, atualizar evidências e estados com hashes/IDs exatos; preserve PR #32 em Draft até autorização humana.
