# CR-0001 — Limite pré-alocação para WGC FramePool

- **Solicitante:** continuidade técnica da missão M0013.
- **Data:** 2027-01-02.
- **Estado:** PROPOSED — aguardando decisão humana.
- **Decisor/aprovador:** responsável de produto.
- **Branch da proposta:** `change/CR-0001-bounded-wgc-framepool`.
- **Base documental:** `mission/M0013-uia-read-only-inspection`, HEAD `948c5399d2d3add9b92cae9b7f4b55ab4a09bb9e`.
- **Implementação autorizada por esta CR:** nenhuma. Esta branch contém somente a proposta.

## 1. Problema e evidência

A missão M0013 implementa captura de um frame BGRA8 via `windows-capture = 2.1.0`. A Capri limita o frame recebido no callback e valida inicialmente o retângulo da janela. Porém, a versão upstream verifica `frame.ContentSize()` no evento de frame e chama `FramePool::Recreate` antes de executar `on_frame_arrived`. A verificação posterior da Capri não pode impedir uma nova alocação solicitada pela dependência.

Evidência técnica registrada em:

- `07_STATE/EVIDENCE/M0013/R11-BOUNDED-WGC-FRAMEPOOL-RESEARCH-2027-01-02.md`
- Fonte upstream exata: [windows-capture 2.1.0 — graphics_capture_api.rs](https://docs.rs/crate/windows-capture/2.1.0/source/src/graphics_capture_api.rs), fluxo inicial de criação do pool e evento `FrameArrived`.
- Código Capri: `crates/capri-infrastructure/src/windows_computer_use.rs`, `bounded_window_rect_layout`, `copy_bgra_frame` e `capture_one_frame`.

O preflight só conhece o tamanho inicial do HWND. A dimensão do conteúdo pode mudar entre essa leitura e os eventos posteriores. Portanto, M0013-R11 continua OPEN; não há evidência de que o orçamento do callback limite a dimensão nominal da superfície criada internamente no resize.

## 2. Estado atual

- Dependência direta: `windows-capture = "=2.1.0"`, MIT declarado na metadata da release.
- Lock gerado por Cargo em CI: 169.346 bytes, SHA-256 `0a877e3117fa0c1281067745d756dd0fc3057b64feeb80ae45a033417829e267`.
- A árvore resolvida contém 668 entradas de pacote: 663 de registry e 5 locais. A subárvore de `windows-capture 2.1.0` contém 34 entradas (o crate e 33 transitivas). A auditoria completa de licenças, advisories, manutenção e SBOM continua em R9; estes números são inventário, não resultado de auditoria.
- A versão atual do callback Capri limita o frame copiado, mas não intercepta a chamada upstream de recriação.
- O worker e a capability continuam somente leitura. Nenhuma API de mouse, teclado, foco, Invoke, Select ou SetValue faz parte do adapter.
- As opções de captura obrigatórias permanecem fail-closed: cursor desabilitado, janelas secundárias excluídas e `UnsupportedOptionPolicy::Error`.

## 3. Estado proposto

Manter a API de captura e a release base `windows-capture 2.1.0`, mas vendorizá-la como dependência local versionada e aplicar um patch mínimo que permita à Capri rejeitar dimensões antes de qualquer criação/recriação de FramePool.

A proposta não promete um teto físico para o overhead interno do driver/GPU. O limite que se pretende garantir é sobre as dimensões e os bytes nominais solicitados ao FramePool.

## 4. Implementação proposta, condicionada à aprovação

1. Copiar a fonte exata de `windows-capture 2.1.0` para `vendor/windows-capture`, preservando LICENSE, metadata, origem, versão e documentação de proveniência.
2. Adicionar um limite explícito de dimensão e bytes para o caminho WGC, passado pela Capri ao backend vendorizado. O limite não deve ser configurável por conteúdo externo ou pelo modelo.
3. Validar `GraphicsCaptureItem.Size()` antes da criação inicial do FramePool.
4. Validar cada `frame.ContentSize()` imediatamente após obtê-lo e **antes** de chamar `FramePool::Recreate`.
5. Usar dimensões positivas, conversões verificadas e aritmética checked para `width × height × 4` (BGRA8). Rejeitar zero, valores inválidos, overflow, dimensão acima do teto e bytes acima do orçamento.
6. Quando o limite for excedido: não chamar `Recreate`, não truncar, não redimensionar silenciosamente e não fazer fallback para opções menos restritivas. Encerrar a sessão/pool e propagar um erro tipado e explícito até `DesktopAdapterFailure::LimitExceeded` (ou um novo erro específico, caso a distinção seja necessária).
7. Preservar a captura de quadro único e o número de buffers atual. Preservar integralmente as opções obrigatórias e o comportamento fail-closed.
8. Manter todos os crates first-party Capri com `forbid(unsafe_code)`. O código upstream já possui interop nativo interno; mantê-lo confinado ao crate vendorizado, sem introduzir blocos `unsafe` em código first-party.
9. Registrar fonte upstream, tag/commit de origem, checksum do pacote, LICENSE e diferenças locais. Adicionar revisão ao SBOM e ao relatório de dependências R9.

## 5. Testes e critérios de aceite da mudança

A mudança só poderá ser considerada validada quando todos os itens abaixo forem comprovados:

- Testes puros para dimensões zero/negativas, limites exatos, um pixel/byte acima do limite, overflow e tamanhos impossíveis.
- Teste com uma abstração/fake de FramePool demonstrando que o caminho de dimensão excedida retorna erro sem invocar `Create` ou `Recreate`.
- Teste de dimensão válida demonstrando uma única criação/recriação dentro do limite e sem exceder o número de buffers configurado.
- Teste Windows 11 ao vivo: captura WGC válida dentro do orçamento.
- Teste Windows 11 ao vivo com resize acima do teto, comprovando rejeição anterior à recriação e encerramento limpo, sem fallback.
- Verificação de que cursor desabilitado, exclusão de janelas secundárias e `UnsupportedOptionPolicy::Error` continuam obrigatórios.
- CI completa no mesmo HEAD, Windows x64 e Windows 11 GUI; Rustfmt, Clippy `-D warnings`, workspace tests e Release.
- Revisão do diff do vendor e da árvore transitiva; R9 não pode ser marcado PASS apenas porque a compilação passou.

## 6. Alternativas avaliadas

### A. Não alterar a dependência

Manter o código atual. Menor custo, mas mantém R11 OPEN: o callback não controla a recriação interna do FramePool. Não atende ao objetivo de limitar, antes da alocação, as dimensões solicitadas ao pool.

### B. Substituir por xcap 0.11.0 sem patch

Não recomendado. O ciclo de resize manual é uma referência útil, mas a implementação examinada não impõe teto antes da criação do próximo pool e o caminho de captura trata o desligamento do cursor como best-effort. Isso não satisfaz o contrato Capri de opções obrigatórias e fail-closed.

### C. Implementar WinRT/D3D diretamente em crate first-party

Não recomendado nesta CR. O caminho exige interop COM/WinRT e acesso a superfícies D3D com APIs unsafe. Isso conflita com a fronteira first-party `forbid(unsafe_code)` e amplia o risco de manutenção.

### D. Patch local mínimo de windows-capture 2.1.0

**Alternativa recomendada.** Mantém a API de captura já validada e permite inserir a verificação antes de `Recreate`. O custo é manter um fork pequeno, rastrear divergências upstream e ampliar a auditoria R9. A recomendação depende de aprovação e validação por CI; não é decisão já tomada.

## 7. Impacto

- **Código:** adiciona `vendor/windows-capture`, um patch isolado no fluxo de criação/recriação do FramePool, ajuste da dependência Infrastructure e testes.
- **Arquitetura:** não altera o contrato de produto de OBSERVE read-only nem a arquitetura em camadas. O adapter continua sem operações mutáveis.
- **Compatibilidade:** mantém a base da dependência em 2.1.0, com alteração local explícita. O Windows Server 2022 continua UIA-only; WGC real permanece no Windows 11.
- **Segurança/privacidade:** não enfraquece cursor-off, exclusão de janelas secundárias, fail-closed ou limites do frame. Acrescenta uma rejeição anterior a alocações nominais acima do teto.
- **Licença/proveniência:** preservar a licença MIT upstream e documentar origem/checksum/patch local; reavaliar todas as dependências transitivas no gate R9.
- **Missão:** R11 só pode ser fechado após os testes anteriores à recriação e smoke Windows 11. ACs não são promovidos automaticamente pela alteração.

## 8. Migração e rollback

- Aplicar o crate vendorizado via dependência local/patch do Cargo, mantendo a versão e proveniência upstream explícitas.
- Regenerar `Cargo.lock` com Cargo e versionar a saída autêntica. Não editar versões ou checksums manualmente.
- Validar build e testes com `--locked`.
- Para rollback, reverter o patch local e a referência da dependência em um commit único, retornando ao estado atual com R11 OPEN. Não remover os limites de captura já existentes nem relaxar opções de privacidade.

## 9. Risco residual

Mesmo com guard pré-alocação, a aplicação pode controlar o tamanho nominal da superfície solicitada ao FramePool, mas não garantir o overhead de alinhamento, metadados ou alocação interna do driver/GPU. Essa distinção deve permanecer explícita na documentação. O risco de bugs upstream no código unsafe vendorizado e de divergência em relação a futuras releases permanece sujeito à auditoria, teste e revisão periódica.

## 10. Decisão

**PENDENTE — nenhuma alteração de dependência ou implementação autorizada ainda.**

Aprovação necessária para:
- vendorização local de `windows-capture 2.1.0`;
- manutenção de um patch local no fluxo WGC de criação/recriação;
- atualização do manifesto e do lockfile decorrente dessa mudança.

**Decisão humana:** Aguardando.

**Data da decisão:** Aguardando.

**Arquivos/IDs a atualizar após aprovação:** ADR/registro de decisões se aplicável, `Cargo.toml`, `crates/capri-infrastructure/Cargo.toml`, `Cargo.lock`, `vendor/windows-capture/**`, testes WGC, relatório M0013 e `07_STATE/RISK_REGISTER.md`.

