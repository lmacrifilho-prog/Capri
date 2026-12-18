# M0007 — Auditoria das superfícies de segredo

**Data:** 2026-12-18 (America/Sao_Paulo)  
**HEAD funcional validado:** `c7e78a2e576440c482e3ecfebc5071e87b670ff5`.  
**CI:** [#423 — SUCCESS, 2/2 jobs](https://github.com/lmacrifilho-prog/Capri/actions/runs/50291432430).  
**Estado:** auditoria concluída para o escopo do AC-M0007-03.

## Escopo e método

Foram examinados os contratos de segurança, ADR-CAPRI-013, entry point Windows, domínio de perfis, Application, SQLite, adapter Ollama, Windows Credential Manager, view GPUI e módulo de integração GPUI. Foi feita varredura dos 13 arquivos Rust de runtime/teste sob `apps/capri-desktop/src` e `crates/**/src` para chamadas de logging, macros de console, referências a export/import, serialização e uso de segredos.

A busca é estática e delimitada ao código versionado do aplicativo. Não pretende provar ausência de coleta externa, comportamento interno de dependências, logs do sistema operacional, ferramentas de terceiros ou dumps externos.

## Resultados

1. **Logs de aplicação:** os 13 arquivos Rust varridos não contêm chamadas diretas `log::`, `tracing::` ou macros de logging/console. Nenhuma dessas interfaces recebe material de credencial.
2. **Export/import:** não foi encontrada rota/função de exportação ou importação de perfis/credenciais.
3. **Serialização:** o uso de `serde_json` encontrado é do protocolo HTTP do adapter Ollama. Tipos de perfil, referência e credencial não derivam `Serialize`; não há serialização de configuração para export.
4. **Banco/configuração:** SQLite guarda metadados, endpoint e `secret_reference`; não contém CredentialBlob. O teste de integração escreve segredo sintético no Credential Manager, salva o perfil, reabre o banco e procura os bytes exatos do segredo.
5. **Apresentação/diagnóstico:** `ProviderProfileSummary` exclui endpoint e referência. Debug de perfil, endpoint, referência e cofre é redigido; o teste confirma ausência do segredo, referência e endpoint nas projeções verificadas.
6. **Cofre/persistência:** Windows Credential Manager é o backend. O material recuperado usa `Zeroizing`; DEC-014 aprova LocalMachine e a fábrica `for_provider_credentials()` escolhe `Local`; não há fallback plaintext.
7. **Runtime 1.0:** o provider autorizado é Ollama local sem autenticação; o adapter recusa credenciais inesperadas e a composição injeta `NoSecretStore`. Nenhum provider autenticado está habilitado.
8. **Endpoint:** embora o tipo genérico armazene URL como metadado, o adapter Ollama exige HTTP loopback e path raiz/vazio. `parse_local_endpoint` rejeita `/api` e qualquer path antes de I/O; `ProviderSetupService` só persiste após validação do adapter. O teste `remote_and_https_endpoints_are_rejected_before_network_access` cobre endpoint loopback com path rejeitado.

## Decisão de persistência aprovada (DEC-014)

`CRED_PERSIST_LOCAL_MACHINE` está aprovado para futuros providers autenticados. O modificador `Local` do `windows-native-keyring-store 1.1.0` representa esse escopo: sessões futuras do mesmo usuário no mesmo computador, sem roaming. A aprovação não liga o cofre ao runtime Ollama atual.

## Evidência CI

[CI #423](https://github.com/lmacrifilho-prog/Capri/actions/runs/50291432430), HEAD `c7e78a2e576440c482e3ecfebc5071e87b670ff5`, executou com SUCCESS em Windows x64 MSVC e Windows 11 Enterprise ARM64. Nos dois runners passaram:
- `approved_provider_credential_factory_uses_local_machine_persistence`;
- `credential_material_is_used_from_the_vault_but_never_persisted_or_debugged`;
- `invalid_configuration_does_not_overwrite_existing_profile_after_reopen`;
- `provider_profile_lifecycle_runs_through_gpui_view_and_persistent_runtime`.

Cada runner concluiu 33 testes Application, 18 Desktop/GPUI, 2 Desktop startup, 15 Domain e 34 Infrastructure, todos sem falhas. Rustfmt, Clippy `-D warnings`, build release e smoke nativo passaram. O runner Win11 publicou artefato gráfico #17223799813 com seis imagens/capturas; a janela fechou com ExitCode 0. O runner x64 também encerrou o processo com ExitCode 0.

## Limites e conclusão

O teste usa segredo sintético e uma segunda instância do cofre no mesmo contexto de usuário; não executa logoff/login físico ou reinício do Windows. Esses testes permanecem validação de plataforma pré-release, não condição do AC de não exposição. A varredura não cobre logs internos de dependências, logs do SO, programas externos de dump ou memória residual após falha. Não há export/import, backup de credenciais, telemetria própria ou crash dump implementado no runtime inspecionado.

**Conclusão:** para o código do aplicativo e o provider atualmente habilitado, não há caminho de aplicação identificado para registrar/exportar o material da credencial ou persistir seu valor em configuração plaintext. O CredentialBlob fica no cofre; SQLite mantém somente referência opaca. **AC-M0007-03: PASS.**
