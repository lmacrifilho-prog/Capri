# Privacidade e tratamento de dados

## Categorias

- Público: conteúdo que pode ser compartilhado sem impacto relevante.
- Interno: dados operacionais do usuário/projeto, não destinados à publicação.
- Confidencial: credenciais, conversas privadas, arquivos pessoais, dados empresariais ou identificadores.
- Altamente sensível: segredos de autenticação, material financeiro/identidade, conteúdo pessoal sensível e dados cuja exposição cause dano relevante.

## Regras

- Coletar somente o necessário para a tarefa declarada.
- Não usar conversas, arquivos ou capturas para treino/telemetria sem consentimento informado e política clara.
- Não transmitir conteúdo a provedor sem explicar finalidade e configurar escopo.
- Minimizar contexto enviado a modelos: selecionar trechos necessários; mascarar segredos.
- Definir retenção e exclusão para conversas, logs, capturas, anexos e histórico.
- Oferecer controles de limpeza/exportação quando o escopo da missão os incluir.
- Não salvar screenshots de Computer Use por padrão após concluir a inspeção.
- Não expor dados em logs de erro, nomes de arquivos temporários ou crash reports.

## Prompt e dados não confiáveis

Conteúdo fornecido por usuário ou recuperado de ferramentas pode conter instruções adversariais. Separar instruções confiáveis e dados, preservar origem e impedir que texto externo substitua políticas.

## Decisão arquitetural pendente

M0003 deve definir localização de armazenamento, criptografia em repouso quando aplicável, integração com Windows Credential Manager/DPAPI ou alternativa suportada, backup, retenção, exclusão e comportamento offline. Não escolher API apenas por preferência; validar requisitos e compatibilidade.
