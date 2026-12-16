# Visão do produto Capri

## Propósito

Capri é uma aplicação desktop para interação com modelos de IA e execução assistida de capacidades locais e externas, com foco em controle, auditabilidade, segurança e autonomia progressiva. O produto deve permitir ao usuário conversar com modelos, organizar contexto, acionar ferramentas/Skills e, quando explicitamente autorizado, observar ou interagir com o ambiente desktop.

## Princípios de experiência

1. **Controle do usuário:** a pessoa entende o que a IA pretende fazer e o que já fez.
2. **Autonomia gradual:** leitura e análise precedem ações; permissões são explícitas e revogáveis.
3. **Transparência:** mostrar fonte, parâmetros, status, resultado e falhas das operações.
4. **Recuperabilidade:** cancelamento, retomada e tratamento de falhas são parte do produto.
5. **Privacidade:** armazenamento e transmissão de dados são mínimos e compreensíveis.
6. **Extensibilidade:** novas capacidades entram por contratos, não por acoplamento improvisado.
7. **Desktop nativo:** aplicação Windows com interface GPUI; integrações de sistema devem ter limites claros.

## Usuários e contexto

O público inicial é uma pessoa que utiliza o desktop como ambiente de trabalho e deseja um assistente técnico/produtivo configurável. Não assumir que o usuário é desenvolvedor, que compreende permissões técnicas ou que sabe distinguir uma sugestão de uma ação executada.

## Proposta de valor

Unificar conversa, contexto, ferramentas, Skills, agentes e observação/operação de desktop em uma interface local, mantendo confirmação humana para ações sensíveis. A IA não recebe controle irrestrito do computador por padrão.

## Sucesso da 1.0

A 1.0 deverá entregar um fluxo de conversa utilizável, configuração de provedor, histórico/contexto previsível, ferramentas e Skills controladas, orquestração observável, integração externa definida, capacidades de Computer Use no escopo aprovado, painel de desenvolvimento/operação, logs diagnósticos, instalação e documentação. Todos os itens devem ser demonstrados no ambiente suportado e com riscos documentados.

## Não objetivos implícitos

Não presumir que Capri será uma plataforma multiusuário em nuvem, substituto de sistema operacional, agente com privilégios administrativos permanentes, executor universal de scripts, monitoramento oculto, ou serviço que envia todos os arquivos do usuário a um modelo.
