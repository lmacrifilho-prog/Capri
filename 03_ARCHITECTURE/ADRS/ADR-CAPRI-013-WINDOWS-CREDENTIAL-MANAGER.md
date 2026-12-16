# ADR-CAPRI-013 — Windows Credential Manager para credenciais de provider

- Estado: APPROVED — escolha do SecretStore no âmbito técnico de M0003.
- Subdecisão: CREDENTIALW.Persist permanece OPEN; este ADR não escolhe implicitamente o escopo de persistência.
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

## Subdecisão OPEN — campo Persist

A escolha do campo CREDENTIALW.Persist não foi feita nesta missão e deve ser resolvida antes da aceitação do adapter de credenciais. As alternativas oficiais relevantes incluem:

- CRED_PERSIST_SESSION: limitada à sessão de logon atual.
- CRED_PERSIST_LOCAL_MACHINE: disponível em sessões futuras do mesmo computador para o usuário correspondente.
- CRED_PERSIST_ENTERPRISE: pode acompanhar o usuário em outros computadores quando o perfil/ambiente oferecer suporte a roaming.

Não presumir que persistência enterprise/roaming esteja disponível ou seja desejável. A escolha deve considerar o modelo de perfil Windows suportado, expectativa de disponibilidade entre logons e superfície de exposição. A implementação não pode escolher silenciosamente um valor padrão que altere essa expectativa.

M0004 deve auditar documentação/API e registrar as implicações de perfil/logon. M0007 deve propor a opção, obter aprovação técnica/produto aplicável antes de fixá-la e testar: leitura na mesma sessão, após reinício do aplicativo, após logoff/login, após reinício do Windows, sob outro usuário e em cenário de perfil ausente/resetado; validar também o comportamento roaming somente se CRED_PERSIST_ENTERPRISE for proposto. Resultado divergente deve falhar fechado e nunca provocar fallback de armazenamento.

## Consequências positivas

Usa armazenamento do sistema por usuário e evita implementar vault criptográfico próprio para a 1.0.

## Consequências negativas/trade-offs

Há limite de tamanho; o comportamento depende da sessão, da opção Persist selecionada e do perfil Windows. A disponibilidade entre logons não pode ser presumida enquanto Persist estiver OPEN. O teste deve cobrir create/read/update/delete, ausência, acesso negado e revogação. Não é garantia contra malware no contexto do próprio usuário.

## Segurança/privacidade/compatibilidade

Não logar credential blob, identificadores sensíveis ou conteúdo do header Authorization. Segredo só é resolvido dentro do adapter necessário. A UI mostra apenas referência/estado mascarado.

## Plano de migração/rollback

M0004 audita API, wrapper Windows e compatibilidade; M0007 implementa cadastro/teste/rotação/revogação após resolver Persist. Se CredMan não atender ao cenário validado, parar e abrir ADR/CR antes de alternativa.

## Evidências e fontes

- https://learn.microsoft.com/en-us/windows/win32/api/wincred/nf-wincred-credwritew
- https://learn.microsoft.com/en-us/windows/win32/api/wincred/ns-wincred-credentialw
- https://learn.microsoft.com/en-us/windows/win32/secauthn/credential-management
- 03_ARCHITECTURE/STORAGE_AND_MIGRATIONS.md
- 01_GOVERNANCE/SECURITY_RULES.md

## Revisão futura / gatilho

Rever se provider exigir segredo maior que 2.560 bytes, se a matriz incluir outro SO, se o requisito de backup/migração de credenciais mudar ou quando for tomada a subdecisão sobre Persist.
