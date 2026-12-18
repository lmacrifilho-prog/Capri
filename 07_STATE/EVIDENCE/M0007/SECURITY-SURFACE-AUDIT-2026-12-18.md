# M0007 — Auditoria das superfícies de segredo

**Data:** 2026-12-18 (America/Sao_Paulo)  
**HEAD de código auditado:** `8cec1e7d83ca83d65db85fe6ad5e737cb0e5e81b`.  
**Estado:** evidência parcial; CI #422 em execução; política `CREDENTIALW.Persist = LocalMachine` aprovada pela DEC-014.

## Escopo e método

Foram lidos os contratos de segurança, o ADR-CAPRI-013, o entry point Windows, o domínio de perfis, Application, SQLite, adapter Ollama, Windows Credential Manager, a view GPUI e o novo módulo de integração GPUI. Foi feita varredura dos 13 arquivos Rust de runtime/teste sob `apps/capri-desktop/src` e `crates/**/src` para chamadas de logging, macros de console, referências a export/import, serialização e uso de segredos.

A busca é estática e delimitada ao código presente no repositório; não prova ausência de coleta externa, comportamento de dependências, dumps do sistema operacional ou ferramentas de terceiros.

## Resultados

1. **Logs de aplicação:** os 13 arquivos Rust varridos não contêm chamadas diretas `log::`, `tracing::` ou macros de logging/console. Dependências transitivas podem ter logging interno, mas o Capri não registra o material de credencial por essas interfaces.
2. **Export/import:** não foi encontrada rota/função de exportação ou importação de perfis/credenciais.
3. **Serialização:** o uso de `serde_json` encontrado é do protocolo HTTP do adapter Ollama. Tipos de perfil, referência e credencial não derivam `Serialize` e não existe serialização de configuração para export.
4. **Banco/configuração:** SQLite contém metadados, endpoint e `secret_reference`; não contém o CredentialBlob. O novo teste de integração grava segredo sintético no Credential Manager, salva perfil em SQLite, reabre o arquivo e procura os bytes exatos do segredo. A referência opaca é armazenada, não o valor da credencial.
5. **Apresentação/diagnóstico:** `ProviderProfileSummary` exclui endpoint e referência. Debug de perfil, endpoint e referência é redigido. O teste novo também verifica Debug do cofre e a projeção da UI.
6. **Cofre:** Windows Credential Manager é o backend implementado. O material recuperado usa `Zeroizing`; DEC-014 aprova LocalMachine e a fábrica `for_provider_credentials()` escolhe `Local`; não há fallback plaintext.
7. **Runtime 1.0:** o provider autorizado é Ollama local sem autenticação e o adapter recusa credenciais inesperadas. A composição atual injeta `NoSecretStore`; credenciais de providers autenticados ainda não estão habilitadas.

## Limite do endpoint em texto

A tabela SQLite contém a URL de endpoint como metadado. O parser rejeita user-info, query e fragmento, mas o path é metadado e não é criptografado. O provider atualmente suportado usa apenas `http://127.0.0.1:11434`; não há token no endpoint. Qualquer provider remoto futuro deve transportar credenciais exclusivamente por `SecretReference`/Credential Manager e nunca embutir segredo em host/path/query.

## Decisão de persistência aprovada (DEC-014)

Microsoft documenta:
- `CRED_PERSIST_SESSION`: vida da sessão de logon atual; desaparece no logoff.
- `CRED_PERSIST_LOCAL_MACHINE`: sessões futuras do mesmo usuário no mesmo computador; não é compartilhada com outros computadores.
- `CRED_PERSIST_ENTERPRISE`: pode acompanhar o usuário a outros computadores quando há estado/perfil móvel; caso contrário pode persistir localmente.

Fontes oficiais: [CREDENTIALW](https://learn.microsoft.com/en-us/windows/win32/api/wincred/ns-wincred-credentialw) e [CredGetSessionTypes](https://learn.microsoft.com/en-us/windows/win32/api/wincred/nf-wincred-credgetsessiontypes).

LocalMachine foi aprovado pelo usuário. A fábrica de provider mapeia para `Local` no `windows-native-keyring-store 1.1.0`, que representa `CRED_PERSIST_LOCAL_MACHINE`. O teste de integração usa essa política e lê a credencial por uma segunda instância do cofre. Session permanece apenas como fixture efêmera do teste legado. Providers autenticados seguem desabilitados até integração específica no runtime e validação de plataforma.

## Próxima evidência automatizada

CI [#422](https://github.com/lmacrifilho-prog/Capri/actions/runs/50291309487), HEAD `8cec1e7d83ca83d65db85fe6ad5e737cb0e5e81b`, inclui:
- `credential_material_is_used_from_the_vault_but_never_persisted_or_debugged`;
- `invalid_configuration_does_not_overwrite_existing_profile_after_reopen`;
- `provider_profile_lifecycle_runs_through_gpui_view_and_persistent_runtime`.

**Conclusão atual:** a implementação impede que o valor da credencial entre no SQLite, Debug ou DTO de apresentação no escopo testado, e a varredura não encontrou logs/export de perfis. A política LocalMachine está aprovada; o teste ainda precisa passar na CI. Providers autenticados permanecem desabilitados até integração e validação próprias.
