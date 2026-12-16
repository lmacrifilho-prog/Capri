# Contexto atual da Capri — M0007

**Atualizado:** 2026-12-16 (America/Sao_Paulo)  
**Repo:** https://github.com/lmacrifilho-prog/Capri  
**Main:** 215d5e761eddf0e38ccab12f35755905bec025b1  
**Branch ativa:** mission/M0007-provider-configuration-lifecycle  
**PR:** #5 Draft — https://github.com/lmacrifilho-prog/Capri/pull/5  
**M0006:** DONE, PR #1 merged.  
**M0007:** IN_PROGRESS; 0/6 AC PASS.

## Implementado parcialmente
- Tipos ProviderId, ModelId, ProfileId, SecretReference, ProviderEndpoint.
- Catálogo vazio por padrão e capabilities Unknown.
- Regras locais para HTTPS e HTTP loopback.
- Serviço de configuração fail-closed: par não catalogado, adapter divergente, segredo ausente/inacessível, API revision/capability mismatch não cria perfil.
- Perfil criado permanece AwaitingConnectionTest.
- Falhas classificadas em autenticação, autorização, rate limit, rede, timeout, provider, validação, cancelamento, capability e falha interna.
- Porta SecretStore com contains/store/with_secret/delete.
- Adapter Windows Credential Manager exige CredentialPersistence explícito; opções Session, LocalMachine e Enterprise; nenhum Default.
- Referência opaca tem Debug redigido; buffers lidos pelo adapter usam Zeroizing; operações são serializadas dentro do processo.

## CI e correções
PR #5 tem CI em andamento/recorrência de execução por commits sequenciais. Rounds #29 e #31 falharam em cargo fmt --check antes de compilação, sem evidência de falha funcional. A formatação foi aplicada em commits subsequentes; comparar sempre run head SHA com o SHA atual da PR. PR continua Draft.

## Bloqueios para concluir
1. PD-M0002-01: provider/model de 1.0, endpoint/API e capabilities sem aprovação.
2. ADR-CAPRI-013: escopo de persistência Credential Manager não decidido.
3. Ainda falta repositório durável para perfis e política aprovada de armazenamento.
4. Ainda falta integração UI de cadastro, teste, habilitação, desabilitação, edição e remoção.
5. Ainda faltam adaptadores de provider, teste real de conectividade, timeout/cancelamento de transporte e contract tests completos.
6. Necessário validar Credential Manager em Windows real apropriado, sem segredo de produção.

## Limitações de M0006
A validação gráfica registrada usou runner Windows 11 Enterprise ARM64 e aplicação x64 emulada. Não comprova Windows x64 nativo nem Windows 10 22H2. DPI físico 96; escala 1,5× apenas simulada. Smoke Win32 não comprova teclado físico nem leitor de tela completo.
