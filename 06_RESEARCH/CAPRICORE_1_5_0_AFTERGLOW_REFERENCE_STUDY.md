# Estudo de referência — CapriCore 1.5.0 Afterglow

**Data da consulta:** 2026-12-30  
**Projeto consultado:** https://github.com/CapriChooms/CapriCore  
**Release solicitada:** v1.5.0 — CapriCore 1.5.0 · Afterglow, publicada em 2026-12-26  
**Revisão adicional:** v1.5.2, publicada em 2026-12-29, para conferir a evolução posterior à release citada.  
**Licença declarada pelo repositório:** GNU GPL-3.0.

## 1. Objetivo e regra de uso

Este documento registra um estudo de produto, comportamento, arquitetura e segurança para orientar as missões da Capri. O CapriCore é uma referência de inspiração e comparação, não uma especificação a ser copiada.

A Capri mantém suas decisões: Rust + GPUI, modular monolith, quatro crates, Policy Engine e Effect Dispatcher. Este documento não aprova uma mudança de baseline, não autoriza implementação e não altera o estado de nenhuma missão.

**Limite de propriedade intelectual:** a licença GPL-3.0 do CapriCore deve ser considerada antes de qualquer reutilização de código, derivação, assets ou dependência. Para esta pesquisa, aproveitar somente ideias comportamentais e requisitos independentes. Não copiar nem adaptar trechos de código, assets, modelos ou documentação protegida. Qualquer reutilização futura exige análise jurídica/técnica de compatibilidade e aprovação por Change Request.

## 2. Release e evolução observadas

A release v1.5.0 Afterglow foi publicada em 2026-12-26. O changelog destaca controle do computador por voz em tempo real, clipping de áudio/vídeo, integração Telegram, conexão Android, timers e melhorias de setup, configurações e voice input.

Na consulta de 2026-12-30, o repositório já apresentava v1.5.2, publicada em 2026-12-29. Essa revisão posterior contém correções de atualização e instalação de pacotes de voz em hardware NVIDIA Blackwell, recuperação de chat local em caso de repetição e redução de trabalho em background quando avatar, timers e indicadores de recursos estão ociosos.

A análise deve distinguir:
- **Afterglow v1.5.0:** conjunto de funcionalidades que motivou o estudo.
- **v1.5.2:** manutenção e refinamentos posteriores, usados para evitar basear a avaliação somente em uma release já superada.
- **Código atual consultado:** evidência de implementação, que pode evoluir independentemente do texto da release.

## 3. Recursos e padrões de produto relevantes

### 3.1 Entrada de voz e ativação por nome

O CapriCore apresenta a entrada de voz como capacidade separada da saída falada. O microfone é ativado pelo usuário; o modo de ativação por nome aguarda o nome do personagem ativo, por exemplo “Capri” ou “Hey, Capri”. Depois da ativação, o prefixo de chamada é retirado do texto destinado à conversa.

O comportamento documentado distingue fala ambiente comum de fala endereçada à assistente. Enquanto aguarda a palavra de ativação, a fala não deve aparecer como rascunho, entrar no histórico da conversa nem interromper a resposta em reprodução. O sinal de ativação produz feedback visual e sonoro e abre uma janela de comando. Se o nome for pronunciado sem solicitação, a assistente aguarda a solicitação em vez de gerar uma saudação automática.

A implementação documentada utiliza reconhecimento local Parakeet para examinar prefixos curtos e confirmar a palavra de ativação. O texto provisório de detecção permanece interno ao mecanismo; não é mostrado nem enviado à conversa. O documento informa que a detecção não chama o modelo Qwen. A configuração consultada usa intervalo de 0,8 segundo para a amostra de detecção, janela de comando de 10 segundos e período de ambiguidade de 120 ms. Esses números são referências daquela implementação, não valores automaticamente aprovados para a Capri.

O código inclui correspondência fonética limitada para variações de pronúncia, rejeição de menções embutidas no meio de uma frase e tratamento de eco. O próprio projeto declara que isso **não é identificação de locutor**: pessoas próximas ou uma gravação podem ativar a assistente. Portanto, palavra de ativação nunca pode ser considerada autenticação.

### 3.2 Conversação livre / mãos livres

O guia de habilidades documenta um modo de conversação mãos livres: com a entrada de voz ligada, a CapriCore pode responder à fala reconhecida ou permanecer em silêncio, conforme a configuração. Nesse modo, não é necessário repetir o nome da assistente no início de cada fala.

A implementação do serviço possui um estado de conversation mode que desativa o gate da palavra de ativação durante a sessão. Isso é conceitualmente distinto de apenas aumentar o tempo de espera após uma chamada: em conversação livre, a fala reconhecida pode originar novos turnos sem exigir novamente a palavra de ativação.

O guia também descreve uma janela de continuação configurável de 5 a 30 segundos após uma pergunta ou resposta falada. Ao expirar sem nova fala, a assistente volta a aguardar seu nome. A documentação diferencia o comportamento de continuação após resposta falada do comportamento após mensagem digitada ou frase de encerramento.

### 3.3 Microfone, reconhecimento e voz de resposta separados

Os controles de Voice input e Spoken replies são capacidades distintas. A pessoa pode ativar a entrada de voz sem habilitar a síntese de fala, ou manter respostas textuais com entrada de voz. O guia de entrada permite escolher dispositivo, testar o microfone, observar nível, selecionar idioma e motor de reconhecimento, configurar pausa de endpoint e feedback de ativação.

A saída falada tem configuração própria: voz local ou API, idioma, modelo, dispositivo, instalação, prévia e controle de volume. Essa separação é um bom princípio de UX e também evita acoplar STT e TTS como uma única permissão/feature.

### 3.4 Estados e feedback da interação

A documentação descreve estados visíveis como espera pela palavra de ativação, reconhecimento do chamado, instrução em andamento e resposta recebida. O retorno de ativação pode usar um breve tom, mudança de cor/estado do botão e um indicador “I'M LISTENING / SPEAK NOW”. O nível do indicador acompanha o nível real do microfone. O feedback visual ainda deve funcionar quando o áudio de confirmação estiver silenciado ou indisponível.

A interface mantém controles explícitos para desligar a captura. O sinal de confirmação não deve exigir uma inferência adicional nem bloquear o reconhecimento.

### 3.5 Controle do computador por voz

O Afterglow adiciona uma sessão explícita de voice control para tarefas de desktop. O usuário inicia a sessão pelo painel de configurações, por comando digitado ou por uma chamada dirigida enquanto o microfone já está ligado. Depois que a sessão está ativa, os comandos são recebidos sem repetir o nome a cada turno. O estado de controle fica visível e Esc encerra a sessão.

O recurso continua condicionado a permissões específicas. Full computer access é um grant separado, explícito e revogável. A palavra de ativação não concede acesso ao computador, não substitui preview, confirmação, validação de alvo ou verificação pós-ação.

## 4. Arquitetura e limites técnicos observados

O documento de arquitetura do CapriCore descreve renderer Electron, runtime Node, compatibilidade de API Ollama, workers gerenciados de llama.cpp e workers opcionais de fala/roteamento em Python. O projeto declara a linguagem principal como JavaScript e possui código auxiliar em outras linguagens.

O pipeline de microfone separa captura, serviço de reconhecimento, gate de atenção e roteamento. A documentação/código observados indicam:
- captura iniciada por controle explícito;
- PCM mantido em memória durante a captura;
- reconhecedor local para detecção da palavra de ativação;
- prefixos provisórios usados internamente apenas no wake matching;
- um reconhecedor ativo recebendo o PCM por vez;
- transcrição final independente da detecção preliminar;
- proteção contra eco, cancelamento e fim de sessão;
- roteamento para conversa somente após a política de ativação permitir.

Não se deve importar essa arquitetura para Capri literalmente. O aprendizado transferível é a separação de responsabilidades e estados. A implementação da Capri precisa ser desenhada em Rust, com contratos entre Domain, Application, Infrastructure e Desktop, sem introduzir runtime Python/JavaScript como núcleo de produção.

## 5. Proposta comportamental para avaliação na M0016

A missão deve avaliar explicitamente estes estados de produto, sem assumir que já foram aprovados:

| Estado proposto | Captura | Regra para abrir um turno |
|---|---|---|
| OFF | desligada | somente texto ou acionamento manual de voz |
| WAKE_WORD | captura local limitada à detecção | palavra configurada reconhecida; então abre uma janela para o comando |
| CONTINUOUS_CONVERSATION | captura e reconhecimento enquanto o usuário mantiver o modo ativo | fala reconhecida e delimitada por VAD/endpoint abre turnos sem exigir o nome |

Recurso complementar proposto:
- **Follow-up window:** após um turno endereçado no modo WAKE_WORD, permitir continuação sem repetir o nome por período configurável (avaliar 5–30 segundos); ao expirar, voltar a WAKE_WORD.
- **Voice output separado:** fala sintetizada permanece independente da entrada de microfone.
- **Barge-in configurável:** avaliar se e quando a fala do usuário pode interromper a síntese da assistente.
- **Controle de sessão visível:** estado de captura, modo escolhido, dispositivo, reconhecimento, cancelamento e controle imediato para desligar.

Essa proposta mantém três conceitos distintos: permissão/captura do microfone, política de ativação e política de resposta falada. Não condensar os três em um único botão ambíguo.

## 6. Requisitos de privacidade e segurança a avaliar

1. Microfone desligado por padrão. Inicialização automática só pode existir como opt-in explícito, persistente, revogável e sujeito à permissão do sistema operacional.
2. Indicador persistente e inequívoco quando houver captura. Deve existir controle imediato para parar, inclusive em janela minimizada.
3. No modo WAKE_WORD, áudio e prefixos de detecção não devem ser armazenados ou enviados a modelos/provedores enquanto a assistente aguarda. Usar buffer efêmero e limitado.
4. No modo CONTINUOUS_CONVERSATION, deixar claro que a fala será reconhecida e que transcrições finais podem ser enviadas ao modelo/provedor selecionado. Áudio remoto só pode ocorrer mediante provedor explicitamente configurado e disclosure próprio.
5. Não persistir áudio bruto por padrão. Logs podem conter métricas e estado sanitizado, nunca áudio, tokens, transcrições ambiente ou conteúdo de conversas sem política/consentimento específico.
6. Fala é entrada não confiável. A transcrição jamais concede permissões nem contorna Policy Engine, aprovação humana ou Effect Dispatcher.
7. Palavra de ativação não é autenticação e não prova identidade. Falsos positivos, replay e vozes de terceiros devem ser considerados.
8. Echo cancellation, feedback durante fala da assistente, interrupção, cancelamento, timeout e remoção/desconexão de microfone precisam ter comportamento definido.
9. Se modelo de reconhecimento ou dispositivo não estiver disponível, falhar com estado claro e opção manual; não degradar silenciosamente para captura/transmissão remota.
10. A política de retenção deve ser independente da escolha de modelo/provider, com minimização e revogação testáveis.

## 7. Aplicação das ideias na arquitetura Capri

A M0016 deve avaliar, sem ainda implementar:
- um serviço de captura de áudio em Infrastructure, com ciclo de vida e permissões explícitos;
- portas de detecção de palavra de ativação, VAD/endpointing, ASR e TTS;
- controlador de sessão em Application para OFF, WAKE_WORD, CONTINUOUS_CONVERSATION e follow-up;
- estado e controles em GPUI, sem processamento pesado no render thread;
- políticas de envio de texto/áudio que preservem a seleção explícita de provider/model e a regra DEC-018 contra hot-swap durante geração;
- cancelamento e revogação que alcancem o adapter de áudio;
- instrumentação minimizada para CPU, RAM, latência de wake, latência de endpoint e TTFT, sem gravar conteúdo.

Não criar crate adicional sem decisão de arquitetura. Não implementar concorrência paralela de reconhecedores sem justificativa e medição. Avaliar o custo de manter wake detection ativa e o custo de reconhecimento contínuo em hardware real.

## 8. Fontes consultadas

Referências ao repositório público CapriCore:
- Repositório e licença: https://github.com/CapriChooms/CapriCore
- Release Afterglow 1.5.0: https://github.com/CapriChooms/CapriCore/releases/tag/v1.5.0
- Release 1.5.2: https://github.com/CapriChooms/CapriCore/releases/tag/v1.5.2
- Guia de habilidades: https://github.com/CapriChooms/CapriCore/blob/v1.5.2/docs/readme/skills.md
- Wake phrase e feedback: https://github.com/CapriChooms/CapriCore/blob/v1.5.2/docs/wake-phrase.md
- Configuração ASR: https://github.com/CapriChooms/CapriCore/blob/v1.5.2/config/companion-asr.json
- Gate de palavra de ativação: https://github.com/CapriChooms/CapriCore/blob/v1.5.2/apps/desktop/wake-phrase.mjs
- Serviço de microfone e estados de conversa: https://github.com/CapriChooms/CapriCore/blob/v1.5.2/apps/desktop/microphone-service.mjs
- Captura de microfone: https://github.com/CapriChooms/CapriCore/blob/v1.5.2/apps/desktop/renderer/microphone.mjs
- Controle de computador em tempo real: https://github.com/CapriChooms/CapriCore/blob/v1.5.2/docs/computer-control.md
- Arquitetura: https://github.com/CapriChooms/CapriCore/blob/v1.5.2/docs/architecture.md
- Segurança: https://github.com/CapriChooms/CapriCore/blob/v1.5.2/docs/SECURITY.md

## 9. Limitações da pesquisa

- O comportamento descrito corresponde à documentação e ao código públicos consultados; não foi executada uma instalação nem um teste físico de microfone do CapriCore.
- Resultados de latência/CPU de outro equipamento não são garantias para a Capri.
- Detecção fonética/ASR não pode ser tratada como autenticação.
- O repositório pode evoluir após a data de consulta; revalidar tag, commit, licença, dependências e APIs no momento de eventual implementação.
- Esta pesquisa não promove nenhum critério a PASS e não altera a decisão M0016.
