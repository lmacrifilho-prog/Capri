# HANDOFF — M0013 OCR fallback reason/audit — 2027-01-01

## Estado remoto

- Repo: `lmacrifilho-prog/Capri`
- Branch: `mission/M0013-computer-use-observe`
- HEAD documental mais recente: `4563e421815a597e9dabc6a23aa599d6b31b1c42`
- HEAD de código: `97ff32c36dcb4cd877bb9d21003e75afee8e64f4`
- Main: `4940282a88f95b113654cf379df26d96cdd484f2` (não alterar)
- M0012: DONE exclusivamente MCP por DEC-022; não reabrir.
- PR #32: Draft, aberta, não mesclada.
- M0013: IN_PROGRESS, 0/6 AC PASS, todos NOT_VERIFIED.

## Commits desta continuação

- `9f5ec0510faeec3fce7cc666eadbcfcec9b70272`: altera o workflow de supply-chain para fazer `cargo tree --invert` usando pacote+versão exatos; evita a ambiguidade de `rand` no lockfile.
- `c3ad4b73226e5eb459501489bafb91478d09f81c`: adiciona razão tipada e port de auditoria, migração SQLite v3 e testes de aplicação/persistência.
- `fce9b1923ea6aca4a296ee34204aa78aef67f5d1`: move a gravação de auditoria para dentro do worker bounded e deixa composição do runtime fail-closed quando o sink não abre.
- `9bfd8075a5e3d215387df933c1b2c699da033698`: aplica diferenças de rustfmt indicadas no #1927.
- `97ff32c36dcb4cd877bb9d21003e75afee8e64f4`: restringe o motivo para `NoAccessibleNameInRegion` e atualiza checksum da migração, evitando alegar ausência de todo texto UIA.

## Comportamento implementado

1. `recognize_window_region` exige `OcrFallbackReason::NoAccessibleNameInRegion`.
2. UIA precisa retornar árvore não truncada e bounds válidos. Application converte o crop explícito para coordenadas de tela e impede OCR quando qualquer nó UIA não-raiz nomeado intersecta o crop; nome sem bounds também falha fechado. A exceção de nó raiz é limitada a `depth == 0 && role == Window`.
3. A mesma condição e as exclusões password são revalidadas depois do OCR; resultado é descartado se a condição deixar de ser válida.
4. `OcrFallbackAuditPort` é obrigatório. O SQLite cria `ocr_fallback_audit_events` em schema v3; guarda somente timestamp e código fixo `no_accessible_name_in_region`. Nenhum ID, título, PID, coordenada, frame ou texto OCR é persistido.
5. Auditoria ocorre no mesmo worker bounded antes de chamar o port OCR. Erro de auditoria produz `ObservationFailure::AuditUnavailable`; OCR não é executado. O runtime só compõe o serviço quando o sink protegido LocalAppData abre.
6. Foram adicionados testes positivos/negativos para justificativa UIA, audit failure, evento persistido e colunas mínimas. Eles ainda não foram confirmados por CI.

## Limitações e estado dos gates

- Snapshot UIA atual coleta `Name`, não consulta `TextPattern`/`ValuePattern`. A nova razão é estreita e não pode ser descrita como ausência de todo texto semanticamente acessível. M0013-R3 permanece OPEN até cobertura técnica, evidência ou decisão formal.
- `ocr 0.1.6` ainda traz seis advisories RustSec. CI #1916 encontrou cinco pares no grafo Windows x64; o check de `rand@0.7.3` falhou por nome ambíguo. #9f5ec05 corrige o selector. Não houve ainda run final de grafo/SBOM/audit.
- CI #1927 no SHA `c3ad4b7` parou em `cargo fmt --check` por diferenças de formatação; não chegou a Clippy/testes. #1928 foi cancelada ao entrar o commit de correção. #1929 (`53197588668`) estava IN_PROGRESS no SHA pai `9bfd807`; não valida o HEAD atual `97ff32c`. Identificar o run cujo SHA seja igual ao HEAD atual.
- Não há Cargo/Rust/Pwsh local nesta sessão. Não houve teste local.
- WGC mantém limite de hard-cancel: `CaptureControl::stop()` faz join síncrono. Fontes do sistema e scores OCR não calibrados continuam sem benchmark. Feature upstream UIA `input` permanece compilada embora Capri não exponha input.
- GUI job é skipped no evento push; ainda falta smoke por evento PR em Windows 11 e janela descartável real.

## Próximos passos

1. Consultar run CI que valide exatamente o HEAD atual; tratar fmt/Clippy/compilação/testes.
2. Validar os seis caminhos exatos, SBOM e `cargo audit --deny warnings`; substituir engine/advisories sem waivers.
3. Resolver/justificar TextPattern/ValuePattern mantendo minimização e proteção de dados.
4. Executar smoke nativo Windows 11 e benchmark DPI/fontes em janela fixture não sensível, sem persistir frame/texto.
5. Manter M0013 0/6; atualizar evidências por AC só quando houver prova.

## Restrições

Não alterar `main`, não mesclar PR #32, não reabrir missões concluídas, não executar ações mutáveis, não enfraquecer policy/architecture, não aceitar advisories ou riscos sem autorização e não declarar CI/testes PASS sem resultado observável.
