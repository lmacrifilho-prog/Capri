# Arquitetura de Computer Use — M0003

## Modos aprovados

- OBSERVE: somente captura/inspeção. Não envia teclado/mouse, Invoke, Select, SetValue ou qualquer mutação.
- ASSISTED_ACTION: uma operação por vez, alvo inequívoco, preview, approval vinculado e verificação de pós-condição.
- AUTOMATION_SESSION: fora do padrão 1.0. Qualquer inclusão requer CR e aprovação separada.

## Stages

1. Enumerar janelas/processos dentro do scope permitido.
2. Capturar observação mínima; evitar reter screenshots.
3. Obter árvore UI Automation e patterns suportados via worker COM MTA.
4. Se a fonte semântica/UI Automation estiver ausente ou materialmente incompleta para o alvo solicitado, avaliar OCR local como fallback estritamente condicionado.
5. Resolver alvo e construir locator com fingerprint (PID/process start, window identity, runtime ID/properties e timestamp); um resultado OCR isolado não equivale a identidade semântica confiável.
6. Modelo pode sugerir ação; sugestão não é autorização.
7. Policy avalia mode, actor, target, action type, data exposure e risk.
8. UI apresenta preview textual do alvo e efeito; usuário confirma a operação exata.
9. Dispatcher revalida target/locator/version e consome approval single-use.
10. Worker executa uma operação via método semântico preferencial; coordenada absoluta somente quando não existir alvo semântico e com aprovação explícita.
11. Confirmar pós-condição observada; divergência/ausência gera UNKNOWN e interrompe qualquer sequência.

## Fallback OCR — limites obrigatórios

- OCR só pode ser usado localmente, no dispositivo, quando UI Automation não existir ou não expuser informação suficiente para o alvo explicitamente solicitado; a razão do fallback deve ser registrada em metadados de auditoria.
- A solicitação deve delimitar uma janela visível ou uma região explícita pertencente à janela alvo. Não executar OCR indiscriminado do desktop inteiro.
- O resultado OCR é dado não confiável e pode estar incorreto. Texto, confiança e bounding boxes são candidatos de observação, não prova de identidade, intenção ou autorização.
- Resultado ambíguo, baixa confiança, janela alterada ou região fora do target bloqueia a operação. OCR sozinho nunca autoriza uma ação.
- Em ASSISTED_ACTION com candidato OCR, o preview deve mostrar a janela/região, o texto reconhecido e a localização aproximada; a aprovação deve estar vinculada ao digest e à versão desse target/região. Revalidar imediatamente antes de executar.
- OCR é read-only. A ação subsequente continua sujeita à mesma Policy, approval single-use, limite de uma ação, kill switch e verificação de pós-condição.
- Não enviar screenshots, texto OCR ou metadados para providers/serviços remotos. Não reter imagem ou resultado OCR por padrão; auditoria guarda somente metadados mínimos, sem conteúdo reconhecido.
- OCR não pode operar UAC, secure desktop, tela de credenciais, campos de senha/segredo ou controles de segurança, nem servir para contornar controles de acesso.

## Contratos

WindowSnapshot, AccessibilitySnapshot, OcrObservation (untrusted, local, ephemeral), ElementLocator, ObservationRequest, ActionProposal, ActionPreview, ApprovalRef, ActionResult, PostconditionResult e KillSwitchState.

Objetos COM brutos permanecem no worker. UI/Application recebem snapshots serializados sem handle/ponteiro COM. OcrObservation é um resultado separado, sem elevar sua origem ao nível de UI Automation.

## Segurança

- Target ambíguo/stale bloqueia.
- Não operar UAC, secure desktop, tela de credenciais ou controles de segurança para contornar autorização.
- Não preencher password/secret fields sem escopo e consentimento contextual explícitos.
- Não executar sequência em lote; uma ação por approval.
- Após timeout com resultado incerto, não repetir; retornar controle ao usuário.
- Kill switch, indicador visível e audit metadata são obrigatórios.

## Limites e testes

M0013 valida OBSERVE read-only, captura, acessibilidade e o fallback OCR local em regiões explícitas, incluindo ausência/ambiguidade/baixa confiança, sem retenção ou egress. M0014 valida ASSISTED_ACTION com alvos semânticos e candidatos OCR, preview, approval, revalidação, pós-condição e kill switch. Nenhum teste real foi executado em M0003.
