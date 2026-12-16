# Arquivo de PRs históricas migradas — M0004 e M0005

Este documento preserva metadados, descrições e comentários disponíveis das PRs já encerradas no repositório de origem. É um registro histórico; não representa novas PRs merged neste repositório.

Origem: https://github.com/macrifilho13-netizen/Capri  
Destino: https://github.com/lmacrifilho-prog/Capri

## PR #8 — M0004: reproducible Windows build environment

- URL original: https://github.com/macrifilho13-netizen/Capri/pull/8
- Estado original: CLOSED / MERGED
- Fechada e mesclada em: 2026-12-15 04:17:56 UTC
- Branch de origem: `mission/M0004-windows-reproducible`
- HEAD original: `89c432ae3951dc1ff739773f1b404bc5a91a0595`
- Base original: `main` em `3eab8a08f6e625ab51f4b0dee51218b7e3ca8ccc`
- Run citado no texto original: [run #5](https://github.com/macrifilho13-netizen/Capri/actions/runs/49457507559)

### Descrição original

Entregar a baseline reproduzível de toolchain Windows, setup PowerShell, smoke build e CI exigidos pela M0004.

Entregáveis:
- Rust 1.100.1 e target x86_64-pc-windows-msvc fixados.
- MSVC 14.44.35207 e Windows SDK 10.0.26100.0 identificados e validados no runner.
- GPUI 0.3.0 + gpui_platform 0.3.0 pareados; rusqlite 0.44.0 com bundled SQLite 3.55.0 documentado nos ADRs.
- Smoke crate isolado, sem dependências externas e fora do escopo funcional da aplicação.
- Validador PowerShell para toolchain, Visual Studio, SDK, secrets/outputs, fmt, clippy, test, build e execução.
- GitHub Actions Windows com permissions contents:read, checkout por SHA completo e persist-credentials:false.
- Matriz Windows 10 22H2 / Windows 11 e aviso explícito de lifecycle.
- Evidência por critério AC-M0004-01..06 e sincronização de estado/handoff.

Validação declarada no fechamento:
- Run #5 SUCCESS — rustfmt, clippy -D warnings, 1 teste, release build e execução do smoke binary.
- Os quatro primeiros runs falharam durante o ajuste do baseline; as causas foram corrigidas sem desativar os controles.

Limitações declaradas:
- O smoke crate não é a aplicação Capri e não abre janela GPUI.
- GPUI real, runtime Windows 10/11 desktop, UIA/COM, Credential Manager e SQLite runtime não foram testados.
- A estação local original permanece NOT_VERIFIED.
- O workspace real e lockfile de produção ficam para M0005/M0008.
- AC-M0004-01..06: 6/6 PASS, com evidência individual em 07_STATE/EVIDENCE/M0004/.
- O texto original dizia: não fazer merge sem revisão e autorização explícita.

### Comentários e revisão originais

#### Comentário inline — workflow (15/12/2026 04:04:18 UTC)

URL: https://github.com/macrifilho13-netizen/Capri/pull/8#discussion_r4924071417

> Necessário para reprodutibilidade: este comando está sendo usado antes de a toolchain pinned ser instalada explicitamente. O log do CI mostra `rustup` auto-instalando a toolchain ausente e avisa que esse comportamento está depreciado (`auto-installation is deprecated ... use rustup install instead`). Substitua por `rustup toolchain install 1.100.1 --profile minimal --component rustfmt --component clippy --target x86_64-pc-windows-msvc` (ou equivalente explícito) e então execute o validador. Evite depender do fallback de auto-instalação do `component add`.

#### Comentário inline — AC-M0004-04 (15/12/2026 04:04:18 UTC)

URL: https://github.com/macrifilho13-netizen/Capri/pull/8#discussion_r4924071422

> Atualizar rastreabilidade: esta evidência ainda referencia o run #8/commit `ca75d4...`, mas o HEAD atual da PR é `9ce4f1c9...`; os checks que validaram o HEAD atual são run #11 (push) e #12 (pull_request), ambos SUCCESS. Atualize também o relatório da missão, BUILD_ENVIRONMENT_WINDOWS.md, handoff e prompt de continuidade para registrar o HEAD/execuções atuais, sem deixar `e0ccd27...`/`ca75d4...` como referência da ponta da branch.

#### Revisão COMMENTED (15/12/2026 04:04:18 UTC)

URL: https://github.com/macrifilho13-netizen/Capri/pull/8#pullrequestreview-6344199156

> Revisão técnica — M0004. A estrutura geral está bem delimitada: o smoke crate não se apresenta como aplicação Capri, o workflow usa permissões mínimas e checkout por SHA, e as limitações de GPUI/runtime Windows estão explicitadas.
>
> Achados para correção antes do merge:
> 1. Provisionamento Rust no CI: a etapa usava `rustup component add --toolchain ...` antes de instalação explícita. O log registrou auto-instalação depreciada. A CI deveria instalar explicitamente Rust 1.100.1, perfil, target, rustfmt e clippy.
> 2. Rastreabilidade documental: evidências ainda apontavam para HEAD anterior e run antigo. Atualizar missão, handoff, BUILD_ENVIRONMENT_WINDOWS.md e AC-M0004-04 para o HEAD efetivamente revisado.
>
> Conclusão: comentários registrados; não houve aprovação de merge. A PR deveria ser atualizada e os checks reexecutados no novo HEAD.

#### Resposta inline — correção de workflow (15/12/2026 04:13:33 UTC)

URL: https://github.com/macrifilho13-netizen/Capri/pull/8#discussion_r4924144785

> Corrigido no commit `2d0c8b56d616d8cd3cfdad950dca1e1716416211`: o workflow instala explicitamente Rust 1.100.1, perfil minimal, target MSVC x64, rustfmt e clippy antes do validador. Runs #13 (push) e #14 (pull_request) passaram; os dois logs mostram o comando `rustup toolchain install` e não contêm o aviso de auto-instalação depreciada. A sincronização documental também passou nos runs #15/#16.

#### Resposta inline — rastreabilidade (15/12/2026 04:13:36 UTC)

URL: https://github.com/macrifilho13-netizen/Capri/pull/8#discussion_r4924145112

> Rastreabilidade atualizada nos documentos da M0004, em `BUILD_ENVIRONMENT_WINDOWS.md`, `AC-M0004-04.md`, handoff, quadro/estado e `NEXT_SESSION_PROMPT.md`. A evidência agora registra o commit corretivo `2d0c8b56d616d8cd3cfdad950dca1e1716416211`, runs #13/#14 (push e pull_request, ambos SUCCESS) e a sincronização documental #15/#16 (também SUCCESS). O HEAD corrente da PR é consultado dinamicamente no GitHub, sem usar SHAs antigos como ponta atual.

#### Submissões de revisão adicionais

- [Review 6344290768](https://github.com/macrifilho13-netizen/Capri/pull/8#pullrequestreview-6344290768) — estado COMMENTED; sem corpo adicional.
- [Review 6344291187](https://github.com/macrifilho13-netizen/Capri/pull/8#pullrequestreview-6344291187) — estado COMMENTED; sem corpo adicional.

## PR #9 — M0005: establish minimal GPUI application

- URL original: https://github.com/macrifilho13-netizen/Capri/pull/9
- Estado original: CLOSED / MERGED
- Fechada e mesclada em: 2026-12-15 18:33:29 UTC
- Branch de origem: `mission/M0005-gpui-app-foundation`
- HEAD original: `d30070ea3b146ee3e1e87d8c3c3db9c97431eb6d`
- Base original: `main` em `002bf160344361b6191f7e3f6bceed31eaa69f8c`
- Run citado no texto original: [run da PR #9](https://github.com/macrifilho13-netizen/Capri/actions/runs/49612669197)

### Descrição original

Estabelecer a fundação mínima da aplicação desktop Capri em Rust + GPUI 0.3.0, conforme ADR-CAPRI-010 e ADR-CAPRI-014.

Escopo implementado:
- Workspace Cargo com os quatro crates aprovados: domain, application, infrastructure e desktop.
- Entry point GPUI e janela raiz que apresenta Capri.
- Bootstrap mínimo da camada Application, sem efeitos externos.
- Teste headless da root view usando o suporte de testes GPUI.
- Validação Windows do workspace de produção.
- Smoke test reproduzível da janela nativa em sessão interativa Windows.
- Encerramento formal da M0005, com relatório, critérios de aceitação e evidências versionadas em 07_STATE/EVIDENCE/M0005.

Validação final declarada para o commit `d30070e`:
- Windows x64 MSVC / Rust 1.100.1: PASS.
- Windows 11 Enterprise desktop / native GUI smoke: PASS.
- `cargo fmt --all -- --check`, Clippy com `-D warnings`, testes do workspace e build Release: PASS.
- Captura visual da janela Capri e encerramento por `WM_CLOSE`: PASS, processo terminou com ExitCode 0.

Limites explícitos:
- Teste gráfico em host Windows 11 Enterprise ARM64, com executável x64 em emulação; não comprova Windows 10 22H2 nem host Windows x64 nativo.
- Smoke crate M0004 independente e preservado.
- Providers, conversa, tools, Skills, agentes, Computer Use e persistência não foram antecipados.
- A PR foi liberada para revisão e integrada à `main` após aprovação humana explícita.

### Comentários e revisões originais

A consulta aos endpoints de issue comments, review comments e reviews da PR #9 retornou zero registros. A descrição e os metadados acima são os registros disponíveis.

## Nota sobre fidelidade do arquivo histórico

Os textos e links acima foram copiados da API do repositório de origem. As PRs #8 e #9 não foram recriadas como PRs merged no destino; este arquivo mantém a proveniência e o conteúdo histórico sem simular merges que não aconteceram neste repositório.
