# Decisões de produto e detalhamentos pendentes após aprovação da baseline

A baseline `CAPRI-1.0-RB-0.1` foi aprovada em 2026-12-14 (DEC-012). Este registro não reabre o escopo aprovado; acompanha escolhas nominais/técnicas ainda necessárias para implementar seus requisitos. Os limites aprovados na baseline prevalecem.

| ID | Tema | Limite já aprovado na baseline | Decisão/detalhe ainda pendente | Responsável | Próximo passo |
|---|---|---|---|---|---|
| PD-M0002-01 | Providers/models da 1.0 | Ollama local como provider inicial; descoberta dinâmica dos modelos instalados; nenhum modelo global fixo; capabilities apenas com evidência (DEC-013). | Escopo inicial aprovado. Providers remotos e modelos não descobertos/testados não são incluídos automaticamente. | Usuário aprovou; M0007 verifica | Versionar o contrato Ollama/API e validar a identidade, seleção e troca de cada candidato em testes de contrato. |
| PD-M0002-02 | Histórico e storage | Histórico local; sem sync/backup recorrente gerenciado pela Capri; segredos separados; SQLite e ACL local; exclusão por conversa com confirmação e secure_delete de melhor esforço; sem anexos. | DEC-017 aprova: sem criptografia adicional própria; retenção até exclusão explícita; cópias externas não são apagadas pela Capri. | Usuário aprovou DEC-017; M0008 implementa e valida | Implementar exclusão por conversa, cascata e UI acessível; manter aviso de risco residual e validar AC-M0008-07. |
| PD-M0002-03 | Tools nativas | Registry, schemas, classes de risco e policy obrigatórios; shell irrestrito não incluído por padrão. | Catálogo inicial de tools e side effects de cada ferramenta. | Usuário/produto; M0009 | Propor lista mínima, classificar risco/dados e obter aprovação antes de executar. |
| PD-M0002-04 | Scripts em Skills | **Decidido pela baseline:** importar/listar/inspecionar não executa; scripts arbitrários não são permitidos por padrão. | Qualquer exceção para execução de scripts exige CR, sandbox demonstrada e aprovação específica; não faz parte do caminho padrão da 1.0. | Usuário/produto; M0010 se CR autorizada | Não implementar execução de scripts sem CR e aprovação. |
| PD-M0002-05 | Browser/MCP | **Limite aprovado:** integrações desabilitadas por padrão, configuradas individualmente, com escopos/tools revisados e revogação. | Transportes, protocolo/subconjunto, servidores de teste e capabilities nominais. | Arquitetura/M0012; aprovação do usuário para escopo externo | M0012 verificar docs oficiais, segurança e contrato do subset autorizado. |
| PD-M0002-06 | Computer Use | **Limite aprovado:** OBSERVE read-only e ASSISTED_ACTION de uma ação por vez, com alvo, preview, aprovação e pós-condição; AUTOMATION_SESSION excluída por padrão. | APIs e contratos Windows/GPUI/UI Automation, limites de ação, testes reais e kill switch. | Arquitetura/M0013/M0014 | Detalhar e validar nos limites aprovados; mudança de autonomia requer CR. |
| PD-M0002-07 | Voz/avatar | A baseline exige decisão formal INCLUDE ou DEFER antes do release; não declara recurso entregue. | Decidir INCLUDE/DEFER após análise de custo, privacidade, consentimento e dependências. | Usuário/produto; M0016 | M0016 preparar alternativas e ADR para decisão expressa. |
| PD-M0002-08 | Instalação e formato do pacote | Instalação, desinstalação e artefatos verificáveis são Must. | Escolher MSIX, instalador tradicional ou pacote portátil com base em testes. | Arquitetura/Release; M0018 | Comparar assinatura, SmartScreen, permissões, upgrade/rollback e uninstall. |
| PD-M0002-09 | Atualização automática | Updater automático não é Must; está em Could/backlog. | Decidir se será incluído como recurso opcional da 1.0 ou adiado. | Usuário/produto; M0018 | Avaliar origem, assinatura, rollback e custo; exigir CR se alterar baseline. |
| PD-M0002-10 | Windows 10 lifecycle | Windows 10 22H2 x64 é matriz-base de compatibilidade; Windows 11 x64 é secundário; lifecycle deve ser comunicado. | Aceitação do risco residual e texto comercial/suporte para release; ESU/LTSC por edição. | Usuário/produto; M0004/M0017/M0018 | Registrar decisão/risco no GO/NO-GO; nunca equiparar compatibilidade a segurança. |
| PD-M0002-11 | ARM64 | **Decidido pela baseline:** ARM64 está fora da matriz automática da 1.0. | Somente reconsiderar mediante CR, build e testes específicos. | Usuário/produto | Manter excluído; abrir CR caso surja requisito concreto. |
| PD-M0002-12 | Export/import de conversas | Export diagnóstico sanitizado é Should; import/export geral não é Must. | Formato, escopo e UX caso prioridade seja elevada. | Produto; M0008/M0015 | Manter em backlog; qualquer promoção para Must exige CR. |
| PD-M0002-13 | Telemetria | **Limite aprovado:** telemetria de conteúdo desativada por padrão; qualquer opt-in precisa finalidade e consentimento. | Se haverá coleta opt-in de métricas não-content, retenção, controles e consentimento. | Produto; M0015/M0017 | Manter desligada; não transmitir dados sem decisão/CR e configuração explícitas. |

## PD-M0002-02 — Histórico e storage (APPROVED)

**Decisão:** DEC-017, aprovada pelo responsável de produto em 2026-12-18.

- SQLite local permanece no diretório protegido por ACL do Windows; ACL não equivale a criptografia do banco.
- Não há criptografia adicional independente na Capri 1.0; SQLCipher fica adiado até Change Request/decisão futura. BitLocker é opcional do usuário e não é presumido nem verificado pelo aplicativo.
- O histórico permanece até exclusão explícita do usuário; não há retenção temporal nem purge automático.
- A Capri não cria backup recorrente gerenciado nem sincroniza histórico. Cópias externas (backups, snapshots, pontos de restauração e ferramentas de terceiros) ficam fora do alcance da exclusão do aplicativo.
- A exclusão é por conversa, com confirmação; remove conversa e mensagens por transação/cascade e PRAGMA secure_delete=ON como melhor esforço, sem promessa de apagamento forense absoluto.
- Exclusão é bloqueada durante geração em estado Streaming.
- Anexos e arquivos não são aceitos, armazenados, indexados ou enviados na versão 1.0.

**Implementação/validação:** M0008 deve testar operação de exclusão, cascata, reabertura, conflito com streaming e acessibilidade da confirmação. AC-M0008-07 só passa após CI verde.

## Regra de execução

- A baseline aprovada é a autoridade para o escopo Must/Should/Could e os limites de segurança/privacidade.
- Itens indicados como “decidido pela baseline” não precisam de nova aprovação para permanecer nesse limite; exceções exigem Change Request.
- Detalhes de implementação podem ser decididos nas missões atribuídas, desde que não mudem comportamento/escopo, dados transmitidos, permissões ou risco residual.
- Decisões que alterem Must, plataforma, sync, coleta, credenciais, autonomia ou release exigem registro formal em DECISION_LOG/ADR e CR quando aplicável.
- Missões futuras devem bloquear apenas o subescopo cuja escolha crítica ainda não esteja tomada; não podem presumir opção ou executar integração externa sem aprovação.


## PD-M0002-01 — Provider inicial da Capri 1.0 (APPROVED)

**Decisão:** DEC-013, aprovada pelo responsável de produto em 2026-12-17.

- **Provider inicial:** Ollama local, acessado explicitamente por loopback. O escopo atual do adapter continua limitado a HTTP local, sem endpoints remotos, redirects, credenciais ou envio de conteúdo de conversa durante descoberta e teste de conexão.
- **Modelos:** os modelos instalados são enumerados dinamicamente a partir da instalação local do Ollama. Não existe um único modelo fixado globalmente para a Capri 1.0. O usuário pode escolher um candidato e alterar o modelo associado ao perfil.
- **Identidade e versão:** a descoberta deve conservar a revisão da API/server observada e a identidade do modelo retornada pelo provider. Candidatos locais são validados individualmente; o resultado de descoberta não é uma certificação universal de compatibilidade para qualquer modelo ou versão.
- **Capabilities:** somente declarar o que a API/documentação e a resposta real do modelo comprovarem. Ausência de evidência permanece `Unknown`; não inferir streaming, structured output ou outras capacidades.
- **Limites:** esta aprovação não inclui providers remotos, serviços de nuvem, chamadas de inferência externas, escolha de política de persistência de credenciais para futuros providers autenticados, nem alteração do escopo de segurança/privacidade da baseline. A troca de modelo é uma escolha explícita do usuário; trocar um modelo durante uma requisição em andamento exige contrato de runtime específico e não deve ocorrer implicitamente.

A decisão de provider/model está aprovada, mas AC-M0007-01 e AC-M0007-05 só poderão passar após o contrato versionado, os testes de identidade/capabilities e a CI do HEAD final fornecerem evidência suficiente.
