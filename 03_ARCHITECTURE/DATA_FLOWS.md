# Fluxos de dados e operações

## Fluxo: conversa

1. UI cria intenção do usuário.
2. Application valida estado da conversa e seleciona contexto.
3. Policy/Privacy filtra dados que podem ser enviados.
4. Provider Gateway envia requisição autenticada.
5. Streaming/response é validado e convertido em eventos internos.
6. Conversation Service persiste estados e mensagens conforme política.
7. UI recebe atualizações sem bloquear o thread.
8. Erros/cancelamentos encerram o turno em estado explícito.

## Fluxo: chamada de ferramenta

1. Modelo solicita tool com nome e parâmetros.
2. Parser valida estrutura e identifica ferramenta registrada.
3. Schema valida payload; tamanho/complexidade são limitados.
4. Policy avalia origem, usuário, tool, recursos e classe de risco.
5. Se necessário, UI apresenta aprovação vinculada à ação exata.
6. Backend verifica novamente approval/token/contexto.
7. Dispatcher executa com timeout/cancelamento e capability mínima.
8. Resultado é limitado, sanitizado e validado.
9. Audit event é persistido e resultado retorna à conversa.

## Fluxo: Computer Use

1. Identificar alvo permitido (processo/janela/elemento).
2. Capturar observação mínima.
3. Converter observação em descrição estruturada.
4. Modelo propõe ação; policy valida modo e risco.
5. Em modo mutável, usuário confirma preview.
6. Dispatcher envia uma operação.
7. Adapter verifica pós-condição; divergência interrompe cadeia.
8. Registrar resultado sanitizado e liberar controle ao usuário.

## Fluxo: Skill

Importar → verificar origem/hash → analisar conteúdo/manifests → classificar capacidades → apresentar permissão → habilitar explicitamente → invocar pelo registry/policy → revogar/desabilitar.

Instalação não é ativação; ativação não é autorização permanente; execução de script requer sandbox e política específica.
