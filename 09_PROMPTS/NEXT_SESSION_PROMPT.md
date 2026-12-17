# PROMPT DE CONTINUIDADE — CAPRI / M0007

Repo de destino: https://github.com/lmacrifilho-prog/Capri  
Main integrada: 215d5e761eddf0e38ccab12f35755905bec025b1  
Missão ativa: M0007 — Configuração e ciclo de vida dos provedores.  
Branch: mission/M0007-provider-configuration-lifecycle  
PR #5: https://github.com/lmacrifilho-prog/Capri/pull/5 (Draft; não mesclar enquanto algum AC estiver NOT_VERIFIED).

## M0006 concluída

PR #1 merged; merge commit 215d5e761eddf0e38ccab12f35755905bec025b1. CI de PR run #11 SUCCESS em 3bbd163b1617d45f4944775294a5bb89c8bb09db; CI pós-merge run #12 SUCCESS em 215d5e761eddf0e38ccab12f35755905bec025b1. GUI smoke completo está no run #11; no run #12 o GUI foi skipped conforme condição do evento push. Cinco PNGs e métricas inspecionados; SHA-256 do ZIP 40dcf2c75149dcaf4e6a2c183c6121b482525a39416aca854d6d79cdece8c428.

## Progresso M0007

- Tipos de domínio, validação endpoint HTTPS/loopback, catálogo vazio e capabilities Unknown.
- ProviderSetupService fail-closed; perfil continua AwaitingConnectionTest até evidência de conexão.
- Serviços de configuração/conectividade e erros tipados/sanitizados.
- Adapter SQLite concreto SqliteProviderProfileRepository: migration versionada/checksum, save/list/find/disable/delete e testes de persistência de arquivo após reabrir, duplicidade, desativação/exclusão e dados inválidos.
- Adapter SQLite ainda NÃO está composto no ApplicationRuntime; LocalAppData path privado e ACL ainda não demonstrados.
- Adapter Windows Credential Manager implementado com escopo explícito; buffers Zeroizing, limite 2560 bytes, sem fallback plaintext. Teste Session sintético passou na CI; Persist em produção segue OPEN.
- ProviderConnectionAdapter ainda não tem implementação HTTP concreta; testes de conexão usam fake; nenhum worker/runtime integrado.
- Tela Provedores GPUI apresenta estado vazio/decisões pendentes, mas não integra CRUD ou serviços.
- Runs #114/#115 SUCCESS no HEAD 94380c6036ec4d80fcdfc4f563446f0b9598b04e.
- Run #152 SUCCESS no HEAD de código 11c6dfbe09d3c597a7c601243914a9dbad2a32cf, evento pull_request, jobs Windows x64 e Windows 11 GUI smoke SUCCESS. Artifact ID 17054624766, SHA-256 a5d989770ae99f1597c3891ec978bca90ae5e4be719c226abaf235bfb2be4cb5; seis PNGs e métricas inspecionados individualmente.
- Registros reconciliados: PROJECT_STATE.md, CURRENT_CONTEXT.md, MISSION_BOARD.md, RISK_REGISTER.md, M0007 mission, PROVIDER_GATEWAY_IMPLEMENTATION.md e AC-M0007-02.md.
- Alterações documentais posteriores ao run #152 precisam de CI correspondente no HEAD atual; não reutilizar sucesso de SHA anterior.
- Limitações do smoke gráfico: Windows 11 Enterprise ARM64 com aplicação x64 emulada; não demonstra Windows x64 nativo nem Windows 10 22H2. DPI 96 e ForegroundActivationGranted=False; não prova teclado físico/leitor de tela integral.

## Critérios e decisões

M0007 permanece IN_PROGRESS, 0/6 AC PASS; PR #5 continua Draft.

- PD-M0002-01: provider/model nominal 1.0, endpoint/API, custos/privacidade e capabilities continuam OPEN. Não preencher o catálogo por inferência.
- ADR-CAPRI-013: Credential Manager está aprovado como SecretStore, mas o escopo CREDENTIALW.Persist Session/LocalMachine/Enterprise continua OPEN.
- AC-02 agora reconhece SQLite implementado, mas continua NOT_VERIFIED por falta de composição runtime, path/ACL demonstrados, UI CRUD e testes de integração ponta a ponta.
- AC-01, 03, 04, 05 e 06 permanecem NOT_VERIFIED até seus gates específicos. A CI verde não promove AC automaticamente.
- Não armazenar credenciais em config/log/export nem fallback plaintext.

## Próximos trabalhos

1. Confirmar CI no HEAD atual da PR #5 e evitar cancelamentos: estabilizar documentos na branch antes de novos commits; inspecionar jobs, etapas, logs e artefatos da última run.
2. Auditar contratos de composição ApplicationRuntime e construir worker/queue para I/O fora da thread GPUI, com timeout/cancelamento reais.
3. Compor SQLite/SecretStore apenas após caminho privado LocalAppData/ACL, Persist e política de storage estarem decididos e testáveis.
4. Integrar GPUI CRUD/lifecycle com estado AwaitingConnectionTest, sem ativar perfil prematuramente.
5. Implementar adapter HTTP e servidor simulado para contract tests quando provider/model for aprovado; incluir auth, rate limit, DNS/TLS, timeout, cancelamento e sanitização.
6. Auditar logs/config/export para provar ausência de segredo.
7. Criar evidências AC-01..AC-06 e promover individualmente para PASS apenas quando requisitos forem comprovados.

Não declarar M0007 concluída enquanto houver AC não verificado. Não mesclar PR #5 sem gate explícito e DoD completo. Não afirmar observação do working tree local do usuário.