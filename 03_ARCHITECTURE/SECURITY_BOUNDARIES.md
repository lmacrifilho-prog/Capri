# Fronteiras de segurança e modelo de ameaças

## Ativos

Credenciais de providers, histórico, attachments, prompt/context, arquivos locais, sessão de desktop, permissões de tool, dados de navegador, configuração e integridade do update.

## Atores/ameaças

- Usuário legítimo e usuário acidental.
- Modelo comprometido ou induzido por prompt injection.
- Conteúdo web/documento malicioso.
- Skill, extensão, MCP server ou provider malicioso.
- Processo local tentando manipular UI/API.
- Dependência comprometida ou distribuição adulterada.

## Ameaças e controles mínimos

| Ameaça | Controle mínimo |
|---|---|
| Prompt injection | separar instruções/dados; não elevar conteúdo externo |
| Tool call não autorizado | schema + policy + approval + backend recheck |
| Secret leak | secure storage, masking, secret scan e payload minimization |
| Path traversal | normalização/canonicalização e allowlist de diretórios |
| Command injection | APIs estruturadas; evitar shell string; escape não é policy |
| Replay de aprovação | token de uso único, escopo de ação, expiração e nonce |
| Skill maliciosa | inspeção, assinatura/hash, sandbox, menor privilégio |
| MCP server malicioso | trust boundary, schema, allowlist e consentimento |
| UI automation errada | alvo resolvido, preview, pós-condição, kill switch |
| Corrupção de dados | transações, migração, backup/restore testado |
| Update adulterado | assinatura/verificação de artefato e canal autenticado |
| Log com PII/secret | sanitização e teste de não vazamento |

## Revisão contínua

Atualizar threat model quando nova fronteira, ferramenta, provider, armazenamento ou modo de automação for introduzido. M0017 executa revisão integrada, mas cada missão deve fazer análise de risco local.
