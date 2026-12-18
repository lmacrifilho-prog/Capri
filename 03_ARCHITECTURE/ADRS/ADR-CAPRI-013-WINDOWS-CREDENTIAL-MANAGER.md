# ADR-CAPRI-013 — Windows Credential Manager para credenciais de provider

- Estado: APPROVED — escolha do SecretStore no âmbito técnico de M0003.
- Subdecisão: `CREDENTIALW.Persist = CRED_PERSIST_LOCAL_MACHINE` — APPROVED pelo usuário em 2026-12-18; não usar Session ou Enterprise como política de provider.
- Data: 2026-12-14; esclarecimento de revisão: 2026-12-15.
- Responsáveis/aprovador: Engenharia Capri.
- Missões relacionadas: M0003, M0004, M0007, M0017.

## Contexto e problema

Tokens e API keys não podem ficar em configuração comum, banco, logs, export ou prompts. A aplicação é desktop local e Windows é a plataforma aprovada.

## Drivers

NFR-002, SECURITY_RULES, menor privilégio, segregação de credenciais e revogação.

## Opções consideradas

### A — Secret em SQLite/config
Não aceitável: mistura segredo e dados comuns e aumenta exposição por cópia/export/diagnóstico.

### B — Windows Credential Manager Generic Credentials
Armazenamento por usuário do Windows, com API oficial para escrita/consulta/remoção.

### C — DPAPI custom vault
Oferece primitives de proteção, mas exigiria design adicional de armazenamento, rotação, formato e recovery de chave.

## Decisão

Adotar Windows Credential Manager Generic Credentials como SecretStore de referência para credenciais de provider na matriz Windows. Persistência comum guarda apenas SecretReference opaca, nunca o valor.

CredWriteW/CREDENTIALW documentam limite de CredentialBlob de 2.560 bytes. Secret acima desse limite ou falha de API resulta em erro explícito e fail-closed. É proibido fallback para plaintext, registry ou arquivo de configuração.

## Subdecisão aprovada — campo Persist

- **Decisão:** usar `CRED_PERSIST_LOCAL_MACHINE` para futuras credenciais de providers autenticados.
- **Aprovação:** usuário aprovou expressamente esta opção em 2026-12-18: “Aprovo.”
- **Mapeamento do wrapper:** `windows-native-keyring-store = 1.1.0` representa `CRED_PERSIST_LOCAL_MACHINE` pelo modificador `persistence = "Local"`. O código usa `CredentialPersistence::LocalMachine` e a fábrica explícita `WindowsSecretStore::for_provider_credentials()`; não há valor `Default`.
- **Semântica:** disponível em sessões de logon futuras do mesmo usuário no mesmo computador; não é compartilhada com outro usuário nem com outros computadores. Roaming não está habilitado.
- **Fronteira de ativação:** a fábrica codifica a política, mas o runtime 1.0 atual continua com Ollama local sem autenticação e não injeta este cofre nos casos de uso atuais. Um provider autenticado futuro deverá ser aprovado, integrado explicitamente e submetido a testes de segurança antes de habilitação.
- **Evidência automatizada:** a CI testa a fábrica LocalMachine e grava/recupera um segredo sintético com uma segunda instância do cofre, simulando novo runtime com o mesmo usuário.
- **Limite da CI:** duas instâncias no mesmo runner não equivalem a logoff/login ou reinício físico. Esses cenários permanecem validação de plataforma pré-release; a semântica normativa é definida pela API Win32.
- **Alternativas rejeitadas:** Session não atende à disponibilidade após logoff; Enterprise introduziria roaming não solicitado.
- **Falha fechada:** se LocalMachine não estiver disponível, retornar erro; nunca fazer fallback para Session, Enterprise, arquivo ou plaintext.

## Fontes normativas

- Microsoft Learn — [CREDENTIALW / Persist](https://learn.microsoft.com/en-us/windows/win32/api/wincred/ns-wincred-credentialw).
- Microsoft Learn — [CredGetSessionTypes](https://learn.microsoft.com/en-us/windows/win32/api/wincred/nf-wincred-credgetsessiontypes).
- docs.rs — [windows-native-keyring-store 1.1.0](https://docs.rs/windows-native-keyring-store/1.1.0/windows_native_keyring_store).

## Consequências positivas

Usa armazenamento do sistema por usuário e evita implementar vault criptográfico próprio para a 1.0.

## Consequências negativas/trade-offs

Há limite de tamanho; LocalMachine depende do perfil Windows e da política local. A credencial fica disponível em sessões futuras do mesmo usuário e computador, sem roaming. O teste deve cobrir create/read/update/delete, ausência, acesso negado e revogação. Não é garantia contra malware no contexto do próprio usuário.

## Segurança/privacidade/compatibilidade

Não logar credential blob, identificadores sensíveis ou conteúdo do header Authorization. Segredo só é resolvido dentro do adapter necessário. A UI mostra apenas referência/estado mascarado.

## Plano de migração/rollback

M0004 auditou API e wrapper; M0007 fixa LocalMachine após aprovação do usuário. A integração futura de provider autenticado deve usar `for_provider_credentials()`, validar criação/leitura/rotação/revogação e falhar fechado. Se o ambiente não suportar LocalMachine, parar e abrir ADR/CR; não substituir o escopo silenciosamente.

## Evidências e fontes

- https://learn.microsoft.com/en-us/windows/win32/api/wincred/nf-wincred-credwritew
- https://learn.microsoft.com/en-us/windows/win32/api/wincred/ns-wincred-credentialw
- https://learn.microsoft.com/en-us/windows/win32/secauthn/credential-management
- 03_ARCHITECTURE/STORAGE_AND_MIGRATIONS.md
- 01_GOVERNANCE/SECURITY_RULES.md

## Revisão futura / gatilho

Rever se provider exigir segredo maior que 2.560 bytes, se a matriz incluir outro SO, se o requisito de backup/migração mudar ou se houver proposta de roaming/Enterprise.
