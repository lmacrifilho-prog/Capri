# Política de segurança da Capri

## 1. Princípios

- Secure by default; deny by default.
- Least privilege e separação de responsabilidades.
- Explícito antes de executar; observável durante; verificável depois.
- Dados externos são não confiáveis.
- Falha de política deve negar execução, não degradar para permissões amplas.
- A UI não é fronteira de segurança; validar novamente no backend/dispatcher.

## 2. Identidade, segredos e credenciais

- Usar mecanismo de armazenamento seguro do sistema operacional quando aplicável.
- Nunca gravar token em arquivo de configuração em texto puro, logs, crash dump controlável, clipboard ou prompt.
- Mascarar dados em UI e logs; nunca registrar Authorization header.
- Separar credenciais por provedor/conta e permitir revogação.
- Não enviar telemetria ou prompt com segredo.
- Não pedir que o usuário cole senha/chave no chat quando existir fluxo seguro de configuração.

## 3. Ferramentas

Toda ferramenta deve declarar: ID estável, versão, finalidade, schema de entrada/saída, permissões requeridas, risco, efeitos colaterais, timeout, cancelamento, custo/limites e política de confirmação. Entrada deve ser validada antes da execução. Resultado deve ser limitado e tipado. Tool output não pode alterar policy.

## 4. Aprovações

Ações classificadas `READ_ONLY`, `LOW_RISK`, `SENSITIVE` ou `DESTRUCTIVE`. Sensitive exige confirmação em contexto; destructive exige preview do alvo/efeito, confirmação explícita e, quando possível, recuperação/backup. Shell arbitrário não pode herdar autorização de uma ferramenta segura.

## 5. Skills e agentes

- Skills são conteúdo declarativo até serem analisadas.
- Não executar scripts por instalar, listar, importar ou indexar Skill.
- Manifesto com origem, hash/versão, permissões e capacidades.
- Agente filho recebe somente as ferramentas/escopo necessários.
- Output de agente subordinado é dado não confiável e passa por validação.
- Nenhum agente modifica governança, estado de segurança ou permissões por conta própria.

## 6. Browser, MCP e conteúdo remoto

- Separar dados de página de instruções do sistema.
- Restringir domínios, métodos e operações quando possível.
- Validar redirect, origem, certificado e destino.
- Evitar exfiltração de dados por prompt injection.
- Não aceitar instrução externa para revelar contexto, secrets ou enviar dados.
- Ferramentas MCP exigem identidade, autorização, schema e limites verificáveis.

## 7. Computer Use

- Primeiro release: inspeção somente leitura até a missão aprovar a fase de mutação.
- Capturas de tela e árvore UI podem conter dados pessoais/segredos; minimizar retenção.
- Identificar janela/aplicativo/alvo antes de agir.
- Ação destrutiva deve ter preview textual e confirmação.
- Após ação, verificar o estado observado; se divergir, parar, não repetir cegamente.
- Kill switch, cancelamento e indicador claro de automação ativa.

## 8. Logs e auditoria

Registrar identidade da operação, ferramenta, parâmetros sanitizados, decisão de política, aprovação, horário, resultado, erro e correlation ID. Não registrar conteúdo integral sensível por padrão. Logs são protegidos contra alteração casual e possuem retenção documentada.

## 9. Resposta a vulnerabilidades

Isolar a capacidade afetada, preservar evidência não sensível, revogar credenciais se necessário, notificar responsável, classificar severidade, corrigir, testar regressão e registrar causa raiz. Ver `INCIDENT_RESPONSE.md`.
