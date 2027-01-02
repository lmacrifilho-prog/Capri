# Próxima sessão — Capri M0013 UIA read-only

Repositório exclusivo: https://github.com/lmacrifilho-prog/Capri
Branch ativa: mission/M0013-uia-read-only-inspection
PR: #42, aberta/Draft, base mission/M0013-computer-use-read-only-isolated.

## Snapshot verificado

- HEAD na última fotografia: f389f06245e6e48497d992d102fa7e9d051476d1.
- CI #2022 (push, run 53224471036) e #2023 (pull_request, run 53224479587) estavam em execução: x64 na validação integrada em ambos; Windows 11 ARM64 no build/test do run da PR. Consulte os jobs de novo antes de qualquer alteração. Não usar logs/estados antigos como PASS.
- Fixture live UIA adicionada: live_uia_inspection_reads_target_pid_without_side_effects, executada via test-window-lifecycle.ps1 com UiaReadOnlySmoke. O script passa o PID da janela Capri e executa apenas enumerate_windows e inspect_window antes de qualquer navegação visual. Ainda não existe resultado CI observado para esta fixture.
- O teste valida PID, árvore não vazia, uma raiz e supressão de AutomationId/nome em elementos password. Pode ser vacuamente verdadeiro se nenhum password control existir; preparar uma fixture password positiva.
- Vendor uiautomation 0.25.2 é Apache-2.0, path dependency, sem feature input e sem módulos publicamente exportados para inputs/patterns/actions/events/clipboard/process/dialog/screenshot. A guarda arquitetural cobre 32 métodos de input, foco, patterns, eventos e mutações compilados fora. O vendor upstream contém unsafe interno de COM; os crates first-party Capri mantêm #![forbid(unsafe_code)]. Não afirmar que o repositório inteiro não contém unsafe; revisar explicitamente este boundary.
- O artefato #2023 (18435104005) contém Cargo.lock gerado pelo Cargo, 165.098 bytes, SHA-256 2b0239f188a874ef5b76ddadf89bb19255db42bc3a2a9e3569ed8089213a8c35. O lock ainda não está commitado; o branch usa lock antigo. Não editar manualmente.
- capture_window permanece Unsupported; OCR e GPUI composition não iniciados. Cargo local NÃO EXECUTADO.
- M0013 continua IN_PROGRESS, 0/6 AC PASS, 6/6 NOT_VERIFIED.

## Próximas ações ordenadas

1. Obter conclusão e logs de #2022/#2023. Confirmar que fixture live UIA passou em Windows x64 e Windows 11, não só o build genérico.
2. Corrigir somente falhas observadas. Não escrever na branch enquanto jobs estiverem ativos; respeitar commits concorrentes.
3. Corrigir truncamento silencioso: quando EnumWindows encontra uma janela adicional após max_windows, retornar LimitExceeded em vez dos primeiros N sem marcador. Adicionar teste de fronteira/contrato e repetir CI.
4. Acrescentar fixture UIA positiva de password, demonstrando is_password antes da leitura de AutomationId/Name; se impossível, manter AC correspondente NOT_VERIFIED.
5. Após CI terminar, atualizar Cargo.lock com exatamente o arquivo do artefato gerado pelo Cargo. Remover do workflow o bootstrap temporário, upload do lock e coleta diagnóstica do antigo uiautomation 0.25.1; restaurar CI normal com --locked. Não editar lock manualmente.
6. Atualizar evidências, board, estado e riscos apenas com resultados observados; não promover AC por build, guard estático ou mock.

## Limites

Manter Rust + GPUI e as fronteiras Domain/Application/Infrastructure/Desktop. Não adicionar APIs de mouse, teclado, foco, click, Invoke, Select, SetValue, clipboard ou patterns mutáveis ao OBSERVE. Não executar scripts de aplicação fora dos testes CI controlados. Não alterar main, não mesclar, não promover PR Draft para Ready e não reabrir missões concluídas. M0003/M0004/M0009 concluídas; M0012 não é dependência. Nunca enfraquecer Policy Engine deny-by-default ou forbid(unsafe_code) first-party.
