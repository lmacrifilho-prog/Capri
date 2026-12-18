# Revisão de dependências e lockfile — M0007

**Data:** 2026-12-18  
**Branch:** fix/M0007-connect-error-and-profile-lifecycle  
**Lockfile:** Cargo.lock — commit validado pela CI #425, HEAD 3a7b05a647b5d0cec593c81d6a3a524e001f186d.

## Método e resultado

Foi comparado o diff de Cargo.toml e Cargo.lock contra main, identificados os pacotes diretos introduzidos pela M0007 e os novos pacotes transitivos adicionados ao lockfile. As versões diretas estão fixadas por requisito exato (=) e o lockfile contém checksums. A CI usa --locked nos testes/build; a validação x64 também executa inspeção da árvore de dependências.

A seleção tem justificativa funcional: SQLite local para metadados/evidência; URL para validação estrita de endpoint; serde_json para protocolo local Ollama; Credential Manager para segredos Windows; ACL guard e resolução de diretórios privados para proteger o storage; zeroize para limpar buffers secretos.

## Dependências diretas adicionadas

| Crate | Versão fixa | Licença declarada | Uso |
|---|---:|---|---|
| rusqlite | 0.44.0 | MIT | Persistência SQLite; feature bundled |
| serde_json | 1.0.157 | MIT OR Apache-2.0 | Protocolo JSON local do Ollama |
| url | 2.5.9 | MIT OR Apache-2.0 | Parsing/validação de endpoints |
| keyring-core | 1.1.0 | MIT OR Apache-2.0 | Abstração de credenciais Windows |
| windows-native-keyring-store | 1.1.0 | MIT OR Apache-2.0 | Backend Windows Credential Manager; default features desabilitados |
| seaworthy-fsguard | 1.0.0 | MIT OR Apache-2.0 | Auditoria de ACL e diretórios privados; comportamento fail-closed |
| win-desktop-utils | 0.5.7 | Apache-2.0 OR MIT | Resolução de diretório de aplicação no Windows; feature paths somente |
| zeroize | 1.9.2 | MIT OR Apache-2.0 | Limpeza de buffers de credenciais |

## Novos pacotes no lockfile associados à persistência

| Crate | Versão | Finalidade |
|---|---:|---|
| libsqlite3-sys | 0.41.0 | Binding SQLite usado por rusqlite; build bundled |
| fallible-iterator | 0.3.0 | Iteradores fallible da camada SQLite |
| fallible-streaming-iterator | 0.1.9 | Iteradores streaming fallible da camada SQLite |
| vcpkg | 0.2.15 | Helper de build/discovery usado pelo ecossistema nativo |

SQLite bundled referenciado no lockfile é SQLite 3.55.0; o código SQLite original é de domínio público. Os manifests dos crates indicam licenças permissivas MIT e/ou Apache-2.0 para os itens listados. Os avisos/licenças específicos de pacotes devem permanecer preservados na distribuição conforme os manifests upstream.

## Segurança e advisories conhecidos

- serde_json 1.0.157 está na versão corrigida para RUSTSEC-2026-0649 e RUSTSEC-2026-0650 (ambos fixados em 1.0.157); o projeto não ativa o recurso raw_value.
- O lockfile fixa também dependências transitivas e checksums. Não há wildcard nas dependências diretas introduzidas.
- O uso de windows-native-keyring-store desativa default features e usa somente o backend Windows necessário; a feature opcional search não foi habilitada.
- seaworthy-fsguard é dependência nativa Windows e está limitada ao código de storage privado/ACL; falhas não fazem fallback para permissões amplas.

## Limites da revisão

- Esta foi uma revisão manual focada em dependências diretas novas e nos pacotes transitivos novos associados ao diff do lockfile.
- Não foram executados cargo audit, cargo deny, cargo vet ou geração de SBOM. Portanto não se declara auditoria automática de todas as dependências transitivas do workspace.
- Não foi feito teste de instalação/distribuição de terceiros nem coleta de avisos de licença finais de um pacote de release.
- Auditoria ampla de supply chain, advisories, licenças transitivas e SBOM está no gate de M0017/distribuição, não é afirmada como concluída por esta ficha.

## Fontes upstream consultadas

- rusqlite 0.44.0: https://crates.io/crates/rusqlite/0.44.0
- libsqlite3-sys 0.41.0: https://crates.io/crates/libsqlite3-sys/0.41.0
- serde_json 1.0.157: https://crates.io/crates/serde_json/1.0.157
- RUSTSEC-2026-0650 (patched >=1.0.157): https://rustsec.org/advisories/RUSTSEC-2026-0650
- RUSTSEC-2026-0649 (patched >=1.0.157): https://rustsec.org/advisories/RUSTSEC-2026-0649
- url 2.5.9: https://crates.io/crates/url/2.5.9
- keyring-core 1.1.0: https://docs.rs/keyring-core/1.1.0
- windows-native-keyring-store 1.1.0: https://docs.rs/windows-native-keyring-store/1.1.0
- seaworthy-fsguard 1.0.0: https://crates.io/crates/seaworthy-fsguard/1.0.0
- win-desktop-utils 0.5.7: https://docs.rs/win-desktop-utils/0.5.7
- zeroize 1.9.2: https://crates.io/crates/zeroize/1.9.2
- vcpkg 0.2.15: https://docs.rs/vcpkg/0.2.15

Conclusão: versões, finalidades e licenças declaradas das dependências diretas novas e dos pacotes transitivos recém-introduzidos foram revisadas manualmente; o lockfile está fixado e CI com --locked passou. A auditoria automática completa de todo o grafo continua pendente para M0017.
