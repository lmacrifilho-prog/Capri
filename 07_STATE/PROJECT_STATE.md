# Estado persistente do projeto Capri

**Atualizado:** 2026-12-15  
**Fase:** P01 — Fundação concluída; próximo gate é P02.  
**Missão concluída na branch:** M0005 — DONE (6/6 critérios PASS).  
**Próxima missão selecionada:** M0006 — READY; ainda não iniciada.  
**Main:** `002bf160344361b6191f7e3f6bceed31eaa69f8c` (M0004; M0005 aguarda integração).  
**Branch M0005:** `mission/M0005-gpui-app-foundation`  
**Commit de código validado:** `5bf991109b0abbda68b44321b3e34ec3edae282b`  
**PR #9:** OPEN, DRAFT, merge pendente de aprovação humana.

## Estado das missões

- M0001 DONE — 6/6.
- M0002 DONE — 7/7.
- M0003 DONE — 7/7 documental.
- M0004 DONE — PR #8 integrada.
- **M0005 DONE — 6/6 PASS; encerramento técnico/documental registrado na branch da missão.**
- **M0006 READY — dependência M0005 satisfeita por evidência; não iniciada.**
- M0007 READY — dependências M0005 e M0003 satisfeitas; não selecionada enquanto M0006 for a próxima na ordem.
- M0008–M0019 BLOCKED pelas dependências restantes.

## Estado técnico

| Área | Estado |
|---|---|
| Workspace | Quatro crates: Domain, Application, Infrastructure e Desktop |
| Domain/Application | Identidade e runtime bootstrap puros; testes aprovados |
| Infrastructure | Fronteira independente, sem I/O antecipado |
| Desktop | Entry point, root view, TestApp e janela nativa GPUI |
| GPUI | 0.3.0 pareado; Cargo.lock v4 |
| CI final | #56 PR SUCCESS nos dois jobs; #55 push SUCCESS no job Windows x64 |
| Interface | PNG da janela real versionado em `07_STATE/EVIDENCE/M0005/` e inspecionado |
| Lifecycle | HWND, PrintWindow, WM_CLOSE e ExitCode 0 comprovados no Windows 11 runner |
| Funcionalidades futuras | Providers, conversa, tools, Skills, agentes, Browser/MCP, Computer Use e storage fora da M0005 |

## Integração e controle

O estado DONE de M0005 corresponde à conclusão dos critérios e dos entregáveis na branch da missão. A PR #9 permanece OPEN/DRAFT e a main ainda aponta para o commit de M0004. Não fazer merge nem retirar o estado Draft sem aprovação humana explícita.

M0006 está READY no quadro, mas sua execução/branch só deve começar após a integração aprovada da PR #9 à main e a confirmação de que a base de trabalho contém o commit de M0005. Executar uma missão por vez.

## Limites

Windows 11 Enterprise ARM64 com binário x64 emulado não é hardware x64 nativo. Windows 10 22H2 não foi testado nesta validação. Não declarar essas matrizes compatíveis com base nesta evidência. Working tree local original permanece NOT_VERIFIED. GPUI 0.3.0 é pré-1.0.

## Histórico

2026-12-15 — Run #56 SUCCESS no commit de código `5bf9911`: Windows x64 MSVC e Windows 11 ARM64; captura visual correta, PNG inspecionado, WM_CLOSE/ExitCode 0; M0005 encerrada 6/6 PASS na branch. PR #9 segue aberta em Draft aguardando aprovação de integração.
