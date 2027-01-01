# Evidência M0013 — incompatibilidade do wrapper UIA upstream 0.26.0

**Data:** 2027-01-01 (America/Sao_Paulo)  
**Repositório:** https://github.com/lmacrifilho-prog/Capri  
**Branch:** `mission/M0013-computer-use-read-only-independent-base`  
**Snapshot funcional restaurado:** `6475fe5021972446b05c72ed499b34151320e284`  
**HEAD antes da restauração:** `53696749f0df8795c10cbcc8a985156a74d6631c`  
**PR:** https://github.com/lmacrifilho-prog/Capri/pull/37 (aberta, Draft, não mesclada)

## 1. Experimento e resultado

Foi experimentada a dependência `uiautomation = "=0.26.0"` com `default-features = false`, para evitar habilitar as features padrão `input` e `control`.

A resolução do lockfile e a árvore de dependências passaram após a correção dos cabeçalhos TOML duplicados. As verificações arquiteturais também passaram:
- árvore de dependências Domain/Application/Infrastructure;
- GPUI e Application confinados à composição Desktop;
- view sem imports Domain/Infrastructure e sem I/O/rede/processos;
- todos os crates Capri com `#![forbid(unsafe_code)]`.

A compilação Clippy falhou dentro do próprio crate upstream `uiautomation 0.26.0`:
- `error[E0432]: unresolved import crate::inputs`;
- fonte apontada: `uiautomation-0.26.0/src/core.rs:37`;
- o código importa `crate::inputs::MouseButton` incondicionalmente;
- a declaração `pub mod inputs` em `lib.rs` é condicionada à feature `input`.

A mesma estrutura de import foi observada nas versões upstream 0.25.2 e 0.25.3. Ativar `input` contornaria este erro de compilação, mas ampliaria as capacidades do wrapper para teclado/mouse e não é uma correção aprovada para M0013 OBSERVE. Portanto, a feature não foi ativada.

## 2. Execuções que demonstram a falha

### Push #1976
- Run: https://github.com/lmacrifilho-prog/Capri/actions/runs/53216494012
- Run ID: `53216494012`; commit `53696749f0df8795c10cbcc8a985156a74d6631c`.
- Resultado: `completed / failure`.
- Cargo aceitou o lockfile, resolveu `uiautomation 0.26.0`, passou por `cargo tree --workspace --locked` e pelas verificações arquiteturais.
- Clippy falhou ao compilar o crate upstream com E0432. Testes workspace e build Release não foram executados.

### Pull Request #1977
- Run: https://github.com/lmacrifilho-prog/Capri/actions/runs/53216497956
- Run ID: `53216497956`; commit `53696749f0df8795c10cbcc8a985156a74d6631c`.
- Resultado: `completed / failure`.
- O mesmo E0432 ocorreu em Windows x64 e Windows 11 ARM64.
- No Windows 11, a captura da janela foi ignorada porque o build/test falhou; o upload de screenshot falhou secundariamente por ausência dos arquivos esperados. Não há artefato GUI desta tentativa.

## 3. Decisão de segurança

- Não ativar `input` apenas para contornar o defeito upstream.
- Não tratar a feature-gating da dependência como prova de superfície somente de leitura: `UIElement` também expõe `set_focus()` e `show_context_menu()`, independentemente da feature `input`.
- Não expor tipos UIA/COM na Application ou Desktop.
- Não alterar Policy Engine, `forbid(unsafe_code)`, deny-by-default ou limites de observação.
- O experimento UIA foi retirado e os arquivos de código/manifesto/lockfile foram restaurados ao snapshot que passou na CI #1963.

## 4. Estado após restauração

- Código restaurado: adapter enumera/revalida janelas no worker COM MTA; `inspect_window` e `capture_window` continuam `Unsupported`.
- Nenhuma dependência UIA/WGC foi adicionada à árvore funcional.
- M0013 continua `IN_PROGRESS`: 0/6 AC PASS; 6/6 NOT_VERIFIED.
- PR #37 continua Draft/open/unmerged.
- `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`.

## 5. Próximo passo seguro

1. Não reutilizar `uiautomation 0.26.0` upstream sem um patch/fork que resolva o import incondicional e compile com input/action APIs ausentes.
2. Auditar qualquer wrapper alternativo quanto a APIs mutáveis (focus, action patterns, Invoke, Select, SetValue), chamadas internas de input, árvore parcial e dependências transitivas.
3. Alternativamente, avaliar um wrapper mínimo read-only isolado que use Windows UI Automation e mantenha toda a camada COM/unsafe fora dos crates Capri; qualquer wrapper deve ter revisão explícita, licença preservada e testes de API.
4. Antes de retomar código UIA, demonstrar que o build compila sem habilitar features de entrada e que somente getters e operações de árvore são expostos.
5. Manter `inspect_window`/`capture_window` explicitamente Unsupported até a implementação real e sua validação Windows estarem concluídas.
