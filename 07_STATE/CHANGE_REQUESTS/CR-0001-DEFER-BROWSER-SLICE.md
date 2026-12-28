# CR-0001 — separar o primeiro slice MCP da entrega Browser

- **Solicitante:** proposta técnica para decisão do responsável do produto.
- **Data:** 2026-12-25.
- **Estado:** `DRAFT — AWAITING HUMAN DECISION`.
- **Decisor/aprovador:** responsável do produto (não aprovado).
- **Relacionada:** M0012, FR-014, PD-M0002-05, risco M0012-R6.

## Problema e evidência

FR-014 está classificado como Must e cobre browser/MCP explicitamente. PD-M0002-05 continua OPEN. A arquitetura `03_ARCHITECTURE/MCP_AND_BROWSER_INTEGRATION.md` determina perfis isolados, escopo de sessão, downloads/uploads, cookies, autenticação e permissões por domínio. O item 5 da M0012 também prevê definir perfil de browser.

A entrega MCP (registry, Streamable HTTP discovery, catálogo/revisão, revogação e guard no Dispatcher) passou nos sete ACs delimitados. Desde a redação original desta CR, o branch integrado também passou a conter um primeiro adapter WebView2: cria perfil efêmero exclusivo por sessão sob diretório com ACL auditada, executa em modo privado, desabilita SSO do sistema e extensões, bloqueia permissões, pop-ups e downloads, e exige o proxy de saída. Isso corrige a afirmação histórica de que não existe código de perfil isolado. Contudo, a implementação ainda não foi aceita como Browser entregue: o smoke não comprovou cancelamento de seletor no browser process, a navegação permanece bloqueada por fail-closed e os File System Access pickers ainda não foram validados. O risco M0012-R6/FR-014-BROWSER permanece OPEN. Marcar M0012 DONE sem concluir este gate ou reatribuir formalmente o escopo continuaria deixando um requisito Must incompleto.

## Estado atual

- M0012: 7/7 AC PASS para o slice MCP documentado, mas a missão permanece IN_PROGRESS.
- Browser pessoal/estado de navegador do usuário não é reutilizado. O código atual cria perfil novo por sessão e limpa o diretório ao encerrar; cookies existentes, SSO e extensões não são compartilhados. Downloads e permissões são bloqueados. Ainda não há prova aceita de cancelamento de file chooser browser-process, nem teste dos três tipos de File System Access picker; por isso a navegação para o destino solicitado continua bloqueada pelo gate.
- PR #32 é o candidato integrado vigente, Draft/aberta e não mesclada. A referência histórica à PR #22 pertence ao snapshot de 2026-12-25.
- DEC-020 permanece aprovada para o primeiro slice MCP; esta CR não altera OAuth, credentials, STDIO, execução remota ou política de segurança.

## Proposta

1. Manter FR-014 como requisito **Must** da Capri 1.0.
2. Desdobrar a rastreabilidade em dois resultados: **FR-014-MCP** (slice MCP controlado) e **FR-014-BROWSER** (perfil isolado, escopo de sessão, políticas e ciclo de vida do browser). O identificador FR-014 original permanece como requisito agregado até os dois resultados serem entregues.
3. Tratar M0012 como missão do primeiro slice MCP e mover a entrega FR-014-BROWSER para uma missão futura, com ID/posição definidos em atualização aprovada do roadmap.
4. Somente após a aprovação desta CR, atualizar a missão, a matriz de rastreabilidade, PD-M0002-05 e o roadmap. Não marcar browser como entregue ou N/A.
5. Manter browser indisponível até a missão futura implementar e testar o isolamento. Sessões pessoais, cookies existentes e downloads automáticos continuam proibidos.

## Alternativas (incluindo não alterar)

- **A — completar Browser isolado agora em M0012:** preserva o escopo original e continua a partir do adapter WebView2 já presente. Ainda exige provar o contrato browser-process, cobrir HTML input e File System Access pickers, revisar a política de navegação/origens e demonstrar ciclo de vida/limpeza em CI. O gate de navegação permanece bloqueado até a prova.
- **B — aprovar o desdobramento proposto:** permite fechar o slice MCP depois dos outros gates do DoD, mantendo a parte Browser como Must e com missão futura rastreável. **Recomendação técnica**, caso a prioridade seja encerrar o slice MCP sem remover requisito da 1.0.
- **C — não alterar:** M0012 permanece aberta até que browser isolado seja implementado dentro da própria missão.

## Impacto em requisitos, missões, arquitetura, dados e APIs

- Requisito: nenhum Must é removido; apenas a unidade de entrega e rastreabilidade é dividida.
- Missões: M0012 só pode ser encerrada no escopo MCP após a aprovação e atualização formal; a missão futura do browser deve ser criada no roadmap.
- Arquitetura/APIs/dados: nenhuma mudança imediata; a solução do browser será projetada na missão posterior.
- Compatibilidade: sem mudança de plataforma.
- Testes: browser profile, sessão, cookies, permissões por domínio, navegação/redirects, downloads/uploads e limpeza/revogação precisam de testes próprios na missão futura.

## Segurança, privacidade, licenças e compatibilidade

- Nenhum navegador pessoal, sessão pessoal, cookie, senha ou extensão será reaproveitado.
- O browser ficará indisponível até existir perfil dedicado e vazio com isolamento demonstrável.
- Não habilitar upload, download ou autenticação automática.
- Esta CR não aceita risco residual nem concede permissão sensível; limita-se à sequência de entregas.

## Migração/rollback

- Antes da aprovação: não alterar FR-014, baseline, roadmap ou estado da missão.
- Se aprovada: registrar a subdivisão de FR-014, criar missão futura e atualizar PD-M0002-05, matriz de rastreabilidade, board e handoff.
- Se rejeitada: manter M0012 IN_PROGRESS e implementar browser conforme o escopo original.
- Se a missão futura não for criada/rastreada: M0012 não pode ser fechada com base nesta proposta.

## Risco residual

O browser isolado não estará disponível até a conclusão da missão futura. FR-014 continua Must da 1.0 e permanece parcialmente aberto. Esta CR não cobre auditoria de supply chain nem aceitação dos resíduos DNS/runtime R2/R8; esses são gates separados do DoD de M0012.

## Decisão e data

**PENDENTE — nenhuma aprovação presumida.** A atualização factual de 2026-12-28 não aprova esta CR, não altera FR-014/PD-M0002-05 e não autoriza fechamento da missão.

## Arquivos/IDs atualizados após aprovação

Apenas após decisão expressa: `02_PRODUCT/REQUIREMENTS.md`, `02_PRODUCT/ACCEPTANCE_TRACEABILITY.md`, `02_PRODUCT/OPEN_PRODUCT_DECISIONS.md`, `04_ROADMAP/ROADMAP.md`, `04_ROADMAP/PHASE_GATES.md`, `07_STATE/MISSION_BOARD.md`, M0012 e a nova missão futura. Até lá, nenhuma baseline é alterada.
