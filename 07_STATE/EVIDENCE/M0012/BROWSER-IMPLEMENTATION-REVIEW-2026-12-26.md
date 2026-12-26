# M0012 — revisão de implementação Browser — 2026-12-26

**Tipo:** revisão estática de implementação; não é aprovação de segurança nem evidência de execução.
**Base inspecionada:** `lmacrifilho-prog/Capri`, branch `mission/M0012-discovery-integration`, commit `e38b119ac9c9248cdc040594e0d8169dd34b9dac` (HEAD da PR #22 na consulta).
**Estado:** `PARTIAL_IMPLEMENTATION / NOT_RUNTIME_VERIFIED`.
**Requisito:** FR-014 continua `Must`; nenhuma alteração de baseline ou decisão de CR-0001 é inferida.

## Resumo executivo

A documentação anterior dizia que Browser não estava implementado. Essa descrição ficou desatualizada. O HEAD inspecionado contém um caminho parcial de abertura explícita de uma sessão WebView2 isolada, desde a UI, passando pela porta Application, até um adaptador Windows.

Isso **não** prova que o recurso está pronto para uso ou que o requisito FR-014 foi satisfeito. Não foi encontrada uma execução de CI que abra, capture, navegue e encerre a janela WebView2 separada. A política aplicada aos recursos de sub-rede não resolve DNS nem fixa os endereços IP ao socket; a própria implementação documenta que DNS rebinding de sub-recursos continua fora da proteção. Portanto, Browser deve ser descrito como parcialmente implementado, com validação runtime pendente e bloqueio de segurança residual.

## Componentes observados

| Área | Arquivo / símbolo | Evidência estática |
|---|---|---|
| Domain/Application boundary | `crates/capri-application/src/browser.rs` — `BrowserLaunchPort`, `BrowserLaunchService` | A UI recebe apenas um serviço tipado; a aplicação recusa endereço vazio e delega intenção explícita ao port. Não expõe handle, caminho ou objeto WebView à UI. Blob observado: `8a0430fa812dfc220e53f4a18c3a6560043c5f66`. |
| UI | `apps/capri-desktop/src/lib.rs` — `browser_workspace`, `launch_isolated_browser_from_input` | A abertura ocorre por clique no botão “Abrir sessão isolada” ou ação de teclado Enter. Renderizar o workspace não deve iniciar sessão. Blob observado: `1cd00cf18aa2e028540df792073c88c9c6604ace`. |
| Composition root | `apps/capri-desktop/src/main.rs` | No build Windows, injeta `WebView2BrowserAdapter` no runtime. Blob observado: `5382d2a378dd7b0905a9a1860d89003da2ade707`. |
| Adapter Windows | `crates/capri-infrastructure/src/browser_webview.rs` — `launch_isolated_browser` | Abre `WebViewWindow` em thread separada, diretório de dados próprio, modo privado, sem OS SSO/extensões; desabilita web messages, host objects, DevTools, menus de contexto, dialogs, autofill, password autosave e external drop. Popups e downloads são negados/cancelados; permissões de site são negadas. Blob observado: `d13ed77175c550d1181ad0de4024472d651cffa9`. |
| Perfil e ACL | `crates/capri-infrastructure/src/windows_provider_profile_storage.rs` — `create_default_browser_profile_session_directory` | Gera diretório exclusivo em `LocalAppData/Capri/BrowserProfiles/Session-*`, cria DACL protegida atomicamente para usuário atual, SYSTEM e Administrators e audita ACLs. Não adota nem corrige diretórios preexistentes. Blob observado: `3d62bb006b6a8d109ee12f53ba87e598264889db`. |
| Policy | `crates/capri-infrastructure/src/browser_navigation_policy.rs` — `BrowserNavigationPolicy` | Exige HTTPS, rejeita userinfo e destinos locais/privados/reservados; a origem inicial é aprovada a partir da URL digitada; nova origem requer navegação top-level iniciada pelo usuário e redirects cross-origin são bloqueados. Blob observado: `e178fa16f75176cf0f22ea1440d5579b93dc1dcf`. |

## Controles observados

- Diretório de dados criado com ACL protegida, sem fallback permissivo.
- Perfil novo por sessão e modo privado; OS SSO e extensões desabilitados.
- Comunicação da página com a aplicação (Web Message/host object) desabilitada.
- Popups, downloads e permissões de sites negados.
- DevTools, menus de contexto, dialogs, autofill e armazenamento automático de senha desabilitados.
- Navegação top-level limitada a HTTPS e destinos classificados como públicos; novas origens dependem de gesto explícito; redirects cross-origin são bloqueados.
- Cleanup tenta remover o diretório quando a janela termina; se arquivos permanecem bloqueados, a pasta ACL-protegida é mantida, sem ampliar permissões.
- A solicitação à porta Application é acionada somente por clique ou Enter; a UI não executa a sessão durante renderização.

Esses pontos são **observações do código**, não resultados de teste runtime.

## Limitações e riscos ainda abertos

1. **DNS rebinding / resolução de sub-recursos:** `permits_web_resource_url` valida sintaxe HTTPS e classes de host/IP literal, mas não resolve DNS, não valida todos os IPs resolvidos e não fixa o endereço aprovado ao socket. Domínio público pode resolver ou mudar para endereço interno; esse caminho permanece sem enforcement DNS pinning. O comentário do código reconhece expressamente a limitação.
2. **Runtime WebView2 não verificado:** `scripts/dev/test-window-lifecycle.ps1` captura a janela principal Capri e rotas; não procura nem valida a janela separada “Capri — Navegador isolado”, conteúdo, interação, fechamento ou limpeza de perfil.
3. **Teste UI em andamento:** PR #24 adiciona teste GPUI com port recorder (sem rede e sem WebView2 real) para provar que renderização/endereço vazio ou só espaços não iniciam sessão e que um clique com URL HTTPS envia a URL aparada. A execução #1636 falhou somente no rustfmt antes de compilar; a correção foi aplicada e CI #1637 estava em execução na última consulta. O teste continua NOT_VERIFIED até CI concluir.
4. **Lifecycle/cancelamento:** o adapter inicia uma thread e não retém um handle de encerramento no chamador. A limpeza é tentada ao terminar a janela; retenção de arquivos locked é reportada e permanece no perfil protegido. Não há evidência automatizada de shutdown, remoção, repetição segura ou recuperação após crash.
5. **Escopo Browser:** não foi comprovada política completa para navegação por domínio, sub-recurso, download/upload controlado, autenticação e cookies. As opções atuais negam downloads e permissões; isso é um limite seguro, não uma implementação desses fluxos.
6. **Teste de sistema:** nenhuma prova de que o WebView2 Runtime requerido está instalado/funcional em cada runner Windows ou em Windows 10 22H2.
7. **Integração de CI:** a validação existente da janela principal não basta para comprovar a sessão Browser. Um smoke próprio deve abrir a janela separada em profile efêmero, confirmar o alvo e a política, exercitar o fechamento e verificar cleanup/ACL.

## Validação conhecida

- Testes de Application e unit tests da policy constam nos módulos, mas os resultados atuais de execução precisam ser associados a CI posterior ao HEAD relevante.
- PR #24 e CI #1637: teste GPUI de intenção explícita ainda em validação; o resultado deve ser consultado antes de qualquer promoção de estado.
- PR #23 e CI #1634: correção do download/hash WebView2 ainda em validação; a correção precisa provar fallback NuGet e a assinatura/arquitetura continuarem válidas em x64 e ARM64.
- Nenhuma CI observada até aqui abre a janela WebView2 independente. Não declarar Browser end-to-end PASS.
- O PASS 7/7 anterior de M0012 refere-se somente ao slice MCP delimitado; não significa que FR-014 Browser esteja concluído.

## Próximos gates técnicos

1. Obter CI verde do PR #24 para Rustfmt, Clippy, compilação e execução do novo teste GPUI nos dois targets Windows.
2. Obter CI do PR #23 validando download e verificação criptográfica da package WebView2 nos dois ambientes; investigar qualquer falha em vez de ignorar hash ou assinatura.
3. Adicionar smoke Windows dedicado para a janela WebView2 separada, sem usar perfil/cookies pessoais: abertura explícita, confirmação do HWND/título correto, captura, navegação inicial segura, fechamento, cleanup e auditoria ACL.
4. Projetar enforcement DNS para **todos** os requests relevantes (top-level e sub-recursos), com resolução validada, pinning ao socket e testes de rebinding/redirect; não relaxar a policy por indisponibilidade.
5. Validar timeout/cancelamento, crash e cleanup sem deixar diretório inseguro.
6. Atualizar AC-M0012/FR-014 e a prontidão somente após evidência reproduzível e revisão independente.

## Decisões e limites preservados

- FR-014 continua Must; nenhum requisito foi removido ou rebaixado.
- CR-0001 permanece `DRAFT — AWAITING HUMAN DECISION`; esta revisão não a aprova nem escolhe seu resultado.
- Browser pessoal, cookies pessoais, OAuth/bearer, credenciais reais, downloads e uploads não estão habilitados.
- Não habilitar `tools/call`, `resources/read`, STDIO/child process ou grants Sensitive/Destructive.
- M0012 permanece `IN_PROGRESS / NOT_READY_FOR_DONE`. Não marcar ACs do Browser PASS com base apenas em inspeção estática.
