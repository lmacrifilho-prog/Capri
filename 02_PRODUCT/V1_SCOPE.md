# Escopo Capri 1.0

**Baseline aprovada:** `CAPRI-1.0-RB-0.1` (aprovada em 2026-12-14).  
**Regra de priorização:** Must bloqueia release; Should exige aceitação explícita se omitido; Could não bloqueia.

## Inclusões Must aprovadas

- Aplicação desktop local em Rust + GPUI, com ciclo de vida e shell/navegação.
- Configuração de pelo menos um provider/model real, enumerado e testado em M0007; a lista nominal permanece pendente de decisão.
- Conversa, respostas completas/streaming conforme capability real, cancelamento e histórico persistente local.
- Registry de tools, schemas validados, policy central, confirmação de ações sensíveis e auditoria sanitizada.
- Skills com manifesto, origem/integridade, inspeção, aprovação, revogação; importar/listar nunca executa.
- Execução de Skills restrita a capabilities/tools aprovadas; scripts arbitrários não fazem parte da baseline por padrão.
- Agents/tasks com estado, DAG sem ciclos, budgets finitos, limites e cancelamento.
- Integrações browser/MCP somente configuradas e explicitamente autorizadas; desligadas por padrão.
- Computer Use nos modos OBSERVE e ASSISTED_ACTION por operação individual; cada ação exige alvo inequívoco, preview, aprovação e verificação pós-ação.
- Painel de desenvolvimento/operação integrado à aplicação e alimentado pelo estado real.
- Instalação/desinstalação, documentação de usuário, artefatos identificáveis e integridade verificável.
- Decisão formal de voz/avatar antes do release, podendo ser DEFER.

## Inclusões Should aprovadas

- Exportação de diagnóstico com preview e sanitização, sem secrets por padrão.
- Mensagens de erro acionáveis e documentação de recuperação completa.
- Atalhos e acessibilidade ampliada conforme capacidades verificadas da GPUI/Windows.

## Could / backlog, sem bloqueio de 1.0

- Mais de um provider além do mínimo suportado.
- Importação/exportação geral de conversas.
- Suporte ARM64.
- Atualização automática do aplicativo.
- Telemetria opt-in, somente após política/consentimento e CR; telemetria de conteúdo fica desativada por padrão.

## Exclusões por padrão

- Execução irrestrita de shell, scripts ou binários iniciados por solicitação do modelo.
- Controle desktop oculto, contínuo ou persistente sem approval por operação.
- Modo AUTOMATION_SESSION de Computer Use, salvo CR e aprovação posterior.
- Bypass de UAC, prompts de autenticação ou controles de segurança de terceiros.
- Sincronização automática do histórico e anexos com nuvem própria.
- Captura ou envio automático de arquivos/conteúdo ao provider sem minimização e indicação ao usuário.
- Telemetria invasiva, retenção oculta ou coleta de prompts por padrão.
- Marketplace público com execução automática de Skills/agentes.
- Suporte universal a todos providers/modelos, servidores MCP, navegadores, builds Windows ou dispositivos.
- Garantia de compatibilidade com ARM64 sem build e teste real.

## Plataforma

- Windows 10 22H2 x64: matriz-base de compatibilidade solicitada e preservada por DEC-006, mas não é equivalente a suporte de segurança vigente.
- Windows 11 x64: matriz secundária e ambiente recomendado para uso conectado quando tiver suporte vigente.
- Edições/builds, ESU, LTSC e patch level devem ser identificados em cada teste. A release deve comunicar limitações do lifecycle.
- ARM64 fora do escopo automático da 1.0.

## Decisões que permanecem pendentes

A lista nominal de providers, mecanismo de storage/cripto, ferramentas nativas iniciais, limites numéricos de agents, subset browser/MCP, nível de ação de Computer Use, voz/avatar, embalagem e atualização automática estão em `OPEN_PRODUCT_DECISIONS.md`. Este documento não registra uma proposta como aprovação.

## Critério de mudança de escopo

Alteração de prioridade, plataforma mínima, sincronização, execução de script, sessão autônoma, telemetry ou requisito Must exige Change Request, análise de impacto e aprovação humana conforme `CHANGE_CONTROL.md`.
