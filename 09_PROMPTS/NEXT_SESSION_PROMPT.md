# PROMPT DE CONTINUIDADE — CAPRI / M0007

Repo de destino: https://github.com/lmacrifilho-prog/Capri  
Main integrada: 215d5e761eddf0e38ccab12f35755905bec025b1  
Missão ativa: M0007 — Configuração e ciclo de vida dos provedores.  
Branch: mission/M0007-provider-configuration-lifecycle  
PR #5: https://github.com/lmacrifilho-prog/Capri/pull/5 (Draft; não mesclar enquanto algum AC estiver NOT_VERIFIED).

## M0006 concluída
PR #1 merged; merge commit 215d5e761eddf0e38ccab12f35755905bec025b1. CI de PR run #11 SUCCESS em 3bbd163b1617d45f4944775294a5bb89c8bb09db; CI pós-merge run #12 SUCCESS em 215d5e761eddf0e38ccab12f35755905bec025b1. GUI smoke completo está no run #11; no run #12 o GUI foi skipped conforme condição do evento push. Cinco PNGs e metrics inspecionados; SHA-256 do ZIP 40dcf2c75149dcaf4e6a2c183c6121b482525a39416aca854d6d79cdece8c428. Limites ARM64/x64 emulado, sem Win10/x64 nativo, DPI 96 e Win32 PostMessage documentados.

## Progresso parcial M0007 e validação atual

- Tipos de domínio, endpoint seguro, catálogo vazio e capabilities Unknown por padrão.
- Serviço de configuração fail-closed; perfil permanece AwaitingConnectionTest até evidência operacional.
- Erros tipados/sanitizados, porta SecretStore e adapter Windows Credential Manager com persistência explícita.
- Commit de correção de rustfmt e HEAD de código validado: `94380c6036ec4d80fcdfc4f563446f0b9598b04e`.
- Run #114 (push) SUCCESS no mesmo HEAD; GUI foi SKIPPED por condição de evento.
- Run #115 (pull_request) SUCCESS no mesmo HEAD; Windows x64 e Windows 11 GUI smoke SUCCESS.
- Testes no #115: 28 aplicação, 15 desktop/GPUI, 11 domínio e 3 infraestrutura; lifecycle round-trip do Credential Manager passou com segredo sintético e escopo Session no runner Windows x64.
- Artefato #115: ID `17052542527`, seis PNGs e métricas inspecionados individualmente; SHA-256 `46ae683e99581a72b60d5dcbe5242a1fd39c693db2df4ea665df691bae742e5d`.
- Evidência detalhada: `07_STATE/EVIDENCE/M0007/CI-RUN-114-115-2026-12-16.md`.
- M0007 permanece IN_PROGRESS, 0/6 AC PASS; PR #5 continua Draft.
## Decisões que não devem ser presumidas
- PD-M0002-01: provider/model nominal 1.0 permanece OPEN.
- Persistência do Credential Manager Session/Local/Enterprise permanece OPEN.
- Não reutilizar preferências históricas ou modelos instalados localmente como aprovação de produto.
- Não armazenar credenciais em config/log/export ou em fallback plaintext.

## Próximos trabalhos
1. Verificar os jobs CI no HEAD exato da PR #5; corrigir todas as falhas de fmt, Clippy, build, testes e GUI smoke.
2. Revisar o provider gateway e fortalecer os testes de domínio e segurança.
3. Definir registro/versionamento verificável de capabilities; não cadastrar modelo sem decisão e documentação oficial.
4. Implementar repositório durável de perfis conforme as decisões aprovadas de storage e a missão de storage.
5. Implementar fluxo UI cadastro/validação/teste/ativação/desativação/remoção sem bloquear a thread GPUI.
6. Implementar contrato de teste de conexão com timeout e cancelamento reais, classificação de falhas e redaction.
7. Validar o Windows Credential Manager em um ambiente Windows apropriado, após decisão de Persist; não usar segredos reais em CI.
8. Criar evidências AC-01..AC-06 e só promover individualmente para PASS quando todos os requisitos forem demonstrados.

Não declarar M0007 concluída enquanto houver qualquer AC não verificado. Não mesclar PR #5 sem novo gate explícito e DoD completo. Não afirmar observação do working tree local do usuário.
