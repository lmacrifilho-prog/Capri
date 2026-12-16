# Escopo Capri 1.0

## Inclusões planejadas

- Aplicação desktop Rust + GPUI.
- Shell de aplicação e navegação principal.
- Configuração e ciclo de vida dos provedores/modelos suportados.
- Conversa, mensagens, contexto e histórico persistente.
- Registry de ferramentas com schemas e política de permissões.
- Sistema de Skills com manifesto, origem, inspeção e isolamento.
- Orquestração de agentes/tarefas com cancelamento, limites e auditoria.
- Integrações externas/browser/MCP após avaliação de segurança.
- Computer Use dividido em inspeção read-only e interação controlada.
- Painel próprio de desenvolvimento/operação.
- Decisão documentada sobre voz/avatar.
- Testes, segurança, empacotamento, instalação e documentação.

## Fora de escopo por padrão

- Execução arbitrária de shell sem aprovação.
- Controle oculto ou persistente do desktop.
- Acesso remoto a dispositivos ou rede local sem requisito e consentimento.
- Sincronização de dados com nuvem própria não aprovada.
- Loja pública de Skills com execução automática.
- Marketplace de agentes com permissões transitivas.
- Telemetria invasiva ou coleta de conteúdo por padrão.
- Suporte a todas as versões de Windows sem matriz específica.
- Compatibilidade garantida com qualquer modelo/provedor sem testes.

## Regras para funcionalidades opcionais

Voz/avatar tem decisão própria em M0016. Um resultado `DEFER` fecha a decisão para a 1.0 e não bloqueia o restante do produto quando a dependência for formalmente reclassificada. `DEFER` não pode ser interpretado como funcionalidade entregue.

## Definição de release 1.0

A versão 1.0 representa o escopo aprovado e testado, não a soma de todos os desejos possíveis. O conjunto de provedores, ferramentas, plataformas, limitações e recursos deve ser enumerado em release notes. Funcionalidades experimentais devem ser rotuladas e desativáveis.
