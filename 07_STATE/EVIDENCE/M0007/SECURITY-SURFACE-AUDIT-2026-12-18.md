# M0007 — Auditoria estática das superfícies de segredo

**Data:** 2026-12-18 (America/Sao_Paulo)  
**HEAD auditado:** `9cdce3e3228bb24ff669dd5f1cc36f8061666eff`  
**Estado:** evidência parcial; AC-M0007-03 permanece `NOT_VERIFIED`.

## Escopo e método

Foram inspecionados os 16 arquivos de código/configuração sob `apps/` e `crates/` com extensões `.rs`, `.toml`, `.ps1`, `.yml`, `.yaml` e `.json` existentes no HEAD informado. A busca estática procurou chamadas de logging, macros de saída, export/import, backup, telemetria, crash dump, diagnóstico, serialização, cabeçalhos Authorization/Bearer e referências a segredos/credenciais. Também foram lidos `SECURITY_RULES.md`, `RECOVERY_AND_BACKUP.md`, o entry point Windows e as implementações de domínio, Application, SQLite e Credential Manager.

Esta inspeção é uma análise do código presente no repositório; não é uma prova de ausência de recursos introduzidos por dependências externas, mecanismos do sistema operacional ou código fora do escopo listado.

## Resultados observados

1. **Logs:** não há dependência direta `tracing`/`log` nem chamadas/macros de logging nos arquivos runtime inspecionados. Não há rotina própria de log de provider ou credenciais.
2. **Export/import:** não foi encontrada implementação de exportação/importação de perfis ou de credenciais.
3. **Backup:** `03_ARCHITECTURE/RECOVERY_AND_BACKUP.md` define requisitos e testes futuros; o adaptador SQLite declara que não escolhe política de backup. Não existe rotina de backup de perfis implementada no escopo inspecionado.
4. **Telemetria e crash dumps:** não foram encontradas rotinas de telemetria ou captura/serialização de crash dumps no código runtime inspecionado. Isso não prova que o Windows ou ferramentas externas não capturem memória do processo.
5. **Configuração persistida:** SQLite grava `SecretReference` opaca, não os bytes da credencial. A referência não é o valor da credencial. `ProviderProfileSummary` exclui endpoint e referência; `SecretReference::Debug`, `ProviderEndpoint::Debug` e `ProviderProfile::Debug` redigem valores sensíveis.
6. **Cofre:** `WindowsSecretStore` não possui fallback para arquivo/plaintext, recebe o escopo de persistência explicitamente e usa `Zeroizing` ao recuperar material. O teste existente usa `Session` apenas para fixture efêmera e não define Persist de produção.
7. **Runtime atual:** o fluxo aprovado é Ollama local sem autenticação; o adapter recusa credenciais inesperadas. O runtime Application injeta `NoSecretStore` nos casos de uso atuais. O `WindowsSecretStore` ainda não está composto para providers autenticados.

## Limites não demonstrados

- A subdecisão `CREDENTIALW.Persist` (Session/LocalMachine/Enterprise) permanece OPEN em ADR-CAPRI-013. Não foi escolhida nem aplicada uma política de produção.
- Não foi possível auditar logs, exportações, backups, telemetria ou crash dumps de recursos que ainda não existem no runtime.
- Não foi demonstrado comportamento de dumps do sistema operacional, ferramentas de terceiros, memória de processo após falha ou restauração de backup.
- Providers autenticados não estão habilitados no runtime aprovado; habilitá-los exigirá decisão explícita sobre Persist e nova validação.

## Próxima evidência automatizada

O teste `credential_material_is_used_from_the_vault_but_never_persisted_or_debugged` foi acrescentado para gravar segredo sintético no Windows Credential Manager, salvar perfil com a referência opaca em SQLite, fechar/reabrir o banco, examinar seus bytes e verificar as representações Debug. A execução está pendente na CI [#50203053330](https://github.com/lmacrifilho-prog/Capri/actions/runs/50203053330).

O teste `invalid_configuration_does_not_overwrite_existing_profile_after_reopen` também foi acrescentado para validar rollback de configuração inválida em banco SQLite persistente; sua execução está pendente na mesma CI.

**Conclusão:** esta auditoria reduz a incerteza sobre as superfícies atualmente implementadas, mas não fecha AC-M0007-03. Manter `NOT_VERIFIED` até a CI passar e a decisão de Persist/escopo de providers autenticados ser resolvida antes de aceitar o adapter de credenciais.
