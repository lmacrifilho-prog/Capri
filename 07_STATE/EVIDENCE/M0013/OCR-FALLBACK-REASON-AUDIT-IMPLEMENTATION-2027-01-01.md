# Evidência de implementação — OCR fallback reason e auditoria — 2027-01-01

## Escopo

Esta ficha descreve uma implementação em M0013, não sua validação final. HEAD de código: `97ff32c36dcb4cd877bb9d21003e75afee8e64f4`; HEAD documental posterior: `4563e421815a597e9dabc6a23aa599d6b31b1c42`.

## Alterações

- Domain: `OcrFallbackReason::NoAccessibleNameInRegion`; `ObservationFailure::AuditUnavailable`.
- Application: `recognize_window_region` recebe motivo obrigatório e `OcrFallbackAuditPort` obrigatório na construção do serviço. A verificação roda após a inspeção UIA capturada e novamente após o OCR.
- Semântica verificada: árvore não truncada; região explícita convertida para coordenadas de tela; nenhum nó UIA não-raiz com `Name` e bounds intersecta o crop; nome presente sem bounds falha fechado. Password/protected crop continua bloqueado.
- O motivo foi deliberadamente estreitado para **Name**, pois o snapshot atual não consulta `TextPattern` ou `ValuePattern`. Não afirmar ainda que a UIA não possui nenhum conteúdo semântico acessível. Esse gap permanece em M0013-R3.
- Infraestrutura: implementação de auditoria em `SqliteToolAuditSink`; schema version 3 e tabela `ocr_fallback_audit_events`. Colunas únicas: `event_id`, `timestamp_unix_ms`, `reason_code`; CHECK restringe `reason_code` a `no_accessible_name_in_region`.
- A persistência ocorre no worker bounded, antes do port OCR. Falha do sink resulta em `AuditUnavailable` e impede a inferência. O composition root só adiciona OCR se o sink SQLite protegido no LocalAppData estiver disponível.
- Nenhum target/window/process ID, título, região/coordenada, frame, pixel ou texto OCR é salvo pela nova tabela.

## Testes incluídos (resultado ainda não verificado)

- Fluxo positivo exige uma tentativa auditada e retorna a observação.
- Nó UIA nomeado que cruza a região bloqueia OCR e não gera evento de tentativa.
- Falha do audit port bloqueia a chamada do port OCR.
- Teste SQLite verifica código fixo, timestamp positivo e colunas mínimas.
- Migrações schema v0/v1/v2 avançam para v3; teste v1 passa a esperar três versões. Ainda aguardam execução real por CI.

## CI e validação

- CI #1927 no SHA intermediário `c3ad4b7` detectou diferenças de rustfmt; nenhuma execução de Clippy/testes foi iniciada. Correções de formatação foram commitadas em `9bfd807`.
- CI #1930 (`53197742938`) valida exatamente o HEAD de código `97ff32c36dcb4cd877bb9d21003e75afee8e64f4`; status IN_PROGRESS na última consulta. O HEAD documental posterior não altera o código.
- O commit `97ff32c` também renomeou o motivo e alterou o checksum da migração. Exigir novo CI associado ao SHA exato.
- Sem toolchain Rust/PowerShell local; nenhum teste local foi executado.
- 0/6 AC M0013 PASS; todos NOT_VERIFIED.

## Limites e próximos trabalhos

1. Validar fmt/Clippy/testes/build Windows pelo CI atual.
2. Adicionar leitura segura de `TextPattern`/`ValuePattern` ou manter o fallback estritamente restrito à insuficiência de `Name` e obter decisão técnica apropriada.
3. Resolver os seis advisories da dependência `ocr 0.1.6`; sem ignore/waiver. A inspeção inicial confirmou cinco pacotes; `rand@0.7.3` precisa ser verificado com selector exato.
4. Executar cenário Windows 11 real com janela fixture descartável e texto não sensível; medir fonte, DPI e score.
