# M0004 — Ambiente Windows reproduzível

**Fase:** P01  
**Ordem:** 03  
**Estado:** `IN_REVIEW` — 6/6 critérios PASS; PR aguardando revisão/integração.  
**Dependências:** M0003  
**Peso inicial:** 1 unidade no roadmap documental.
**Branch de execução:** `mission/M0004-windows-reproducible`.
**HEAD de referência antes da correção desta revisão:** `9ce4f1c9fb6d4a1cc0a1732f6a2864205c8a47a3`; o HEAD corrente é sempre o exibido na PR #8.
**Commit de código validado no run #5:** `7edcff6cd23c9ba35a4780f68ce345c8dd2f02bf`.
**PR:** https://github.com/macrifilho13-netizen/Capri/pull/8 (OPEN, não mesclada).

## 1. Objetivo

Criar documentação e configuração do ambiente de desenvolvimento/build Windows de forma reproduzível.

## 2. Resultado esperado

Toolchain fixada, setup limpo, instruções PowerShell, CI base e relatório de validação Windows.

## 3. Por que esta missão existe

Esta missão transforma uma parte do roadmap em resultado verificável. Ela não autoriza executar trabalho de missões futuras. O foco é produzir a menor entrega completa que satisfaça os requisitos associados, mantenha a arquitetura e reduza os riscos descritos.

## 4. Entradas obrigatórias

- `AI_RULES.md` e `AGENTS.md`.
- `01_GOVERNANCE/OPERATING_CONTRACT.md`, `DEFINITION_OF_DONE.md`, `SECURITY_RULES.md`, `HUMAN_APPROVALS.md`.
- `02_PRODUCT/PRODUCT_VISION.md`, `V1_SCOPE.md`, `REQUIREMENTS.md`, `ACCEPTANCE_TRACEABILITY.md`.
- `03_ARCHITECTURE/ARCHITECTURE_PRINCIPLES.md` e documentos do domínio correspondente.
- `04_ROADMAP/ROADMAP.md` e `PHASE_GATES.md`.
- `07_STATE/PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md`.
- Entregáveis/evidências de todas as dependências: M0003.

## 5. Tarefas detalhadas

1. Confirmar arquitetura CPU, edição/build Windows e ferramentas realmente instaladas.
2. Fixar Rust toolchain, target MSVC, linker, Windows SDK e dependências de build.
3. Fixar GPUI em tag/revisão específica e verificar breaking changes upstream.
4. Documentar setup limpo usando PowerShell com pré-requisitos e recuperação.
5. Definir pastas/cache/artefatos ignorados e configuração segura de variáveis.
6. Criar/ajustar CI mínima para format, lint, test e build, conforme repo existente.
7. Executar setup do zero ou ambiente equivalente limpo e registrar limitações.

### Resultado da execução das tarefas

1. **Ambiente identificado:** GitHub Actions `windows-2022`, Windows Server 2022 Datacenter build 20348, AMD64, imagem `20261207.389.1`. Ferramentas observadas: Visual Studio Enterprise 17.14.37906.3, MSVC 14.44.35207, SDK 10.0.26100.0, Rust/Cargo 1.100.1. A estação local do usuário permanece NOT_VERIFIED.
2. **Toolchain e dependências:** Rust 1.100.1, target `x86_64-pc-windows-msvc`, MSVC 14.44.35207, SDK 10.0.26100.0; GPUI e gpui_platform 0.3.0 pareados; rusqlite 0.44.0 bundled, libsqlite3-sys 0.41.0 e SQLite 3.55.0. Pins e fontes registrados em `BUILD_ENVIRONMENT_WINDOWS.md`, ADR-CAPRI-012 e ADR-CAPRI-014.
3. **GPUI upstream:** fixados os crates publicados `gpui = "=0.3.0"` e `gpui_platform = "=0.3.0"` na mesma versão; a documentação upstream informa projeto pré-1.0 e sem garantia de MSRV. O build real do par no workspace da Capri permanece gate M0005.
4. **Setup PowerShell:** instruções de instalação limpa e recuperação documentadas. `scripts/dev/validate-windows.ps1` executado com sucesso em runner efêmero identificado; instalação local do Visual Studio via bootstrapper ficou documentada, mas não foi executada pelo CI.
5. **Secrets/outputs:** `.gitignore` protege `.env*`, `.secrets`, chaves/certificados privados, bancos locais, caches e outputs; script testa padrões e inspeciona `git ls-files`.
6. **CI:** workflow mínimo no runner `windows-2022`, checkout fixado por SHA, permissões `contents: read`, instalação explícita de `rustfmt`/`clippy` e execução do mesmo validador PowerShell.
7. **Ambiente equivalente limpo:** run #5 executou formato, Clippy, teste, build release e execução do smoke binary com sucesso. O runner é efêmero e provisionado pela GitHub; não substitui a instalação/teste da estação local nem runtime desktop Windows 10/11.

## 6. Limites e não objetivos

- Não implementar escopo pertencente a outra missão.
- Não alterar baseline, arquitetura, permissões ou dependências críticas sem registrar decisão/CR.
- Não presumir que API, versão ou serviço funciona sem verificar fonte oficial e testar.
- Não descartar alteração preexistente do usuário.
- Não transformar protótipo, mock ou stub em alegação de funcionalidade pronta.
- Operações externas, destrutivas, privilegiadas, push, merge e publicação seguem `HUMAN_APPROVALS.md`.
- Se o estado real contradisser o plano, documentar a divergência e solicitar decisão apenas se irreversível/material.

## 7. Entregáveis

- Artefato funcional/documental correspondente ao resultado esperado.
- Testes e validações criados/ajustados dentro do escopo.
- Documentação técnica e de uso pertinente.
- Evidência por critério em `07_STATE/EVIDENCE/` ou local rastreável no repo.
- Relatório de execução atualizado neste arquivo.
- Atualização do estado, board, riscos, backlog e próximo prompt.

## 8. Critérios de aceitação

- [x] **AC-M0004-01:** Toolchain e dependências têm versões exatas e fonte oficial.
  - Evidência: `07_STATE/EVIDENCE/M0004/AC-M0004-01.md`.
  - Estado final: `PASS`.
- [x] **AC-M0004-02:** Instruções PowerShell foram executadas em ambiente identificado.
  - Evidência: `07_STATE/EVIDENCE/M0004/AC-M0004-02.md`.
  - Estado final: `PASS`.
- [x] **AC-M0004-03:** Build mínimo passa sem depender de configuração escondida.
  - Evidência: `07_STATE/EVIDENCE/M0004/AC-M0004-03.md`.
  - Estado final: `PASS`.
- [x] **AC-M0004-04:** CI reproduz as verificações locais acordadas.
  - Evidência: `07_STATE/EVIDENCE/M0004/AC-M0004-04.md`.
  - Estado final: `PASS`.
- [x] **AC-M0004-05:** Secrets e caches não entram no Git.
  - Evidência: `07_STATE/EVIDENCE/M0004/AC-M0004-05.md`.
  - Estado final: `PASS`.
- [x] **AC-M0004-06:** Matriz Windows 10 22H2/Windows 11 e lifecycle warning estão documentados.
  - Evidência: `07_STATE/EVIDENCE/M0004/AC-M0004-06.md`.
  - Estado final: `PASS`.

## 9. Plano de validação

- Validar cada entregável contra critério associado.
- Executar testes pertinentes em ambiente identificado; não substituir teste real por afirmação.
- Cobrir fluxo positivo, negativo, limites, timeout/cancelamento e regressão quando aplicável.
- Registrar comandos exatos, exit code e resumo de saída; sanitizar dados.
- Se o recurso depender de serviço/credencial indisponível, registrar `NOT_VERIFIED` e impacto.

## 10. Riscos e bloqueios específicos

| ID | Risco | Impacto | Mitigação/evidência | Estado |
|---|---|---|---|---|
| M0004-R1 | A estação local pode divergir do runner CI | Equivalência de toolchain local ainda não demonstrada | Validar o script na estação Windows local antes de afirmar equivalência; manter hardware/OS local NOT_VERIFIED | OPEN — fora do acesso GitHub |
| M0004-R2 | Evidência incompleta da baseline e do build mínimo | Falsa conclusão de ambiente reproduzível | AC-M0004-01..06 têm evidências; GitHub Actions run #5 executou format, Clippy, test, build e run | CLOSED — 6/6 AC PASS |

## 11. Relatório de execução

- **Data/ambiente:** 2026-12-15; GitHub Actions `windows-2022`, Windows Server 2022 Datacenter build 20348, AMD64, imagem `20261207.389.1`.
- **Repo/branch/referência:** `macrifilho13-netizen/Capri`; `mission/M0004-windows-reproducible`; HEAD pré-correção revisado `9ce4f1c9fb6d4a1cc0a1732f6a2864205c8a47a3`. O smoke baseline foi validado no run #5 em `7edcff6cd23c9ba35a4780f68ce345c8dd2f02bf`; a correção da CI nesta revisão exige nova execução antes de AC-M0004-04 voltar a PASS.
- **Resumo:** baseline Windows documentada; smoke crate isolado; PowerShell, ignore rules e CI adicionados. Run #5 aprovou todas as verificações.
- **Arquivos/artefatos alterados:** `.gitignore`, `.gitattributes`, `rust-toolchain.toml`, `tooling/toolchain-smoke/{Cargo.toml,Cargo.lock,src/main.rs}`, `scripts/dev/validate-windows.ps1`, `.github/workflows/windows-ci.yml`, `BUILD_ENVIRONMENT_WINDOWS.md`, ADR-CAPRI-012/014, evidências AC-M0004-01..06 e registros de estado/handoff.
- **Validações executadas:** `cargo fmt --all -- --check` PASS; `cargo clippy --locked --all-targets -- -D warnings` PASS; `cargo test --locked --target x86_64-pc-windows-msvc` PASS (1 passed); `cargo build --release --locked --target x86_64-pc-windows-msvc` PASS; `cargo run --release --locked --target x86_64-pc-windows-msvc` PASS.
- **Evidência CI push:** run #5 `https://github.com/macrifilho13-netizen/Capri/actions/runs/49457507559`, status `success`.
- **Evidência CI anterior à correção:** run #11 (push) `https://github.com/macrifilho13-netizen/Capri/actions/runs/49459457717` e run #12 (pull_request) `https://github.com/macrifilho13-netizen/Capri/actions/runs/49459465190`, ambos `success` no HEAD `9ce4f1c9fb6d4a1cc0a1732f6a2864205c8a47a3`. Essas execuções não validam a alteração de instalação explícita aplicada nesta revisão.
- **PR:** #8, aberta e não mesclada; merge depende de autorização específica.
- **Histórico de correção:** runs #1–#4 identificaram, respectivamente, pin MSVC ausente (14.52 substituído por 14.44 observado), componente rustfmt ausente, lint de asserção constante e formatação do const check. Cada causa foi corrigida; o run #5 passou.
- **Critérios aprovados:** 6/6, incluindo AC-M0004-04 após a revalidação push e pull_request.
- **Critérios reprovados:** 0.
- **Critérios não verificados:** 0 AC; permanece explicitamente NOT_VERIFIED a estação local do usuário e o runtime desktop Win10/Win11, que não são provas exigidas pelas AC documentais desta missão.
- **Riscos residuais:** GPUI real não compilada no workspace da aplicação; Windows 10 22H2/Windows 11 desktop não executados; estação local do usuário não identificada; lockfile completo do aplicativo depende da criação do workspace em M0005.
- **Decisões/CRs:** pins técnicos registrados em ADR-CAPRI-012/014; sem alteração da baseline de produto ou CR.
- **Estado final proposto:** `IN_REVIEW`; entregar via PR, sem merge até autorização humana.

## 12. Encerramento

Aplicar DoD. Só alterar estado para `DONE` após todos os AC obrigatórios estarem `PASS` ou `N/A_APPROVED`, entregáveis revisados e riscos críticos resolvidos/aceitos. Se houver critério em aberto, estado permanece `IN_PROGRESS`, `IN_REVIEW` ou `BLOCKED`. Atualizar `07_STATE/PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md`, `BACKLOG.md` e `DECISION_LOG.md` quando aplicável.

## 13. Prompt de execução

> ## Prompt autocontido para executar M0004

Você é o agente de desenvolvimento da Capri. Antes de atuar, leia `README.md`, `AGENTS.md`, `AI_RULES.md`, `QUICK_REFERENCE.md`, `01_GOVERNANCE/OPERATING_CONTRACT.md`, `01_GOVERNANCE/DEFINITION_OF_DONE.md`, `01_GOVERNANCE/SECURITY_RULES.md`, `01_GOVERNANCE/HUMAN_APPROVALS.md`, `01_GOVERNANCE/DECISION_LOG.md`, `02_PRODUCT/PRODUCT_VISION.md`, `02_PRODUCT/V1_SCOPE.md`, `02_PRODUCT/REQUIREMENTS.md`, `03_ARCHITECTURE/ARCHITECTURE_PRINCIPLES.md`, `04_ROADMAP/ROADMAP.md`, `07_STATE/PROJECT_STATE.md`, `07_STATE/MISSION_BOARD.md` e esta missão integralmente.

Confirme repo/branch/commit/working tree e que dependências (M0003) estão `DONE` com evidências. Execute exclusivamente **M0004 — Ambiente Windows reproduzível**. Objetivo: Criar documentação e configuração do ambiente de desenvolvimento/build Windows de forma reproduzível. Resultado esperado: Toolchain fixada, setup limpo, instruções PowerShell, CI base e relatório de validação Windows. Siga tarefas, limites e ACs. Não invente estado, APIs, comandos ou resultados. Faça mudanças incrementais e preserve trabalho existente. Para tecnologias mutáveis, consulte a documentação oficial da revisão realmente usada. Não faça merge/publicação/ação sensível sem aprovação humana. Ao terminar, valide cada AC, atualize estado/board/risco/backlog/decisões, preencha este relatório e escreva o próximo prompt em `09_PROMPTS/NEXT_SESSION_PROMPT.md`. Apresente resumo, evidências, testes e limitações. Se bloqueado, pare no limite seguro e registre o próximo passo específico.

## 14. Revisão corretiva da PR #8

A revisão técnica da PR #8 identificou que o workflow dependia de auto-instalação implícita de um toolchain Rust ausente, comportamento deprecado pelo rustup. O workflow foi ajustado para executar `rustup toolchain install 1.100.1 --profile minimal --component rustfmt --component clippy --target x86_64-pc-windows-msvc` antes do validador.

Também foi corrigida a instrução de recuperação de MSVC em `BUILD_ENVIRONMENT_WINDOWS.md`, que mencionava incorretamente `14.52.37029` apesar da baseline validada ser `14.44.35207`.

**Estado após revalidação:** correção commitada em `2d0c8b56d616d8cd3cfdad950dca1e1716416211`; runs #13 (push) e #14 (pull_request) concluíram `success`, com logs confirmando a instalação explícita. Runs #15/#16 também passaram na sincronização de registros. AC-M0004-04 voltou a PASS; M0004 permanece IN_REVIEW até revisão/merge autorizado. M0005 permanece bloqueada.
