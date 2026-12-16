# Contexto atual da Capri — M0004 em revisão

**Atualizado em:** 2026-12-15 (America/Sao_Paulo)  
**Playbook:** 2.1.0  
**Tipo de transferência:** MISSION_INCOMPLETE / IN_REVIEW  
**Missão ativa:** M0004 — Ambiente Windows reproduzível  
**Estado da M0004:** IN_REVIEW — AC-M0004-01..06: 6/6 PASS; PR #8 OPEN, não mesclada; CI corrigida e revalidada  
**Última missão concluída:** M0003 — DONE; PR #7 sincronizou seu closeout  
**HEAD verificado de main:** 3eab8a08f6e625ab51f4b0dee51218b7e3ca8ccc  
**Branch ativa:** mission/M0004-windows-reproducible
**PR #8:** https://github.com/macrifilho13-netizen/Capri/pull/8 (OPEN, merge não autorizado)  
**CI da correção:** run #13 (push) SUCCESS — https://github.com/macrifilho13-netizen/Capri/actions/runs/49460731497; run #14 (pull_request) SUCCESS — https://github.com/macrifilho13-netizen/Capri/actions/runs/49460739153, no commit corretivo `2d0c8b56d616d8cd3cfdad950dca1e1716416211`. **Sincronização de estado:** run #15 (push) SUCCESS — https://github.com/macrifilho13-netizen/Capri/actions/runs/49460822656; run #16 (pull_request) SUCCESS — https://github.com/macrifilho13-netizen/Capri/actions/runs/49460831586.  
**Implementação funcional confirmada:** 0,0%; M0004 cria infraestrutura de build e smoke crate, não a aplicação Capri.

## 1. Estado das missões

- M0001: DONE, 6/6 PASS.
- M0002: DONE, 7/7 PASS.
- M0003: DONE, 7/7 PASS documental; PR #6 integrada, closeout sincronizado pela PR #7.
- M0004: IN_REVIEW; 6/6 AC PASS, inclusive AC-M0004-04; instalação explícita do Rust foi confirmada nos logs push e pull_request; PR #8 não mesclada.
- M0005: BLOCKED até M0004 DONE/merge. Depois ficará READY, mas não iniciar sem autorização explícita.
- M0006–M0019: BLOCKED pelas dependências da DAG.

## 2. Entrega técnica da M0004

- Rust/Cargo: 1.100.1.
- Target: x86_64-pc-windows-msvc.
- MSVC x64 toolset validado: 14.44.35207.
- Windows SDK validado: 10.0.26100.0.
- Visual Studio local installation pin documented: Build Tools 17.14.46; runner CI observed Visual Studio Enterprise 17.14.37906.3.
- GPUI: gpui = "=0.3.0" e gpui_platform = "=0.3.0", obrigatoriamente pareados.
- SQLite: rusqlite 0.44.0 com bundled; libsqlite3-sys 0.41.0 / SQLite 3.55.0.
- Arquivos de referência: BUILD_ENVIRONMENT_WINDOWS.md, rust-toolchain.toml, scripts/dev/validate-windows.ps1, .github/workflows/windows-ci.yml.
- Smoke crate isolado em tooling/toolchain-smoke; nenhuma janela GPUI nem componente de produto foi implementado.

## 3. Validação CI confirmada

Runner: Windows Server 2022 Datacenter, build 20348, AMD64, imagem windows-2022 / 20261207.389.1.

Run #5 passou:
- cargo fmt --all -- --check;
- cargo clippy --locked --all-targets -- -D warnings;
- cargo test --locked --target x86_64-pc-windows-msvc (1 passed);
- cargo build --release --locked --target x86_64-pc-windows-msvc;
- cargo run --release --locked --target x86_64-pc-windows-msvc.
Saída de execução: "Capri Windows toolchain smoke: windows x86_64 0.1.0".

Runs #1–#4 foram falhas de iteração corrigidas; run #5 é a evidência final aprovada. Não ocultar os quatro primeiros resultados no histórico.

## 4. Evidências e limitações

07_STATE/EVIDENCE/M0004 contém AC-M0004-01.md até AC-M0004-06.md, todos PASS.

O runner CI é Windows Server 2022, não Windows 10 22H2 nem Windows 11 desktop. A edição/build e toolchain da estação local original permanecem NOT_VERIFIED. O smoke crate não compila o GPUI real nem prova uma janela; o build do workspace de aplicação, dependências transitivas e lockfile de produção pertencem à M0005. GPUI pré-1.0 não garante MSRV; o par 0.3.0 deve ser testado no workspace real.

Windows 10 22H2 Home/Pro/Enterprise/Education terminou suporte regular em 14/10/2025. LTSC/IoT LTSC e ESU permanecem condições distintas; não confundir compatibilidade técnica com suporte de segurança.

## 5. Riscos e decisões herdados

- ADR-CAPRI-012: rusqlite 0.44.0 e bundled SQLite 3.55.0 selecionados; lockfile real do app permanece para M0005/M0008.
- ADR-CAPRI-014: gpui/gpui_platform 0.3.0 pareados; compile/runtime gate M0005.
- ADR-CAPRI-013: CREDENTIALW.Persist permanece OPEN, não alterado pela M0004.
- ADR-CAPRI-016: PROPOSED; criptografia adicional, retenção e backup continuam a aguardar decisão do responsável de produto.
- Windows 10 22H2 desktop, Windows 11 desktop, UIA/COM e runtime do aplicativo continuam não testados.
- Working tree local original permanece NOT_VERIFIED.

## 6. Próxima ação segura

Continuar o closeout da M0004 na PR #8: verificar as duas threads da revisão, confirmar a consistência final dos seis critérios e solicitar autorização específica antes de qualquer merge. Não iniciar M0005 automaticamente; mesmo após o merge, ela exige comando explícito do usuário.
