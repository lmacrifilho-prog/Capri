# HANDOFF — M0013 em execução / adapter Windows parcial — 2027-01-01

**Tipo:** MISSION_INCOMPLETE  
**Repo:** https://github.com/lmacrifilho-prog/Capri  
**Branch ativa:** `mission/M0013-computer-use-read-only-independent-base`  
**HEAD de código inspecionado:** `088af664af0162c779b98f5b041696924f798e24`  
**Base:** `mission/M0009-controlled-tool-execution` (`5284c50a5e525fe2db7d963769384f17390ed964`)  
**Main:** `4940282a88f95b113654cf379df26d96cdd484f2` — não alterada.  
**Working tree local:** NOT_VERIFIED; ações realizadas via integração GitHub.

## Estado confirmado

- Repositório oficial é exclusivamente `lmacrifilho-prog/Capri`; não usar outro owner/repo.
- Missão ativa: M0013 — Computer Use, inspeção somente leitura; IN_PROGRESS.
- M0003, M0004 e M0009 são dependências DONE por evidência. M0012 não é dependência.
- M0012 está DONE somente no slice FR-014-MCP (7/7 AC PASS) por DEC-022; nunca reabrir. FR-014-BROWSER continua Must em M0017A e fail-closed. R5/licenças e R2/R8/DNS continuam em M0017 sem aceite.
- PRs verificadas: #32 (M0012, Draft/open/unmerged), #34 (CR-0002, open/unmerged), #35 (CR-0003, open/unmerged). Não foi encontrada PR de M0013.
- A `main` segue em `4940282a88f95b113654cf379df26d96cdd484f2` (merge M0007 em 2026-12-18). Não editar nem mergear main.

## Código no HEAD `088af664af0162c779b98f5b041696924f798e24`

- Domain e Application definem contratos/snapshots e port com operações somente observacionais.
- Infrastructure contém `windows_computer_use.rs`: worker Windows MTA; enumeração limitada de janelas visíveis; IDs opacos; HWND privado no worker; revalidação HWND/PID/TID/process start; timeout/deadline e falha fechada.
- `inspect_window` e `capture_window` continuam `Unsupported`. Não existe ainda UIA real, árvore de acessibilidade, Windows Graphics Capture, OCR ou composition root GPUI para o adapter.
- `winsafe 0.0.29` está pinado; metadata upstream informa MIT. Ver evidência `07_STATE/EVIDENCE/M0013/WINDOWS-OBSERVER-ADAPTER-REVIEW-2027-01-01.md`.
- Sem API de clique/tecla/Invoke/Select/SetValue no port. `unsafe_code` proibido.

## CI

- Run #1956 / `53209345943` sobre o HEAD exato `088af664af0162c779b98f5b041696924f798e24`: Windows x64 MSVC / Rust 1.100.1 em andamento na última consulta. URL: https://github.com/lmacrifilho-prog/Capri/actions/runs/53209345943
- Windows 11 GUI ficou skipped no evento push. O workflow só executa esse job em pull_request.
- Run anterior #1809 / `52887567191` foi cancelado; não declarar PASS.
- Nenhum teste local foi executado por esta sessão. A sessão inspecionou o código e o status remoto.
- M0013: 0/6 AC PASS; 6/6 NOT_VERIFIED.

## Primeiro passo na retomada

1. Atualizar status do run #1956, conferir que HEAD ainda é `088af664af0162c779b98f5b041696924f798e24` e baixar logs do job x64.
2. Se x64 SUCCESS no HEAD atual, criar uma **Draft PR** de `mission/M0013-computer-use-read-only-independent-base` para `mission/M0009-controlled-tool-execution` para executar Windows 11 GUI; não converter para Ready e não mergear.
3. Se x64 falhar, inspecionar logs e corrigir apenas a falha concreta; não remover gates.
4. Inspecionar o diff completo e continuar implementação UIA/captura apenas dentro de M0013, preservando Rust + GPUI e o modo estritamente read-only.
5. Atualizar ACs somente com evidência direta por critério.

## Guardrails

- Não reabrir M0012; não fazer qualquer trabalho Browser sob M0013.
- Não adicionar APIs de mutação ao OBSERVE.
- Sem merge, release, publicação, mudança de main, force-push ou alteração de permissões.
- Não declarar CI, testes, build ou critérios PASS sem resultado observável.
