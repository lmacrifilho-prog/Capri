# M0017A — Browser isolado e navegação controlada

**Fase:** P06 (gate complementar antes da auditoria final)  
**Ordem:** inserida entre M0016 e M0017 por DEC-022; não renumera missões existentes.  
**Estado inicial:** `BLOCKED`  
**Dependências:** M0003, M0004, M0009 e M0012 (DONE, somente slice MCP).  
**Requisito:** FR-014-BROWSER — Must, Capri 1.0.  
**Regra estrutural:** esta missão é independente e não reabre, renumera ou altera M0012.

## 1. Objetivo

Concluir a entrega Browser da Capri 1.0 em um perfil isolado por sessão, com fronteira de rede controlada, sem reutilizar navegador pessoal, e com bloqueio demonstrável de seletores de arquivos antes de qualquer diálogo nativo ou leitura/escrita de arquivo.

## 2. Resultado esperado

Adapter WebView2/browser validado em runtime suportado de produção, com perfil efêmero isolado, egress obrigatório pelo proxy seguro, política fail-closed de navegação, cancelamento de file chooser HTML e File System Access, lifecycle/cleanup comprovados e documentação explícita das plataformas/runtime suportados.

## 3. Entradas obrigatórias

- `AI_RULES.md`, `AGENTS.md`, playbook e governança completa.
- `01_GOVERNANCE/DEFINITION_OF_DONE.md`, `SECURITY_RULES.md`, `HUMAN_APPROVALS.md`, `DECISION_LOG.md`.
- `02_PRODUCT/REQUIREMENTS.md`, `ACCEPTANCE_TRACEABILITY.md`, `OPEN_PRODUCT_DECISIONS.md`.
- `03_ARCHITECTURE/MCP_AND_BROWSER_INTEGRATION.md` e ADRs pertinentes.
- M0012 DONE e seus artefatos MCP/Browser já existentes, lidos como baseline; não editar a missão M0012.
- Evidências de M0003, M0004 e M0009.
- Relatórios históricos Stable 159, Canary 162 e Dev 161; tratar Preview/Canary/Dev como evidência de pesquisa, não automaticamente como runtime de produção.

## 4. Tarefas

1. Inspecionar o adapter Browser existente no HEAD da branch-base aprovada; separar implementação efetivamente presente, código morto, protótipo e gaps.
2. Definir o runtime WebView2 suportado para a matriz Capri 1.0 (Windows x64; versões/edições identificadas). Não usar Preview/Canary/Dev como runtime de produção sem decisão formal de plataforma.
3. Validar a inicialização do perfil efêmero exclusivo por sessão sob ACL restrita. Cookies, armazenamento, SSO, extensões, credenciais, histórico e estado pessoal do navegador não podem ser importados ou reutilizados.
4. Garantir que toda navegação/egress seja encaminhada pelo proxy local aprovado, HTTPS CONNECT apenas conforme política, DNS/IP pinning e validação de destino. Bypass direto, QUIC, UDP/WebRTC ou proxy automático alternativo não podem contornar a fronteira.
5. Implementar/validar cancelamento browser-process fail-closed para:
   - `<input type="file">`;
   - `showOpenFilePicker`;
   - `showSaveFilePicker`;
   - `showDirectoryPicker`.
   A evidência por operação deve identificar o evento browser-process esperado (tipo apropriado), sem IDs exclusivos do renderer. `AbortError` isolado ou evento renderer legado não basta para comprovar a fronteira contra renderer comprometido.
6. Permissões, pop-ups, downloads, uploads, clipboard e acesso local permanecem negados por padrão. Qualquer capacidade adicional exige escopo/preview/approval e rastreabilidade próprios; não presumir autenticação.
7. Garantir encerramento do processo, fechamento da janela, remoção segura do perfil temporário e liberação de proxy/recursos, inclusive em falha e cancelamento.
8. Implementar testes negativos para runtime/capability ausente, resposta CDP malformada, evento legado, timeout, proxy indisponível, navegação não autorizada e cleanup incompleto. Toda falha mantém navegação indisponível.

## 5. Limites e não objetivos

- M0012 não será reaberta; mudanças de código ocorrerão na branch própria de M0017A.
- Não reutilizar navegador pessoal, perfil existente, cookies, extensões, SSO, passwords ou credenciais do usuário.
- Não permitir uploads, downloads, seleção local de arquivos, OAuth/bearer ou acesso a resources locais nesta missão.
- Não enfraquecer asserções para aceitar evento renderer legado como browser-process.
- Não ativar Browser com base apenas em `enabled=true`, schema, comando CDP sem erro ou `AbortError`.
- Não usar flags experimentais Blink/Chromium como solução de produção.
- Não introduzir runtime/language/UI paralelo à arquitetura Rust + GPUI.
- Não usar navegador remoto ou sessão pessoal.
- Não transformar pesquisa de compatibilidade em investigação sem limite: uma rodada de implementação/validação suportada, com conclusão PASS ou bloqueio documentado e decisão explícita de produto. Sem abrir sequências ilimitadas de variações de runtime.

## 6. Critérios de aceitação

- [ ] **AC-M0017A-01:** Perfil exclusivo e efêmero por sessão; ACL e isolamento de estado demonstrados; nenhuma reutilização de dados pessoais.
- [ ] **AC-M0017A-02:** Navegação/egress passa somente pela fronteira de proxy aprovada; DNS/IP pinning e política de destino preservados; bypass direto negado.
- [ ] **AC-M0017A-03:** File chooser HTML e os três File System Access pickers são cancelados no browser process em runtime suportado; cada evento contém o discriminador browser-process esperado e não é confundido com evento renderer legado.
- [ ] **AC-M0017A-04:** Permissões/pop-ups/downloads/uploads e operações locais permanecem negados por padrão; falha de capability mantém navegação bloqueada.
- [ ] **AC-M0017A-05:** Cleanup do perfil, janela, processo, proxy e recursos comprovado em sucesso, erro e cancelamento.
- [ ] **AC-M0017A-06:** CI Windows x64 passa em fmt, Clippy, testes e Release; testes negativos/fail-closed e matriz real de runtime/suporte documentados.

Todos os critérios começam `NOT_VERIFIED`. A missão só pode ser DONE quando todos forem PASS ou `N/A_APPROVED` por decisão humana específica; ausência de runtime suportado mantém o Browser bloqueado e exige decisão de produto, nunca fallback permissivo.

## 7. Riscos específicos

| ID | Risco | Tratamento |
|---|---|---|
| M0017A-R1 | Runtime de produção não oferece cancelamento browser-process necessário | Fail-closed; avaliar uma única alternativa suportada; se não existir, solicitar decisão de plataforma/escopo sem afrouxar segurança |
| M0017A-R2 | Evento renderer legado confundido com interceptação browser-process | Exigir discriminadores e evidência por picker |
| M0017A-R3 | Perfil/egress escapam da sessão isolada | Proxy obrigatório, ACL, perfil efêmero, teste de peer/cleanup |
| M0017A-R4 | FSA expõe arquivo local sem diálogo visível ou por caminho alternativo | Negar todas as chamadas antes do efeito e testar cada API |
| M0017A-R5 | Pesquisa de compatibilidade volta a se tornar indefinida | Uma única rodada delimitada; conclusão PASS ou bloqueio formal |

## 8. Validação e entregáveis

- Relatório com runtime exato, edição/build Windows, toolchain, arquitetura, assinatura e hash do executável.
- Logs sanitizados e artefatos para cada uma das quatro operações de file chooser.
- Capturas de janela/profiling necessárias, inspecionadas e vinculadas ao commit.
- Evidência de proxy, DNS pinning, processo e limpeza do perfil.
- Fichas individuais AC-M0017A-01..06.
- Atualização de `MISSION_BOARD.md`, `PROJECT_STATE.md`, `RISK_REGISTER.md`, `BACKLOG.md`, `ACCEPTANCE_TRACEABILITY.md` e handoff.
- PR específica por missão; merge continua exigindo aprovação humana separada.

## 9. Encerramento

M0017A deve terminar em `DONE`, `BLOCKED` ou `IN_REVIEW`, com resultado sustentado por evidência. Não marcar Browser disponível enquanto algum gate estiver bloqueado. O requisito FR-014 agregado permanece pendente até FR-014-MCP e FR-014-BROWSER estarem PASS.

## 10. Prompt de execução

Leia integralmente a governança e a arquitetura antes de atuar. Confirme o repositório oficial, branch-base, commit, working tree e dependências. Execute exclusivamente M0017A, usando o adapter existente somente como ponto de partida. Não edite M0012 e não crie uma nova investigação sem limite. Trabalhe em uma única branch M0017A, preserve a política fail-closed e valide os quatro seletores individualmente em runtime de produção suportado. Se o runtime não fornecer a garantia necessária, registre BLOCKED e apresente a decisão exata de produto necessária; não relaxe a segurança. Ao concluir, atualize evidências, board, riscos, rastreabilidade, backlog e handoff. Não faça merge/release sem aprovação humana.

## Evidência preexistente — WebView2 Dev 161 / CI #52879891220

- Runner: Windows 11 ARM64; Edge Dev/WebView2 Preview `161.0.4465.0`, Microsoft-signed; build Capri ARM64, Rustfmt, Clippy, testes do workspace e Release passaram.
- A Capri configurou `Page.setInterceptFileChooserDialog(mode=cancel)` antes da primeira navegação; evento HTML inicial teve `type=openFile`, sem `backendNodeId` ou `requestId`. HTTPS `example.com` e CONNECT pelo proxy DNS-pinned passaram.
- `showOpenFilePicker`, `showSaveFilePicker` e `showDirectoryPicker` foram acionados com user gesture em origem HTTPS e cada Promise rejeitou com `AbortError`. Entretanto, cada operação emitiu somente um evento legado `frameId + mode=selectSingle`, sem `type`; o observador registrou `browser-process event with expected type ... observed=False` para openFile, saveFile e directory.
- Perfil isolado removido e processo fechou com ExitCode 0. A observação CDP foi passiva; nenhuma sessão externa configurou ou desativou a interceptação.
- Artifact #18295810527, SHA-256 `f9cdc16760f8d27ce1f62aeedac7092059323fc40f1cc118e6fc70fc80604cf2`; workflow [#52879891220](https://github.com/lmacrifilho-prog/Capri/actions/runs/52879891220).
- **Conclusão:** evidência funcional de AbortError e da política Browser ativa; não comprova interceptação browser-process individual para FSA. AC-M0017A-03 permanece `NOT_VERIFIED`; não habilitar Browser. Esta execução encerra a rodada histórica M0012, sem criar dependência ou reabertura.
