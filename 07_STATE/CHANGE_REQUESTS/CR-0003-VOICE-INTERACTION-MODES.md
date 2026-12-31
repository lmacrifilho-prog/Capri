# CR-0003 — Modos de interação por voz inspirados no estudo CapriCore Afterglow

- **Estado:** APPROVED — aprovação humana explícita “Sim” registrada em 2026-12-30 (America/Sao_Paulo).
- **Issue de rastreabilidade:** #36 — https://github.com/lmacrifilho-prog/Capri/issues/36.
- **Evidência da aprovação:** `07_STATE/EVIDENCE/CR-0003/APPROVAL.md`.
- **PR documental:** #35 — https://github.com/lmacrifilho-prog/Capri/pull/35; merge ainda não autorizado.
- **Solicitante:** responsável do projeto, pedido de atualização das missões em 2026-12-30.
- **Repositório:** lmacrifilho-prog/Capri.
- **Referência de produto:** CapriCore 1.5.0 Afterglow; inspeção complementar v1.5.2.
- **Natureza:** refinamento proposto de critérios e plano das missões M0016, M0017 e M0018.
- **Baseline:** CAPRI-1.0-RB-0.1 — não alterada por esta proposta.
- **Estado funcional:** nenhum recurso de voz é considerado implementado ou aprovado por esta CR.

## 1. Motivação

O responsável solicitou que a Capri possa funcionar como assistente de conversação por voz em duas formas: conversa livre, com o microfone ativo enquanto o usuário mantiver esse modo, ou ativação por palavra de chamada, pronunciando “Capri”. O estudo do CapriCore Afterglow revelou requisitos úteis de separação entre entrada e saída de voz, wake phrase, sessão hands-free, continuação temporizada, feedback visual, encerramento e permissões.

A missão M0016 existente decide se voz/avatar integra a Capri 1.0. Sua ficha atual não especifica esses modos com precisão suficiente. As missões M0017 e M0018 também precisam prever validação e distribuição condicionais caso a decisão seja INCLUDE.

## 2. Alterações propostas

1. **M0016:** ampliar a análise para os estados OFF, WAKE_WORD e CONTINUOUS_CONVERSATION; especificar follow-up window, STT/VAD/wake detection/TTS, cancelamento, feedback, privacidade, custos, compatibilidade de hardware, arquitetura Rust e plano incremental.
2. **M0017:** adicionar gates de teste e segurança para os modos de voz caso sejam incluídos; exigir N/A_APPROVED com referência à decisão formal se voz for DEFER.
3. **M0018:** adicionar gates condicionais de empacotamento, integridade, licença, permissões do microfone, downloads consentidos e documentação se voz for incluída.
4. Criar estudo de referência versionado em 06_RESEARCH/CAPRICORE_1_5_0_AFTERGLOW_REFERENCE_STUDY.md.
5. Manter todas as missões BLOCKED e todos os critérios em NOT_VERIFIED até execução e evidência reais.

## 3. Comportamento de produto para decisão — não uma decisão antecipada

| Estado proposto | Comportamento |
|---|---|
| OFF | Microfone desligado; somente interação textual ou ativação manual de voz |
| WAKE_WORD | Escuta local limitada à palavra configurada; só após reconhecê-la abre uma janela de comando |
| CONTINUOUS_CONVERSATION | Reconhecimento de fala enquanto o usuário mantiver o modo ativo; novos turnos não exigem dizer “Capri” |

Complemento a avaliar: no modo WAKE_WORD, permitir uma janela de continuação configurável após a resposta, proposta entre 5 e 30 segundos; ao expirar, retornar ao estado de espera pela palavra de ativação. A saída TTS é uma configuração independente da entrada de voz.

A M0016 ainda deve comparar INCLUDE, DEFER e inclusão incremental. Nenhuma duração padrão, engine de fala ou fornecedor está pré-aprovado.

## 4. Restrições não negociáveis

- Manter Rust + GPUI e os quatro crates; não introduzir Electron/JavaScript/Python como núcleo de runtime.
- Não copiar nem derivar código, assets ou documentação do CapriCore GPL-3.0. Estudar comportamento; qualquer reutilização posterior exige revisão de licença e aprovação específica.
- Microfone OFF por padrão. Auto-start exige opt-in explícito, revogável e compatível com permissões do sistema operacional.
- Wake detection deve ser local e limitada; nenhuma transcrição de fala ambiente deve ser enviada enquanto aguarda a palavra.
- No modo de conversação livre, o indicador de captura deve permanecer visível e a política de envio de transcrição deve ser informada.
- Áudio bruto não é persistido por padrão.
- Palavra de ativação não é autenticação. Áudio de replay ou outra pessoa pode ativar.
- Voz não concede autorização a ferramentas ou ações; Policy Engine, Effect Dispatcher, approval, budgets e verificação continuam obrigatórios.
- Preservar DEC-013 e DEC-018: modelo/provider explicitamente selecionado e sem hot-swap durante geração.
- Não fazer download de modelo, chamar API paga, transmitir áudio ou alterar permissões sem consentimento e autorização aplicáveis.

## 5. Mudança na DAG

Nenhuma dependência ou ID é alterado nesta proposta. M0016 continua dependendo de M0002, M0007 e M0008; M0017 continua dependente de M0016. Caso M0016 decida INCLUDE e a implementação não couber no escopo aprovado, a missão deverá propor uma missão incremental e um CR próprio para a posição correta antes de qualquer implementação. A missão nova deverá ser concluída e adicionada como predecessora explícita de M0017; M0018 permanece protegida pela dependência de M0017. Caso decida DEFER, a exclusão da voz da 1.0 e o tratamento do gate M0017 continuam sujeitos à decisão/CR já prevista.

## 6. Arquivos a atualizar

- 05_MISSIONS/M0016_VOZ_E_AVATAR_DECISAO_DE_INCLUSAO.md
- 05_MISSIONS/M0017_AUDITORIA_GERAL_SEGURANCA_E_TESTES_DE_SISTEMA.md
- 05_MISSIONS/M0018_EMPACOTAMENTO_INSTALACAO_E_DOCUMENTACAO_DE_USUARIO.md
- 06_RESEARCH/CAPRICORE_1_5_0_AFTERGLOW_REFERENCE_STUDY.md
- 07_STATE/CHANGE_REQUESTS/CR-0003-VOICE-INTERACTION-MODES.md

Os documentos alterados permanecem em branch de revisão e não afetam main até aprovação e merge separados.

## 7. Aprovação registrada

A proposta altera detalhamento de requisitos e critérios de aceitação conforme o Operating Contract. O responsável aprovou explicitamente a CR-0003 com a resposta “Sim” em 2026-12-30 (America/Sao_Paulo). A aprovação está rastreada na Issue #36 e em `07_STATE/EVIDENCE/CR-0003/APPROVAL.md`. Ela autoriza formalizar e revisar o conteúdo documental da PR #35. Não aprova automaticamente INCLUDE na M0016, não autoriza implementação e não autoriza merge da pull request.

