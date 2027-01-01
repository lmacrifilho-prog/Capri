# POC — fallback OCR tipado, validado e auditável — 2027-01-01

**Branch:** `poc/M0013-ocr-fallback-audit`  
**Base:** `poc/M0013-line-level-ocr-contract`, que inclui a POC de saída OCR line-only.  
**Estado:** implementação submetida à CI; ainda não integrada na missão oficial.

## 1. Objetivo

Impedir chamada OCR por simples alegação do caller. O caller precisa declarar uma razão tipada para a lacuna UIA; a Application confere essa razão contra a árvore atual do target e persiste metadados mínimos antes de chamar o provider OCR. Ausência de audit sink ou erro de gravação bloqueia OCR.

## 2. Razões tipadas suportadas

`capri-domain/src/computer_use.rs` define:

- `RequestedRoleNotExposed(UiaSemanticRole)`: a role semântica solicitada não aparece na árvore UIA completa do target.
- `RequestedNameNotExposed { node_id }`: o nó indicado existe na árvore UIA atual, não é password/protected e a propriedade Name não foi exposta.

As roles atualmente tipadas são Window, Text, Button, Edit, ComboBox, ListItem, MenuItem, TabItem, Hyperlink, CheckBox e RadioButton. Comparação do nome da role é case-insensitive para compatibilidade com representações de provider.

Não há reason livre em texto. A API **não** aceita strings arbitrárias.

## 3. Verificação na Application

`DesktopOcrObservationService::recognize_window_region` agora exige o parâmetro `OcrFallbackReason`.

Sequência:
1. validar timeout, região e target;
2. inspecionar a árvore UIA e rejeitar árvore truncada/stale/janela sem bounds;
3. verificar que a razão alegada é verdadeira na inspeção UIA, antes de capturar pixels;
4. capturar uma única frame do target;
5. revalidar a mesma janela/geometry e a árvore;
6. repetir a validação do motivo contra a segunda inspeção;
7. validar exclusão de password/protected surfaces e região;
8. gravar o evento de auditoria;
9. somente após a gravação bem-sucedida, executar o OCR local;
10. validar saída OCR e revalidar target/password surfaces no estágio final.

Uma razão falsa retorna `InvalidRequest`, sem chamada ao OCR e sem evento de fallback. Falha de auditoria retorna `AuditUnavailable` e o provider não é chamado.

**UIA indisponível:** esta POC não libera OCR quando nem sequer é possível obter uma árvore atual para revalidar target e password/protected surfaces. O caminho provider-unavailable permanece fail-closed até que exista um contrato de segurança separado, com target e exclusão de superfícies protegidas demonstráveis. A POC cobre insuficiência semântica comprovável, não ausência total do provider.

## 4. Auditoria persistente metadata-only

Foi adicionada a trait `OcrFallbackAuditPort` à Application. O sink existente `SqliteToolAuditSink` implementa essa trait e ganha migração de schema v3.

Tabela `ocr_fallback_audit_events`:
- timestamp Unix ms;
- target ID opaco/efêmero já produzido pela camada UIA;
- coordenadas e dimensões da região OCR solicitada;
- código de reason enumerado e detalhe pequeno/validado (role ou node ID);
- quantidade de nós UIA visitados.

Não há coluna para:
- screenshot/frame bytes;
- texto OCR;
- string de Name/Value do controle;
- password/secret;
- conteúdo de formulário;
- prompt ou payload.

A tabela tem constraints de tamanho/intervalo e índices por timestamp e target. A inicialização verifica checksum e existência das tabelas anteriores e da tabela v3. Migrações antigas de versões 1 e 2 avançam para v3 sem apagar o histórico de tool audit. O Windows desktop abre a base privada de audit uma vez e compartilha a mesma instância entre ToolAuditSink e OcrFallbackAuditPort; OCR só é composto se o sink persistente abrir.

## 5. Testes adicionados/ajustados

Application:
- registra a razão tipada antes da chamada ao OCR;
- rejeita role que já está exposta pela UIA;
- rejeita pedido de fallback Name quando o Name existe;
- aceita Name fallback somente para nó existente e desprotegido sem Name;
- falha fechado se o audit sink retorna unavailable;
- mantém gates anteriores de password, crop, árvore truncada, target stale, score baixo e line-only.

Infrastructure:
- persiste evento de fallback e reabre a migração;
- verifica as colunas da tabela e confirma ausência de colunas relacionadas a texto/imagem/pixels;
- rejeita dimensões de região fora do limite;
- testa que a migração da tool audit avança de v1/v2 para v3 sem perder registros.

A execução dos testes ainda depende do GitHub Actions. Não declarar PASS apenas pela presença dos testes.

## 6. Limitações deliberadas

- A role missing só está disponível para o conjunto fechado de roles tipadas.
- Não é permitido fallback com provider UIA indisponível, porque a POC ainda não consegue provar password/protected-surface exclusion sem uma árvore atual.
- O evento usa o target ID efêmero de UIA; não armazena HWND/PID/título/nome do processo.
- A persistência é fail-closed: sem audit sink durável ou com erro de gravação, OCR não é executado.
- Nenhuma imagem ou texto reconhecido é persistida ou enviada a provider remoto.
- A POC não promove AC de M0013 e não prova GUI real Windows 11.

## 7. CI e estado

- Branch POC: `poc/M0013-ocr-fallback-audit`.
- Workflow `.github/workflows/windows-ci.yml` já aceita pushes `poc/**`; o evento push valida Windows x64 e RustSec/SBOM, mas o job GUI continua skipped por evento push.
- A CI deve verificar `cargo fmt --check`, Clippy `-D warnings`, testes workspace, build Release, SBOM e `cargo audit --deny warnings`.
- O run #1902 pertence à POC line-level anterior e não testa este branch.
- Nenhum código foi integrado em `mission/M0013-computer-use-observe` ou `main`.

**Estado da missão oficial:** M0013 permanece IN_PROGRESS, 0/6 AC PASS. A POC não altera M0012, que continua DONE apenas para MCP por DEC-022.
