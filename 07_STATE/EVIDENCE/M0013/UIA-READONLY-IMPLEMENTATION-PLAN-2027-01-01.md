# Plano técnico — implementação UI Automation estritamente read-only — M0013

**Data da revisão:** 2027-01-01  
**Status:** proposta técnica para a próxima fatia; dependência ainda NÃO adicionada.  
**Repositório:** lmacrifilho-prog/Capri  
**Missão:** M0013 — Computer Use — inspeção somente leitura

## 1. Resultado da pesquisa

A branch atual já possui worker dedicado COM MTA e enumeração/revalidação de janelas. O código continua a retornar Unsupported para inspect_window e capture_window.

A documentação da Microsoft recomenda que clientes UI Automation destinados a inspecionar todo o desktop, inclusive a própria aplicação cliente, façam chamadas em thread separado, sem janela própria, em COM MTA iniciado com COINIT_MULTITHREADED. O worker capri-observe-mta existente está alinhado com esse modelo, mas a implementação UIA ainda não existe.

A crate windows 0.62.2 expõe IUIAutomation/IUIAutomationElement, mas as chamadas fundamentais (ElementFromHandle, GetRootElement, getters de propriedades, FindAll e SetFocus) aparecem como métodos unsafe no binding Rust. Chamar esses métodos diretamente é incompatível com a regra forbid(unsafe_code) da Capri. Não utilizar esse caminho direto.

A candidata a wrapper é uiautomation 0.25.1, que oferece API segura para new_direct, element_from_handle, UIElement getters e UITreeWalker. A API new_direct cria a interface sem reinicializar COM; deve ser chamada dentro do worker depois do CoInitializeEx MTA já existente. Os tipos UIAutomation, UIElement e UITreeWalker não implementam Send/Sync; isso reforça que devem nascer, ser usados e descartados no mesmo worker.

A crate também expõe métodos mutáveis em UIElement, como click, send_keys, set_focus e try_focus. Desabilitar features padrão não remove por si só todos esses métodos da API-base. Portanto, a dependência deve ficar privada em Infrastructure; nenhum tipo UIAutomation/UIElement/UITreeWalker pode atravessar a fronteira para Application ou Domain, e nenhum método mutável deve ser chamado. A feature default inclui input e control/pattern; usar default-features=false e não habilitar input, control, pattern, clipboard, dialog, process, screenshot ou event.

A versão 0.25.1 alinha as dependências windows/windows-core em 0.62.2 com a geração atual do workspace. A versão 0.26.0 foi publicada com dependência windows 0.101.x e não é candidata para esta base sem auditoria de compatibilidade. A 0.25.1 acrescenta dependências como chrono e uiautomation_derive que não constavam no Cargo.lock consultado; o lockfile precisa ser gerado por Cargo, nunca editado manualmente.

## 2. Fronteira de arquitetura proposta

- Manter todo o uso de UIAutomation, UIElement, UITreeWalker e HWND dentro de capri-infrastructure/src/windows_computer_use.rs ou submódulo privado.
- Criar UIAutomation com new_direct no worker COM MTA já inicializado; não transferir objetos COM, HWND nem interfaces UIA pela fila mpsc.
- A Application recebe somente WindowInspection e os snapshots Domain existentes, sanitizados e validados.
- Não adicionar funções de input, patterns mutáveis, foco, clique, teclado, Invoke, Select, SetValue, menus, clipboard ou execução de scripts.
- Não criar segundo worker, retry automático, STA ou thread sem limites. Timeout/cancelamento seguem fail-closed já implementado.

## 3. Contrato de inspeção proposto

Para uma janela, revalidar o WindowTargetId e o registro HWND/PID/TID/process-start no worker. Resolver o UIElement com element_from_handle usando Handle convertido apenas dentro da Infrastructure.

Percorrer a árvore com UITreeWalker.get_first_child/get_next_sibling, aplicando max_elements e max_depth antes de continuar a enumeração. Não usar get_children quando a API retorna Vec de todos os filhos, pois pode alocar uma coleção sem aplicar o limite Capri primeiro. Tratar falha de provider, elemento stale e ausência de filho como resultados distintos; não engolir erro arbitrário como se fosse fim normal da árvore.

Para cada elemento, coletar somente:
- control type;
- automation ID, se disponível e sanitizado;
- bounds, se disponíveis e válidos;
- is_offscreen;
- is_password;
- accessible name somente depois de is_password retornar false.

Se a leitura de is_password falhar, não consultar get_name. Não retornar nomes para password fields. Limitar bytes de cada propriedade antes de construir AutomationElementSnapshot. Gerar ElementId opaco e efêmero internamente; não persistir RuntimeId, HWND, ponteiros, caminhos ou handles.

Revalidar o target após a inspeção para detectar janela substituída/destruída durante a chamada. Validar a árvore com o validador Domain existente antes de responder.

## 4. Testes e gates obrigatórios

1. Cargo gera/atualiza Cargo.lock no ambiente Windows; conferir diff do lock e licença/revisão da dependência. Sem edição manual do lock.
2. Rustfmt e Clippy -D warnings no workspace, x64 e Windows 11 ARM64 host / x64 target.
3. Teste Windows do worker COM MTA que inspeciona uma fixture nativa/control tree sem chamar APIs de mutação.
4. Testes positivos e negativos para IDs, parent/depth, limites, stale target, provider error, timeout, cancelamento, password-redaction e elemento que some durante traversal.
5. Teste de regressão para fila cheia Busy e worker desconectado WorkerUnavailable.
6. Prova observável de ausência de mudança de foco, entrada de teclado/mouse e estado da janela durante a inspeção; testes estáticos/review confirmam zero chamada a click/send_keys/set_focus/try_focus ou padrões mutáveis.
7. Logs/artefatos x64 e Windows 11 inspecionados; evidência por AC persistida antes de qualquer promoção para PASS.

## 5. Bloqueios e decisões

- Run #1964 já validou a integração limpa anterior em 2/2 jobs, mas não contém UIA real.
- Run #1965, tentativa 3 (PR #39), é a validação corrente do incremento Busy/WorkerUnavailable; não iniciar a próxima alteração de código antes de concluir essa gate.
- Nenhuma dependência foi adicionada, nenhum Cargo.lock foi modificado e nenhum teste local foi executado nesta revisão.
- M0013 permanece 0/6 AC PASS e 6/6 NOT_VERIFIED.
- Não alterar main, não mesclar PRs, não enfraquecer Policy Engine/fail-closed, não usar unsafe e não implementar capture/OCR nesta fatia.
 
## Referências consultadas

- Microsoft Learn — UI Automation threading: https://learn.microsoft.com/en-us/windows/win32/winauto/uiauto-threading
- uiautomation 0.25.1 — UIAutomation: https://docs.rs/uiautomation/0.25.1/uiautomation/core/struct.UIAutomation.html
- uiautomation 0.25.1 — UIElement: https://docs.rs/uiautomation/0.25.1/uiautomation/core/struct.UIElement.html
- uiautomation 0.25.1 — UITreeWalker: https://docs.rs/uiautomation/0.25.1/uiautomation/core/struct.UITreeWalker.html
- uiautomation 0.25.1 — feature flags: https://docs.rs/crate/uiautomation/0.25.1/features
- windows 0.62.2 — IUIAutomationElement: https://microsoft.github.io/windows-docs-rs/doc/windows/Win32/UI/Accessibility/struct.IUIAutomationElement.html


## Reconsulta — PR #39 / CI #1965 tentativa 3 (2027-01-01)

- Run: https://github.com/lmacrifilho-prog/Capri/actions/runs/53213119464; head de código submetido: `09925182d8a9c901e5a7d517618c2f7bbfbbeba3`.
- Jobs ativos na última consulta: Windows x64 `164791500836` e Windows 11 GUI `164791500395`; checkout/toolchain concluídos, validação workspace x64 e build/test Windows 11 ainda em execução.
- A listagem de artefatos da run não retornou artefatos enquanto os jobs estão ativos. A obtenção dos logs de ambos os jobs retornou HTTP 404 `BlobNotFound`; não há resultado intermediário que possa ser interpretado.
- Referências históricas a runs #1967/#1968 não representam o gate atual: essas tentativas foram canceladas. A tentativa ativa para a correção Busy/WorkerUnavailable é #1965, tentativa 3.
- Não adicionar dependência UIA nem código novo antes de a tentativa #1965 terminar e seus dois jobs serem inspecionados. Não iniciar capture/OCR nesta fatia.


## Atualização de implementação — UIA read-only (2027-01-01)

- Gate anterior encerrado: CI #1965 / run 53213119464, commit 09925182d8a9c901e5a7d517618c2f7bbfbbeba3, 2/2 SUCCESS. Windows x64: 307 testes sem falha, fmt, Clippy -D warnings, verificações arquiteturais/forbid unsafe, Release, Ollama real 1/1 e lifecycle nativo; Windows 11 GUI também SUCCESS.
- Branch isolada criada: mission/M0013-uia-read-only-inspection, base 858113c5adae7a53dbfdca0fe46e4270b92bd8e8 (HEAD documental PR #39; 16 commits entre o SHA validado e esse HEAD são só Markdown).
- Dependência pinada em Infrastructure: uiautomation = 0.25.1, default-features=false; nenhum tipo UIA é reexportado.
- Código iniciado: UIAutomation/TreeWalker dentro do worker COM MTA; leitura limitada de propriedades; is_password antes de get_name; IDs efêmeros; bounds sanitizados; traversal por first-child/next-sibling; limites de profundidade/elementos; revalidação da janela após a leitura.
- capture_window continua Unsupported; sem OCR. Nenhuma API mutável/input chamada. Captura fica fora desta fatia.
- Cargo.lock ainda não atualizado; não foi editado manualmente. Passo temporário do workflow executa cargo check --workspace --all-targets em Windows e emite payload do lockfile gerado pelo Cargo para commit; o passo será removido após incorporar o lock.
- Push CI #1984 / run 53217528273, commit 10162d4d683fef232e5c1d190d251ec00316c0ea: pending/aguardando runner, sem jobs até a última consulta. Nenhuma validação de código UIA concluída.
- M0013 permanece IN_PROGRESS, 0/6 AC PASS e 6/6 NOT_VERIFIED. Testes Cargo locais NÃO EXECUTADOS.