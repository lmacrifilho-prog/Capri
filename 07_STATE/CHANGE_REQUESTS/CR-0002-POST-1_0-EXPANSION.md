# CR-0002 — Programa de evolução pós-Capri 1.0
## Desempenho sistêmico, experiência visual, adaptação de IA local, inferência Rust e computação distribuída

- **Solicitante:** responsável do projeto.
- **Estado:** `APPROVED`.
- **Aprovação humana:** confirmação explícita do responsável do projeto (“Sim”) em 2026-12-30 (America/Sao_Paulo), aprovando a CR-0002, a criação do programa pós-1.0 M0020–M0031 e a preservação das missões M0013–M0019.
- **Repositório oficial:** `lmacrifilho-prog/Capri`.
- **Escopo desta CR:** proposta de expansão do roadmap após a conclusão formal da Capri 1.0.
- **Missões candidatas:** M0020–M0031 (IDs propostos; só se tornam missões oficiais após aprovação e inclusão controlada no índice/roadmap).
- **Missão ativa no momento da redação:** M0012.
- **Não altera:** a baseline aprovada CAPRI-1.0-RB-0.1, M0012, PR #32, a branch ativa ou `main`.

---

## 1. Problema e motivação

Os prompts apresentados pelo responsável descrevem um programa integrado de evolução da Capri em cinco dimensões interdependentes:

1. Diagnosticar e reduzir desperdício computacional, arquitetural, gráfico, de memória, I/O, armazenamento, concorrência e compilação.
2. Elevar a qualidade visual e a usabilidade de todas as telas sem transformar a aplicação em uma interface pesada ou em um produto web.
3. Adaptar automaticamente o uso de CPU, RAM, GPU, VRAM, NPU e armazenamento, respeitando os limites reais do equipamento.
4. Desenvolver progressivamente uma infraestrutura nativa de análise e inferência local em Rust, para além do controle superficial de provedores existentes.
5. Permitir que a Capri utilize, de maneira voluntária, autenticada, limitada e mensurável, recursos de outros computadores, dispositivos Android e sessões temporárias legitimamente disponibilizadas por serviços externos.

Também foi solicitado estudar o projeto **DeskDive** como referência e avaliar a possibilidade de reaproveitamento seletivo de suas ideias e componentes.

A Capri atual foi concebida como um modular monolith desktop Rust + GPUI, com quatro crates principais, SQLite, Provider Gateway, Policy Engine central, Effect Dispatcher, execução controlada, persistência local e governança baseada em missões. A expansão não pode contornar essas fronteiras nem transformar uma coleção de integrações em microserviços desconexos.

A proposta não é implementar tudo de uma vez. É transformar os prompts em uma sequência de missões pequenas o bastante para serem revisadas, testadas e revertidas, mantendo todas as áreas com a mesma importância de planejamento.

## 2. Estado atual e limites que não podem ser presumidos como concluídos

A consulta ao repositório oficial em 2026-12-30 confirmou:

- M0012 continua `IN_PROGRESS / NOT_READY_FOR_DONE`.
- PR #32, `integration(M0012-browser-supply-chain}`, está aberta, Draft e não mesclada.
- `main` permanece em `4940282a88f95b113654cf379df26d96cdd484f2`.
- A missão M0012 ainda possui gates de Browser, supply chain/licenciamento e riscos residuais de DNS/runtime. Os 7/7 PASS descritos nos documentos atuais referem-se ao slice MCP delimitado, não ao encerramento integral de M0012.
- A DAG já reserva M0013–M0019:
  - M0013 — Computer Use: inspeção somente leitura.
  - M0014 — Computer Use: interação controlada.
  - M0015 — Painel integrado de desenvolvimento e operação.
  - M0016 — Decisão de voz e avatar.
  - M0017 — Auditoria geral, segurança e testes de sistema.
  - M0018 — Empacotamento, instalação e documentação.
  - M0019 — Release Capri 1.0 e encerramento do plano.

Portanto, o identificador M0013 usado em um dos prompts para Adaptive Inference está ocupado e não pode ser reutilizado. A proposta reserva, provisoriamente, M0020 em diante para o programa de expansão.

### Decisões de produto existentes

- DEC-002: Rust + GPUI.
- DEC-005: branch por missão, PR e merge mediante aprovação humana.
- DEC-006: Windows 10 22H2 como alvo histórico/de compatibilidade e Windows 11 secundário; compatibilidade precisa ser comprovada por ambiente.
- DEC-010: integração GitHub direta, quando conectada e autorizada.
- DEC-013: Ollama local como provider inicial; descoberta dinâmica; identidade do modelo verificada; seleção de perfil/modelo sob controle explícito do usuário.
- DEC-018: o modelo usado por uma geração permanece fixo até seu estado terminal; não há hot-swap durante geração.
- DEC-019: a visibilidade pública atual do repositório foi expressamente aceita.
- DEC-020: primeiro transporte MCP delimitado, sem OAuth/bearer, STDIO ou execução remota automática.

A expansão proposta pode exigir novas decisões e alterações de baseline. Até que tais decisões sejam aprovadas, as decisões vigentes continuam prevalecendo.

## 3. Resultado pretendido

Evoluir a Capri, em etapas, para uma plataforma desktop profissional, leve, segura e adaptativa, capaz de:

- conhecer seus recursos computacionais reais;
- ajustar a concorrência e o uso de recursos sob limites explícitos;
- medir o desempenho do provider/modelo sem coletar conteúdo privado;
- analisar formatos e requisitos dos modelos compatíveis;
- planejar memória, cache, armazenamento e execução;
- executar inferência nativa em Rust quando houver uma solução tecnicamente viável e validada;
- conectar nós voluntários e distribuir tarefas quando o ganho real compensar comunicação e sincronização;
- preservar tarefas e checkpoints no armazenamento autorizado do usuário;
- utilizar Android e ambientes externos temporários somente dentro dos limites técnicos, contratuais e de segurança aplicáveis;
- apresentar tudo isso por uma interface GPUI coerente, acessível e eficiente.

O objetivo não é maximizar o tamanho do modelo, o número de dispositivos ou um benchmark isolado. O objetivo é maximizar o resultado útil, com qualidade, latência, estabilidade, memória, custo e segurança medidos em conjunto.

---

## 4. Programa de missões candidatas

Os IDs abaixo são uma proposta de organização. Não criar arquivos de missão, não alterar o índice, não liberar dependências e não iniciar implementação até a aprovação desta CR e até a governança permitir a missão correspondente.

### M0020 — Auditoria sistêmica, profiling e baseline de desempenho

**Objetivo:** primeira entrega obrigatória do programa. Fazer uma auditoria abrangente e somente de leitura da Capri real.

**Escopo:**
- Inspecionar Domain, Application, Infrastructure e Desktop.
- Auditar CPU, RAM, working set, private bytes, alocações, threads, locks, filas, backpressure, inicialização, responsividade, renderização GPUI, ciclo de vida e encerramento.
- Auditar agentes, ferramentas, provider/Ollama, contexto, streaming, persistência, SQLite, Browser/MCP, rede, dependências, Cargo features, Cargo.lock, CI, tempos de compilação e tamanho do executável.
- Identificar código morto/duplicado, operações síncronas bloqueantes, clonagens, alocações, consultas redundantes, contenção, inicializações desnecessárias e pontos de acoplamento.
- Avaliar ferramentas de profiling disponíveis antes de instalar novas dependências.
- Propor baseline reproduzível e medição antes/depois, com hardware, SO, toolchain, build profile, conjunto de dados, cenários, número de repetições, mediana e percentis quando apropriado.
- Para cada oportunidade registrar localização, evidência, causa provável, confiança, ganho esperado, custo, risco, teste e rollback.

**Primeira entrega obrigatória:** relatório de auditoria, baseline proposta, diagnóstico priorizado e plano de otimização. Nenhuma alteração de código nesta primeira fase.

**Critérios de aceitação iniciais:** cobertura das quatro camadas e dos subsistemas citados; diagnóstico com localização/evidência; baseline reproduzível ou limitações documentadas; prioridades e riscos; nenhuma alteração de código durante o diagnóstico.

### M0021 — Revisão visual completa, UX e Design System GPUI

**Objetivo:** tornar a Capri visualmente consistente, profissional, acessível e leve em todas as telas efetivamente implementadas.

**Escopo:**
- Inventariar rotas, telas, estados, componentes, formulários, diálogos, navegação e tokens existentes.
- Inspecionar o código Rust/GPUI e executar a aplicação real no Windows para capturar e inspecionar as telas disponíveis.
- Criar registro rastreável de problemas `VIS-XXX`, com evidência, tela/estado, impacto, gravidade P0–P3, causa técnica, proposta, componentes e testes.
- Estudar Fluent 2, documentação GPUI da revisão efetivamente pinada, WCAG 2.2 e heurísticas de usabilidade.
- Definir identidade, hierarquia, tipografia, cores semânticas, espaçamento e ícones consistentes.
- Criar tokens e componentes reutilizáveis somente quando justificados.
- Avaliar modularização incremental da apresentação, inclusive a concentração de código no arquivo principal, sem reescrita integral.
- Revisar Visão geral, Conversas, Provedores, Ferramentas, Skills, Agentes, Browser/MCP, Computer Use e Painel operacional, além das rotas realmente encontradas.
- Cobrir estados normal, vazio, carregamento, erro, interação e janela reduzida quando aplicáveis.
- Validar foco, teclado, semântica, contraste, escala/DPI e dimensões diferentes de janela.
- Produzir capturas antes/depois, matriz de cobertura, revisão independente e medição de CPU/RAM/responsividade.

**Restrições:** Rust + GPUI; sem React, JavaScript, TypeScript, HTML/CSS/Tailwind, WebView ou frontend paralelo como substituto da UI nativa. Nenhum trabalho de rede/disco/parsing pesado na thread de renderização. Não criar dados fictícios em produção, efeitos gráficos custosos ou animações permanentes.

**Critérios:** inventário completo; identidade e Design System documentados; consistência; responsividade; acessibilidade verificada; evidência gráfica antes/depois; ausência de regressão relevante; integridade funcional preservada; revisão independente.

### M0022 — Estudo técnico e adaptação seletiva do DeskDive

**Referência solicitada:** https://github.com/lymvista/deskdive

**Objetivo:** avaliar o que pode ser aprendido ou adaptado do DeskDive sem copiar cegamente outro produto nem quebrar a arquitetura da Capri.

**Escopo de pesquisa:**
- Inspecionar arquitetura, protocolos, captura, observação visual, interação, limites de sessão, takeover físico, Stop, confirmação local, MCP, isolamento, ciclo de vida, testes, CI, dependências, binários e compatibilidade de plataforma.
- Separar código próprio do DeskDive, dependências e componentes de terceiros listados em NOTICE.
- Conferir licença de cada parte que eventualmente seria reaproveitada, obrigações de atribuição, notices, arquivos modificados, dependências transitivas e compatibilidade com a política de dependências da Capri.
- Comparar com M0013/M0014 já previstos para Computer Use e com o Policy Engine/Effect Dispatcher existentes.
- Identificar capacidades aproveitáveis, capacidades incompatíveis e lacunas que devem continuar sendo desenvolvidas independentemente.
- Avaliar captura, observação, pausa por entrada física, liberação de teclas, confirmação local não contornável pelo agente, isolamento e protocolo MCP como referências de desenho.

**Limites:** “copiar DeskDive” não significa importar o repositório inteiro, substituir GPUI, trocar a arquitetura da Capri, importar uma UI TUI, introduzir outro runtime ou contornar Policy Engine. Só recomendar portabilidade de componentes pequenos quando licença, segurança, compatibilidade, manutenção, custo e benefício estiverem demonstrados. Não usar números de benchmark upstream como resultados da Capri.

**Critérios:** matriz de componentes e licenças; threat model comparativo; compatibilidade com quatro crates e GPUI; decisão documentada para cada componente (reutilizar, adaptar independentemente, estudar ou rejeitar); plano de integração e atribuição, caso aplicável.

### M0023 — Capri Adaptive Runtime (CAR) e Automatic Local AI Optimizer

**Objetivo:** construir uma camada única e coordenada de adaptação de recursos, priorizando otimizar o que já existe antes de substituir providers ou motores.

**Escopo:**
- Hardware Profiler: CPU, arquitetura, núcleos/threads, SIMD, memória total/disponível/pressão, uso do processo, GPU/VRAM/NPU apenas com fonte confiável, armazenamento e recursos realmente controláveis. Dados não conhecidos permanecem `UNKNOWN`.
- Adaptive Resource Governor: controlador único para AgentOrchestrationRunner e ToolDispatcher, sem dois schedulers independentes nem dupla reserva de workers.
- Considerar pressão de CPU/RAM, filas, tarefas, I/O versus CPU, custos observados, budgets, deadlines, cancelamento e exclusividade.
- Preservar `HARD_MAX_CONCURRENCY`, `MAX_ACTIVE_TOOL_WORKERS`, budgets e todas as permissões atuais.
- Implementar hysteresis, estabilização, proteção contra starvation, fallback conservador, coordenação e shutdown.
- Inference Profiler: medir tempo de fila, TTFT, duração, tokens/s, contagem informada pelo provider, falhas/timeouts e estimativas de recursos, distinguindo observação de estimativa.
- Vincular medições à identidade/digest/revisão do modelo. Não contar bytes como tokens.
- Auto-benchmark reproduzível com baseline, concorrência e condições de carga controladas, sem benchmarks pesados na inicialização.
- Reotimizar gradualmente quando hardware/recursos mudarem; aprender somente a partir de dados agregados locais e minimizados.
- Permitir recomendações e configuração automática de parâmetros dentro dos limites e da política autorizada.

**Conciliação obrigatória sobre escolha de modelo:** o prompt pede seleção automática, enquanto DEC-013 e DEC-018 preservam seleção explícita e proíbem hot-swap durante geração. A proposta deverá apresentar alternativas e um Change Decision específico. Até aprovação, o runtime não troca silenciosamente o modelo escolhido, não descarrega ou substitui modelo em geração, não baixa modelos automaticamente e não altera identidade/digest. Um eventual “modo automático” deve ser opt-in e limitado aos perfis/modelos previamente autorizados; nunca pode contornar permissões ou custos.

**Referências a avaliar, não adotar automaticamente:** `llm-vram-offload`, `llama.cpp` (como comparação de comportamento e capacidades expostas) e `Cera` (estudo isolado; não integrar em produção nesta missão).

**Critérios:** métricas corretas e não inventadas; controlador coordenado; limites rígidos preservados; decisões determinísticas em testes simulados; nenhuma operação na thread GPUI; benchmark reproduzível; CI Windows e regressão de segurança; dependências/licenças/advisories/SBOM auditados.

### M0024 — Model Analyzer e Adaptive Memory Planner

**Objetivo:** compreender com segurança os formatos e os requisitos estruturais de modelos antes de tentar executá-los.

**Escopo:**
- Analisar arquitetura, camadas, tensores, dimensões, parâmetros totais/ativos, MoE, especialistas por token, embeddings, atenção, KV cache, quantização, contexto e requisitos de memória.
- Começar por GGUF apenas após confirmar que é a escolha adequada para a arquitetura atual.
- Distinguir identificação de formato, interpretação estrutural e capacidade efetiva de execução.
- Recusar formatos/arquiteturas desconhecidos de forma explícita.
- Validar offsets, tamanhos, overflow, limites de leitura, integridade, metadados e hashes.
- Planejar RAM/VRAM para pesos residentes, KV cache, buffers, processamento, prefetch e reserva do sistema.
- Comparar estratégias seguras de residência/offload sem consumir toda a memória livre.
- Separar modelos densos, MoE, híbridos, atenção esparsa, recorrentes e grandes embeddings; não aplicar estratégias MoE a modelos densos.

**Critérios:** formatos explicitamente suportados; parser fail-closed; testes de arquivo malformado, overflow e limites; planos de memória determinísticos/reproduzíveis; recusas claras; nenhuma alegação de execução real baseada somente em análise.

### M0025 — Adaptive Storage Streaming, Expert Cache e otimização de precisão

**Objetivo:** reduzir pressão de memória e o custo de carregar modelos grandes, condicionado à arquitetura realmente suportada.

**Escopo:**
- Leitura assíncrona/paralela com limites, buffers reutilizáveis/alinhados conforme API e dispositivo, cancelamento e fallback seguro.
- Prefetch e sobreposição de I/O com computação quando a arquitetura permitir.
- Estratégias diferenciadas para HDD, SSD SATA, NVMe e armazenamento externo autorizado; medir aleatoriedade/latência, não só throughput sequencial.
- Avaliar cache de segmentos/pesos e prefetch para reduzir acessos repetidos em HDD.
- Para arquiteturas MoE efetivamente suportadas, cache de especialistas com frequência, custo de carregamento e política de substituição, sem remover especialistas em uso.
- Criar Analyzer de sensibilidade/quantização: divergência KL, sensibilidade por tensor/camada/especialista, alocação de bits por orçamento e preservação de matrizes sensíveis.
- Investigar Trellis quantization e bit planes somente para formatos criados/preparados e validados para esse uso.
- Separar análise, planejamento, conversão, validação de qualidade e publicação do artefato.
- Nunca modificar modelo original destrutivamente; guardar proveniência, hashes, licença e parâmetros da conversão.
- Comparar modelos residentes e streaming sob o mesmo hardware e condições.

**Referências:** métodos de Janas-LLM e LookAtMyQuant como referências de pesquisa, não como autorização de copiar seus runtimes. O Janas-LLM tem licença GPL-3.0-or-later e não deve ser incorporado ao código da Capri. LookAtMyQuant está sob MIT segundo a referência fornecida, mas implementações em outras linguagens não são para se tornarem o núcleo da Capri; os métodos deverão ser reimplementados independentemente em Rust após auditoria.

**Critérios:** testes de limites, cancelamento, concorrência, integridade e substituição; benchmark HDD/SSD quando disponível; qualidade comparada em tarefas representativas; metadados completos; ausência de modificação destrutiva; limitações por backend documentadas.

### M0026 — Native Rust Inference Engine e integração progressiva

**Objetivo:** construir e integrar um primeiro caminho funcional de inferência nativa Rust, sem criar uma fachada que apenas delegue toda a execução a um runtime de outra linguagem.

**Escopo:**
- Implementar em Rust a lógica principal: model runtime, scheduler, kernels suportados, adapters de CPU e aceleradores e ciclo de vida.
- Investigar CPU/SIMD, GPU/NPU, quantizações e backends disponíveis por meio de APIs/bindings Rust compatíveis.
- Avaliar processamento separado de prompt e geração, KV cache, alocação, cancelamento, inicialização, encerramento e isolamento.
- Selecionar uma arquitetura de modelo delimitada para o primeiro vertical slice de execução end-to-end.
- Avaliar speculative decoding (draft model, MTP/EAGLE ou equivalente) somente quando compatibilidade e equivalência do algoritmo forem demonstradas; desativar quando não comprovado.
- Comparar com Ollama nas mesmas condições. Ollama permanece provider compatível/aprovado conforme DEC-013; qualquer substituição ou ampliação exige CR/ADR.
- Usar `mistral.rs`, `llama.cpp` e outras implementações como referências para comparação, verificando código, licenças, linguagem, backends e dependências. RPC experimental não é considerado seguro ou pronto sem auditoria.
- Recusar explicitamente operações ou arquiteturas não suportadas.

**Regra de implementação:** todo código novo pertencente ao núcleo de inferência da Capri será Rust. Não introduzir motores centrais em C/C++, Python, Swift, Objective-C ou CUDA C; não usar wrappers Rust que deleguem a execução principal a esses motores; não usar build.rs para contornar a regra. APIs de SO/drivers e bindings/crates Rust podem ser utilizados quando seguros e aprovados. Preservar `#![forbid(unsafe_code)]` onde já estabelecido. Quando algo não for viável em Rust de forma segura, registrar `unsupported`, não simular funcionalidade.

**Critérios:** inferência real end-to-end para o primeiro modelo/arquitetura suportado; comparativo reproduzível com Ollama; métricas de qualidade e desempenho; limites de memória; cancelamento/shutdown; CI; auditoria de dependências/licenças; prova de que o caminho principal é implementado em Rust.

### M0027 — Distributed Compute Fabric: fundação de cluster e segurança dos nós

**Objetivo:** criar a fundação de computação distribuída, começando por dois computadores voluntários e tarefas independentes de baixo acoplamento.

**Escopo:**
- Device Registry: identidade, arquitetura, SO, CPU, RAM, GPU/VRAM/NPU quando verificáveis, armazenamento, rede, latência e disponibilidade.
- Node Agent Rust com baixo consumo ocioso, autenticação mútua, isolamento, permissões explícitas, quotas, cancelamento cooperativo, relatórios, revogação e shutdown.
- Resource Broker para orçamento de CPU/RAM e outros recursos somente quando houver controle real suportado por SO/driver. Distinguir limite imposto de estimativa.
- Descoberta em LAN, Ethernet/Wi-Fi e comparação de transportes (TCP, QUIC, Iroh etc.) baseada em manutenção, segurança, licença, compatibilidade e medição.
- Provar comunicação autenticada e execução de uma tarefa autorizada entre dois computadores.
- Começar por task parallelism em tarefas realmente independentes.
- Proteger o host principal: nó remoto recebe apenas payload e escopo necessários; nunca ganha acesso geral a arquivos, credenciais, processos, shell ou ações desktop.
- Identidade por nó, mTLS/criptografia, proteção contra replay, limites de mensagens, egress controlado, auditoria sanitizada, revogação e fail-closed.

**Critérios:** descoberta; conexão autenticada entre dois computadores; cotas CPU/RAM comprovadas; isolamento; revogação; testes negativos de protocolo; nenhuma execução arbitrária; sem acesso amplo ao host principal.

### M0028 — Distributed Inference, pipeline e model sharding

**Objetivo:** validar inferência distribuída apenas quando a comunicação não anular o benefício.

**Escopo:**
- Comparar execução local, offload CPU/GPU, task parallelism, pipeline parallelism, model sharding e, quando justificável, tensor parallelism.
- Medir largura de banda, latência, serialização, sincronização, transferência dos pesos, cache e probabilidade de desconexão.
- Implementar primeiro pipeline/model sharding para combinações em que a topologia justifique; tensor parallelism fica condicionado a banda alta e medições.
- Demonstrar um modelo maior que a memória individual apenas quando houver capacidade agregada real e suporte backend demonstrado.
- Não declarar RAM somada como memória compartilhada física.
- Separar pesos persistentes, cache, KV cache, buffers, estado de inferência e checkpoints.
- Comparar qualidade, throughput, TTFT e memória com execução local na mesma carga.

**Critérios:** inferência dividida entre computadores; ganho ou perda quantitativamente demonstrados; fallback local; transferência íntegra; ausência de corrupção em desconexão; nenhuma alegação de memória compartilhada inexistente.

### M0029 — Capri Mobile Node para Android

**Objetivo:** permitir que dispositivos Android voluntariamente conectados atuem como nós de computação, sem root ou alteração do sistema.

**Escopo:**
- APK complementar sem root, bootloader desbloqueado ou mudança de ROM.
- Descoberta e inventário de CPU, RAM, GPU/NPU, memória, bateria, temperatura, conectividade e capacidades suportadas.
- Conexões USB/ADB e LAN/Wi-Fi; autenticação e revogação por dispositivo.
- Execução de tarefas/modelos localmente apenas quando suportados.
- Priorizar Rust no núcleo; camada nativa Android apenas como integração mínima necessária e sujeita a aprovação técnica/licença.
- Ciclo de vida: detectar, autenticar, avaliar, reservar, executar, monitorar, suspender, checkpoint, desconectar, liberar recursos e reconectar.
- Na retirada do cabo, interromper novas tarefas e salvar o estado recuperável. Não prometer retomada instantânea após encerramento pelo Android; retomar do último checkpoint íntegro.
- Respeitar bateria, temperatura, memória e limites do proprietário.

**Critérios:** aparelho Android real sem root; registro autenticado; tarefa autorizada; desconexão sem corrupção; retomada quando possível; respeito a limites térmicos/bateria; revogação; sem acesso ao restante do aparelho.

### M0030 — Provedor de computação temporária Google Colab

**Objetivo:** estudar e, se houver mecanismo oficial e documentado compatível com as políticas, usar sessões temporárias autorizadas como provider opcional.

**Escopo:**
- Registrar sessão, usuário/provedor autorizado, hardware descoberto, RAM, acelerador, limitações e duração observada.
- Preparar manifesto de tarefa limitado; disponibilizar apenas dados necessários.
- Salvar resultados/checkpoints fora da memória temporária do runtime e validar integridade no retorno.
- Detectar interrupção/expiração e permitir replanejar em outro nó autorizado.
- Trabalhar com a natureza interativa/temporária do Colab; não transformá-lo em daemon ou servidor genérico permanente.
- Confirmar políticas e mecanismos oficiais vigentes antes de implementação. Na ausência de API oficialmente suportada para uma operação, declará-la não disponível; não simular uma API.

**Proibições absolutas:** rotação de contas para contornar cotas; múltiplas contas para evasão; keep-alive/atividade artificial; proxies remotos; P2P; hospedagem de serviços não permitidos; automação de autenticação que contorne controles; containers ou túneis para evasão de políticas; custos ou serviços pagos iniciados automaticamente; montagem ampla do Google Drive.

**Critérios:** sessão iniciada/autorizada pelo usuário; hardware descoberto de fonte real; tarefa limitada; resultado persistido/verificado; encerramento da sessão tratado; política do provedor respeitada; nenhum mecanismo de evasão.

### M0031 — Scheduler distribuído, topologia adaptativa e recuperação

**Objetivo:** consolidar o scheduler que decide automaticamente onde e como executar tarefas, com base em dados reais e persistência local.

**Escopo:**
- Comparar execução local, nós remotos, Android e sessões temporárias autorizadas.
- Considerar CPU, RAM, GPU/VRAM/NPU, banda, latência, armazenamento, temperatura, energia, custo de sincronização, transferência, disponibilidade e risco de desconexão.
- Escolher localmente quando distribuição não oferecer benefício.
- Criar benchmarks por topologia e aprender de métricas agregadas sem prompts ou dados privados.
- Checkpoints incrementais/periódicos, checkpoints em encerramento voluntário, hashes, transferências retomáveis, detecção de corrupção, recuperação e limpeza controlada.
- Notebook principal mantém persistência autorizada de conversas, manifestos, tarefas e checkpoints; memória temporária remota nunca é fonte única.
- Distinguir armazenamento remoto, execução remota e processamento realmente distribuído.
- Fallback seguro e replanejamento sem duplicar efeitos nem perder trabalho concluído.

**Critérios:** scheduler escolhe alternativas com evidência; checkpoint íntegro; recuperação de desconexão; transferência retomável; ausência de duplicação/perda indevida; fallback local; privacidade e revogação preservadas.

---

## 5. Referências técnicas a investigar — não pré-aprovadas

### Observação/Computer Use
- DeskDive: https://github.com/lymvista/deskdive

### Adaptação e offload local
- llm-vram-offload (referência fornecida no prompt inicial).
- llama.cpp: https://github.com/ggml-org/llama.cpp
- Cera (inferência Rust): identificar e validar o repositório oficial e a tecnologia exata antes de usar.

### Inferência, distribuição e quantização
- RLX: https://github.com/MIT-RLX/rlx
- mistral.rs: https://github.com/EricLBuehler/mistral.rs
- llama.cpp RPC: https://github.com/ggml-org/llama.cpp/tree/master/tools/rpc
- Janas-LLM: https://github.com/prabanta-dev/janas
- LookAtMyQuant: https://github.com/ShinMegamiBoson/lookatmyquant

### Desempenho e GPUI
- Rust/Cargo profiles: https://doc.rust-lang.org/cargo/reference/profiles.html
- Cargo timings: https://doc.rust-lang.org/cargo/reference/timings.html
- Criterion: https://criterion-rs.github.io/book/
- flamegraph: https://github.com/flamegraph-rs/flamegraph
- GPUI: https://github.com/zed-industries/gpui
- GPUI docs: https://gpui.rs/docs/
- WPR/WPA: https://learn.microsoft.com/windows-hardware/test/wpt/introduction-to-wpr
- SQLite query planner: https://www.sqlite.org/queryplanner.html
- SQLite WAL: https://www.sqlite.org/wal.html
- Tokio: https://tokio.rs/
- RustSec: https://github.com/rustsec/advisory-db

### Design e acessibilidade
- Fluent 2: https://fluent2.microsoft.design/
- WCAG 2.2: https://www.w3.org/TR/WCAG22/
- Nielsen Norman Group: https://www.nngroup.com/articles/ten-usability-heuristics/

Cada referência deve ser revalidada por versão, manutenção, licença, compatibilidade, dependências transitivas, segurança e resultados demonstráveis antes de adoção.

## 6. Regras de arquitetura e implementação transversais

1. **Rust como linguagem central:** todo núcleo novo desenvolvido pela Capri deve ser Rust. GPUI continua sendo a interface desktop.
2. **Arquitetura:** preservar Domain / Application / Infrastructure / Desktop, quatro crates principais e modular monolith. Não criar microserviços, um crate por adapter ou arquitetura paralela apenas por conveniência.
3. **Sem substituição de UI:** nenhuma aplicação web para substituir GPUI.
4. **Segurança:** Policy Engine e Effect Dispatcher continuam autoritativos; deny-by-default, least privilege, aprovação humana, auditabilidade e fail-closed.
5. **Sem permissões implícitas:** nenhum agente/nó remoto pode receber shell arbitrário, acesso amplo ao filesystem, credenciais, processos ou controle desktop não autorizado.
6. **Limites:** budgets finitos, concorrência máxima existente, timeouts, cancellation, backpressure, quotas e shutdown explícitos.
7. **Observabilidade:** métricas agregadas, locais e minimizadas; não registrar prompts, respostas, segredos, conteúdo de documentos ou caminhos privados sem necessidade e aprovação.
8. **Modelo:** digest, identidade, revisão e capabilities verificados; não fazer hot-swap durante geração; provider aprovado não pode ser substituído unilateralmente.
9. **Dependências:** auditar licença, origem, manutenção, MSRV, alvos, dependências transitivas, vulnerabilidades, impacto no Cargo.lock, SBOM e benefício mensurável.
10. **Licenças:** não incorporar código GPL ao núcleo proprietário/licenciamento ainda pendente da Capri. Métodos podem ser estudados e reimplementados independentemente quando juridicamente permitido; manter attribution/NOTICE quando código for reutilizado sob licença permissiva.
11. **Sem linguagens alternativas no núcleo:** não usar C/C++/Python/Swift/Objective-C/CUDA C como motor principal de inferência. APIs do SO/drivers com bindings Rust só após revisão.
12. **Plataforma:** preservar os alvos de desktop aprovados. Linux/Android como nós remotos exigem build/target e suporte verificados; não implicam portabilidade automática do desktop GPUI.
13. **Provedores externos:** Colab é opcional e temporário; políticas do serviço prevalecem. Sem quotas bypass, conta rotativa, keepalive, proxy ou daemon.
14. **Medição:** medir antes/depois nas mesmas condições. Diferenciar teste simulado, teste de integração e prova em hardware real. Não apresentar resultados upstream como resultados Capri.
15. **Qualidade:** Rustfmt, Clippy, testes, build Release, CI Windows aprovada, evidências, auditoria de licenças e revisão de regressão conforme o escopo.
16. **Governança:** uma missão por vez, dependências obedecendo à DAG; branch exclusiva por missão; PR revisável; nunca fazer merge/release sem autorização humana específica.

## 7. Proposta de DAG e ordem

Dependências preliminares a serem refinadas na criação das missões:

- M0020 é fundação diagnóstica para M0021, M0022, M0023 e para priorização das demais.
- M0021 depende da auditoria M0020; pode ser executada separadamente do runtime.
- M0022 depende de M0020 e deve reconciliar resultados com M0013/M0014 de Computer Use já previstos.
- M0023 depende de M0020 e preserva/integra o runtime atual.
- M0024 depende de M0023 e das decisões de formato/modelos.
- M0025 depende de M0024.
- M0026 depende de M0024/M0025, mas pode ser dividido em protótipo e integração se o primeiro backend exigir escopo menor.
- M0027 depende de M0020/M0023 e da aprovação de arquitetura distribuída.
- M0028 depende de M0026/M0027.
- M0029 depende de M0027 e de um contrato estável de nó.
- M0030 depende de M0027 e de verificação documental de política/API do serviço.
- M0031 depende de evidência das modalidades de execução realmente implementadas em M0028–M0030.

A ordem final e os pontos que podem avançar em paralelo devem ser definidos na DAG aprovada; a regra de uma missão por vez permanece.

## 8. Critérios globais do programa

O programa só poderá ser considerado concluído quando:

- O desempenho de referência estiver medido e reproduzível.
- Problemas sistêmicos relevantes estiverem priorizados e resolvidos ou formalmente aceitos.
- UI, GPUI, acessibilidade e comportamento visual tiverem evidências antes/depois.
- CAR respeitar os limites rígidos e não bloquear a interface.
- Análise de modelos e memória for segura e restrita aos formatos suportados.
- Qualquer inferência nativa tenha execução real, resultado comparado e qualidade avaliada.
- Armazenamento/quantização/cache tiverem evidências de integridade e qualidade.
- O Fabric reconhecer nós, autenticar, limitar, revogar e recuperar tarefas.
- Distribuição provar benefício em cenários específicos, sem alegar memória compartilhada inexistente.
- Android e Colab forem validados em ambientes reais e dentro das regras respectivas, ou marcados claramente como não suportados.
- Nenhum requisito de segurança, privacidade, permissionamento ou governança tenha sido enfraquecido.
- Licenças, dependências, SBOM, CI, evidências e documentação estejam atualizadas.
- Cada missão tenha seus próprios ACs, critérios PASS/FAIL/NOT_VERIFIED e relatório de riscos.

## 9. Impacto em requisitos, arquitetura, plataforma e release

Esta proposta amplia materialmente a visão de produto para além da Capri 1.0: inclui inferência nativa, adaptação automática, cluster de computação, nodes Android, uso de computação externa e mudanças relevantes na autonomia e observabilidade.

Por isso, não deve ser aplicada silenciosamente à baseline CAPRI-1.0-RB-0.1. A recomendação é classificar o programa como **Capri pós-1.0 / expansão de produto**, com baseline e release próprias. Se o responsável desejar antecipar alguma parte para Capri 1.0, será necessária uma decisão específica de escopo e análise de impacto.

A missão ativa M0012 e a PR #32 não devem ser editadas para incluir CAR, inferência, cluster ou redesign visual. As missões M0013–M0019 permanecem reservadas e inalteradas até sua conclusão conforme a DAG atual.

## 10. Alternativas consideradas

- **A — incorporar tudo na Capri 1.0:** não recomendado; amplia excessivamente a baseline aprovada e conflita com as missões M0013–M0019 e a missão M0012 ativa.
- **B — criar um programa pós-1.0 com missões sequenciais e CR própria:** recomendado; mantém a 1.0 estável, preserva a totalidade dos prompts e permite priorização/evidência por missão.
- **C — adicionar apenas ideias ao backlog sem missões:** insuficiente para o volume, dependências, riscos e critérios de aceitação solicitados.
- **D — copiar DeskDive/llama.cpp/Janas/mistral.rs e integrar os componentes em bloco:** rejeitado; licenças, compatibilidade, segurança e arquitetura são diferentes e precisam de revisão individual.

## 11. Migração, rollback e controles

- Antes da aprovação: manter esta CR como proposta; não modificar baseline, requisitos, DEC-013/018, roadmap, M0012, PR #32, branch ativa ou `main`.
- Após aprovação: atualizar o registro de decisões; aprovar baseline de expansão pós-1.0; adicionar missão(ões) ao índice e board; criar os arquivos integrais de missão; definir ACs, riscos e dependências; só então selecionar a primeira missão READY conforme o playbook.
- Cada missão terá branch e PR próprias.
- Rollback de implementação será realizado por PR/revert controlado, preservando evidências e decisões históricas.
- Dependências, formatos, dados e checkpoints deverão possuir migração/recovery explícitos.
- Nenhuma PR será mesclada automaticamente.

## 12. Decisão solicitada

Solicita-se ao responsável do produto que decida:

1. Aprovar ou rejeitar a criação do programa pós-1.0 com as missões candidatas M0020–M0031.
2. Confirmar que M0013–M0019 permanecem inalteradas para a Capri 1.0.
3. Aprovar o princípio de que a otimização automática de parâmetros/recursos pode ser autônoma dentro de limites aprovados, mas que a seleção/troca do modelo seguirá DEC-013/018 até uma decisão explícita de produto sobre um modo automático.
4. Confirmar que DeskDive será primeiro objeto de estudo e adaptação seletiva, não cópia indiscriminada de seu repositório.

**Estado da decisão: APPROVED em 2026-12-30 (America/Sao_Paulo).** A aprovação autoriza formalizar o programa e criar suas missões/documentação em branch e PR próprias. Não autoriza merge, release, alteração da M0012/PR #32 ou `main`, nem troca automática de modelo fora de uma decisão de produto específica.