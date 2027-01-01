# M0013 — implementação inicial do adapter UI Automation

**Data:** 2027-01-01 (America/Sao_Paulo)  
**Repositório:** `lmacrifilho-prog/Capri`  
**Branch:** `mission/M0013-computer-use-observe`  
**HEAD de implementação submetido à CI:** `5817b86f9708c60992fd9cca0097b8639ccbdec7`  
**Estado:** implementação inicial integrada à branch; validação Windows ainda pendente; nenhum AC M0013 promovido.

## 1. Superfície implementada

Foi criado `crates/capri-infrastructure/src/windows_uia_observation.rs`, exportado somente em builds Windows. A composition root Windows instancia `WindowsUiaObservationAdapter` por meio de `ApplicationRuntime::with_desktop_observation_port`.

A composição é inerte: construir o adapter não enumera janelas, não inicializa COM e não lê a tela. A operação só ocorre quando o serviço de observação recebe uma chamada explícita.

O adapter implementa somente as três operações existentes no port read-only:

- `list_windows`: enumera os filhos imediatos da raiz UIA, filtra `ControlType::Window` e retorna snapshots sanitizados.
- `inspect_window`: exige ID emitido por uma listagem anterior, reenumera as janelas e revalida HWND, PID, Runtime ID e classe antes de inspecionar a árvore.
- `capture_window`: retorna `CaptureUnavailable` até existir a implementação WGC; não usa captura GDI, desktop inteiro ou fallback aproximado.

## 2. Inicialização COM e propriedade de interfaces

- Usa `windows_core::init_mta()` uma única vez via `OnceLock`, e depois `UIAutomation::new_direct()`. Não usa `UIAutomation::new()`.
- UIAutomation, UIElement e UITreeWalker são criados e descartados dentro da chamada do port, executada pelo worker bounded da camada Application. Nenhuma interface COM ou HWND atravessa o limite do port.
- O registro de alvos guarda somente valores escalares (HWND, PID, Runtime ID e classe); ele não mantém referências COM nem conteúdo de tela.
- A API de fim de sequência é verificada pelo ponteiro de interface nulo. A enumeração usa `get_first_child` e `get_next_sibling`, propagando erros do provider. Não usa `UITreeWalker::get_children()`, cujo helper converte qualquer falha de irmão em encerramento silencioso da sequência.

## 3. Identidade e stale target

- Cada listagem invalida o registry anterior.
- Cada target recebe ID SHA-256 efêmero contendo geração da listagem e fingerprint da janela (HWND, PID, Runtime ID e classe).
- A inspeção nunca confia no ID como prova suficiente: resolve-o no registry atual e reenumera a raiz UIA para encontrar exatamente o mesmo fingerprint.
- Janela ausente, identidade alterada ou ID expirado retorna erro explícito; não existe fallback para outra janela.

## 4. Limites e minimização

- No máximo 128 elementos imediatos de desktop por listagem.
- No máximo 1.024 nós na árvore e profundidade máxima 16.
- Labels limitados a 160 caracteres e caracteres de controle removidos.
- Campos marcados como password não recebem leitura da propriedade Name.
- Não consulta ValuePattern, TextPattern, clipboard ou conteúdo de documento de forma explícita.
- Retângulos são convertidos com aritmética verificada e limitados a 32.768 pixels por dimensão e 16 megapixels.
- Deadline verificado entre chamadas nativas. Um COM call que bloqueie além do timeout não pode ser interrompido à força; o worker Application mantém sua vaga até a chamada realmente terminar, impedindo fan-out.
- Não há screenshot, OCR, arquivo temporário, telemetria de conteúdo ou persistência da observação.

## 5. Dependências e limitação upstream

Dependências Windows fixadas no Infrastructure:

- `uiautomation = 0.26.0`, licença Apache-2.0, com `default-features = false`.
- `windows-core = 0.101.0`, para inicialização MTA e checagem segura da interface.
- O único feature UIA ativado é `input`, porque a revisão upstream 0.26.0 ainda importa `crate::inputs::MouseButton` incondicionalmente em `core.rs`, mesmo com o feature desativado.

Esse último ponto é um residual de supply surface: o módulo de input é compilado dentro da dependência, mas Capri não reexporta `uiautomation`, não usa seu módulo `inputs` e não expõe ações no `DesktopObservationPort`. Não foram habilitados `control`, `pattern`, `clipboard`, `process`, `dialog`, `event`, `screenshot` ou `log`. Antes de fechar AC-05/06, a fronteira deve ser revisada por inspeção do binário/grafo e teste de arquitetura; não inferir inacessibilidade apenas da intenção do adapter.

## 6. Testes adicionados

O módulo contém testes para:
- remoção de caracteres de controle e limite de 160 caracteres;
- conversão inclusiva de retângulo com coordenadas negativas;
- IDs SHA-256 hexadecimais opacos e diferentes por geração.

Esses testes verificam auxiliares puros; não comprovam enumeração UIA real, target revalidation num desktop ativo, ausência de input em runtime ou comportamento WGC/OCR.

## 7. Validação CI

- A execução anterior `53154647865`, no HEAD `a84e2224628279e60800710c8e5ff3de359ccb2f`, falhou somente em `cargo fmt --check`; não chegou à compilação/clippy do adapter.
- A formatação foi aplicada conforme o diff do runner.
- Nova execução: [CI #53154811675](https://github.com/lmacrifilho-prog/Capri/actions/runs/53154811675), commit `5817b86f9708c60992fd9cca0097b8639ccbdec7`. No registro desta evidência, a execução ainda está pendente/em fila; não há conclusão de compilação, Clippy, workspace tests, Release ou RustSec/SBOM para este HEAD.
- O job de desktop Windows 11 é ignorado em eventos `push`; esta execução não é prova de validação visual/GUI nem de target real.

## 8. Próximos gates obrigatórios

1. Fechar CI #53154811675; corrigir compile/Clippy/tests/lockfile sem afrouxar gates.
2. Executar prova Windows com uma janela controlada: listagem, ID efêmero, inspeção, alteração/fechamento da janela e rejeição StaleTarget; verificar que nenhum input foi enviado.
3. Fazer review da feature `input` residual e provar que os APIs de mutação não atravessam o boundary do adapter/port.
4. Implementar WGC por HWND validado, uma frame sob demanda, cursor OFF, border ON e limites de bytes/pixels.
5. Implementar OCR local somente após lacuna UIA reproduzível, em região explicitamente solicitada, com bounding boxes/confiança, assets locais hash-pinned, egress zero e sem retenção.
6. Validar os seis ACs individualmente. Todos permanecem `NOT_VERIFIED` até evidência específica. M0013 não está DONE.

## 9. Fontes upstream consultadas

- https://docs.rs/windows-core/0.101.0/windows_core/fn.init_mta.html
- https://docs.rs/uiautomation/0.26.0/uiautomation/core/struct.UIAutomation.html
- https://docs.rs/uiautomation/0.26.0/uiautomation/core/struct.UITreeWalker.html
- https://docs.rs/crate/uiautomation/0.26.0/source/src/core.rs
- https://docs.rs/crate/uiautomation/0.26.0/source/Cargo.toml.orig
