# PROMPT DE CONTINUIDADE — CAPRI / M0007

Repo de destino: https://github.com/lmacrifilho-prog/Capri  
Main integrada: 215d5e761eddf0e38ccab12f35755905bec025b1  
Missão ativa: M0007 — Configuração e ciclo de vida dos provedores.  
Branch: mission/M0007-provider-configuration-lifecycle  
PR #5: https://github.com/lmacrifilho-prog/Capri/pull/5 (Draft; não mesclar enquanto algum AC estiver NOT_VERIFIED).

## M0006 concluída
PR #1 merged; merge commit 215d5e761eddf0e38ccab12f35755905bec025b1. CI de PR run #11 SUCCESS em 3bbd163b1617d45f4944775294a5bb89c8bb09db; CI pós-merge run #12 SUCCESS em 215d5e761eddf0e38ccab12f35755905bec025b1. GUI smoke completo está no run #11; no run #12 o GUI foi skipped conforme condição do evento push. Cinco PNGs e metrics inspecionados; SHA-256 do ZIP 40dcf2c75149dcaf4e6a2c183c6121b482525a39416aca854d6d79cdece8c428. Limites ARM64/x64 emulado, sem Win10/x64 nativo, DPI 96 e Win32 PostMessage documentados.

## Progresso parcial M0007
- Tipos de domínio e catálogo vazio.
- Endpoint HTTPS; HTTP restrito a loopback.
- Capabilities Unknown por padrão.
- Serviço de configuração fail-closed com validação prévia e perfil AwaitingConnectionTest.
- Erros tipados com mensagens estáticas e sanitizadas.
- Porta SecretStore e adapter Windows Credential Manager inicial com persistência explicitamente escolhida.
- Testes determinísticos com fakes.
- PR #5 permanece Draft, 0/6 AC PASS até conclusão e evidência integral.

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
