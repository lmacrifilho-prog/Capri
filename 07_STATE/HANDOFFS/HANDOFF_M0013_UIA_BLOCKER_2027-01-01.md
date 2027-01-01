# Handoff M0013 — UIA upstream bloqueado / baseline restaurado

**Data:** 2027-01-01 (America/Sao_Paulo)  
**Repositório:** https://github.com/lmacrifilho-prog/Capri  
**Branch:** `mission/M0013-computer-use-read-only-independent-base`  
**Snapshot de código restaurado:** `6475fe5021972446b05c72ed499b34151320e284`  
**HEAD anterior ao rollback:** `53696749f0df8795c10cbcc8a985156a74d6631c`  
**PR #37:** aberta, Draft, não mesclada. **Main:** `4940282a88f95b113654cf379df26d96cdd484f2`.

## Estado da validação

- CI #1963 sobre o snapshot de código `7e34af00...`: SUCCESS 2/2 (Windows x64 + Windows 11 ARM64); 305 testes de workspace, smoke real Ollama e GUI Desktop. Evidência: `07_STATE/EVIDENCE/M0013/CI-RUN-1963-PR37-2027-01-01.md`.
- Experimento UIA #1976 push e #1977 PR no commit `53696749f0df8795c10cbcc8a985156a74d6631c`: FAILURE por E0432 no upstream `uiautomation 0.26.0`, import incondicional `crate::inputs::MouseButton` com feature `input` desativada.
- O lockfile parseia e `cargo tree --workspace --locked` passou; a falha ocorreu em Clippy ao compilar o pacote upstream. Não houve execução dos testes do workspace, build release ou screenshot Windows 11 nesta tentativa.
- Não habilitar `input`: isso habilitaria as capacidades de teclado/mouse que M0013 proíbe. A dependência upstream também expõe métodos de foco e contexto mutáveis mesmo com input desligado.
- Os três arquivos experimentais (`Cargo.lock`, `crates/capri-infrastructure/Cargo.toml`, `crates/capri-infrastructure/src/windows_computer_use.rs`) foram restaurados às versões do snapshot validado #1963. A evidência do defeito está em `07_STATE/EVIDENCE/M0013/UIA-UPSTREAM-COMPATIBILITY-BLOCKER-2027-01-01.md`.

## Estado técnico restaurado

- Domain/Application: contratos bounded read-only, IDs efêmeros, limites, deadlines/cancelamento, validação de snapshots.
- Infrastructure Windows: worker COM MTA, queue bounded, HWND privado ao worker, enumeração e revalidação HWND/PID/TID/process-start.
- `inspect_window` e `capture_window` continuam `Unsupported`.
- Sem UIA real, WGC, OCR e composição GPUI do observer.
- M0013: `IN_PROGRESS`, 0/6 PASS, 6/6 NOT_VERIFIED.

## Próxima etapa

1. Pesquisar wrapper UIA alternativo ou wrapper mínimo local com API exclusivamente getter/tree.
2. Bloquear compile-time as APIs de foco/ações/context menu e remover dependências/exports de input; validar grafo e licença.
3. Para árvore: distinguir fim de lista normal de provider failure/stale; nunca aceitar árvore parcial; limitar materialização antes da alocação Rust.
4. Manter COM e qualquer unsafe encapsulados fora dos crates Capri com API segura revisada; não enfraquecer `forbid(unsafe_code)` nos crates Capri.
5. Só então implementar UIA no worker MTA e adicionar testes Windows para tree partial, stale, denial, timeout, cancel, hard limit e ausência de input/egress.
6. Captura WGC é incremento separado; não avançar até a UIA ser compilável e testada.
7. Manter PR #37 Draft e não mesclar. Executar CI x64 + Windows 11 para o próximo HEAD.

## Restrições

- Repositório exclusivo `lmacrifilho-prog/Capri`; nunca usar `macrifilho13-netizen/Capri`.
- Sem merge/release/alteração de main ou Ready sem autorização humana.
- Não reabrir M0012 (DEC-022).
- Sem foco, mouse/teclado, click, SendInput, PostMessage de ação, Invoke, Select, SetValue, scripts arbitrários ou bypass de Policy Engine no modo OBSERVE.
