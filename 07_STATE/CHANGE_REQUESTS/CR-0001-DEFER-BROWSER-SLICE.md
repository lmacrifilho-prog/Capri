# CR-0001 — separar o primeiro slice MCP da entrega Browser

- **Solicitante:** proposta técnica para decisão do responsável do produto.
- **Data:** 2026-12-25.
- **Estado:** `APPROVED`.
- **Decisor/aprovador:** responsável do produto; aprovação expressa em 2026-12-30 (America/Sao_Paulo), nesta conversa.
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

**APROVADA — DEC-022, em 2026-12-30 (America/Sao_Paulo).** O responsável aprovou expressamente a CR-0001 nesta conversa. A aprovação autoriza o desdobramento MCP/Browser e o encerramento definitivo de M0012 no escopo MCP; não autoriza merge, release, publicação nem alteração direta em `main`.

## Arquivos/IDs atualizados após aprovação

A decisão está refletida em `02_PRODUCT/REQUIREMENTS.md`, `02_PRODUCT/ACCEPTANCE_TRACEABILITY.md`, `02_PRODUCT/OPEN_PRODUCT_DECISIONS.md`, `04_ROADMAP/ROADMAP.md`, `04_ROADMAP/PHASE_GATES.md`, `05_MISSIONS/INDEX.md`, `05_MISSIONS/M0012_INTEGRACAO_EXTERNA_E_NAVEGADOR_MCP.md`, `05_MISSIONS/M0017A_BROWSER_ISOLADO_E_FILE_CHOOSER.md`, `05_MISSIONS/M0017_AUDITORIA_GERAL_SEGURANCA_E_TESTES_DE_SISTEMA.md`, `07_STATE/MISSION_BOARD.md`, `07_STATE/RISK_REGISTER.md`, `07_STATE/BACKLOG.md` e `01_GOVERNANCE/DECISION_LOG.md`. `M0012` não será reaberta; o trabalho Browser, R5 e R2/R8 permanece nas missões designadas, sem waiver.

## DECISÃO APROVADA — 2026-12-30

**DEC-022 — Aprovação integral da CR-0001.** O responsável aprovou expressamente o desdobramento e a regra de não reabertura da M0012.

### Escopo e destino vinculantes

1. **M0012 é encerrada como DONE exclusivamente para FR-014-MCP**, preservando os sete ACs existentes (`AC-M0012-01..07`) e seus 7/7 PASS. Os critérios ficam restritos ao slice MCP controlado. O Browser não é considerado entregue por M0012.
2. **FR-014 permanece Must na Capri 1.0**, dividido em `FR-014-MCP` (M0012) e `FR-014-BROWSER` (M0017A). O FR-014 agregado só estará satisfeito quando ambos os sub-requisitos forem PASS.
3. M0017A é inserida imediatamente antes da auditoria M0017, sem renumerar M0013–M0019 e sem usar IDs M0020–M0031. Dependências: M0003, M0004, M0009 e M0012 DONE. M0017 permanece condicionado a M0017A DONE.
4. **M0012 não será reaberta.** Qualquer correção, implementação, teste adicional ou atualização futura relacionada a Browser pertence exclusivamente a M0017A ou a CR/ADR posterior. Nenhuma dependência futura poderá solicitar alteração da missão M0012 encerrada.
5. `M0012-R6` / `FR-014-BROWSER` são transferidos para M0017A. `M0012-R5` (licenças das crates internas Capri) e os resíduos `M0012-R2`/`M0012-R8` (resolver DNS nativo) são transferidos à revisão de risco e supply chain de M0017.
6. A transferência **não aceita riscos, não os fecha e não reduz requisitos Must**. M0017 deve resolver ou obter aceitação humana explícita para R2/R5/R8 antes da recomendação GO da release.
7. O protótipo Browser existente pode ser inspecionado/reutilizado em M0017A, mas permanece inativo/fail-closed e não conta como prova de entrega.
8. A execução experimental Dev 161 já iniciada pode terminar e ser preservada como evidência histórica; não bloqueia M0013 nem o encerramento de M0012. Nenhuma pesquisa adicional de runtime está autorizada dentro de M0012.
9. A PR #32 permanece aberta/Draft e sujeita a revisão e autorização de merge separadas. Esta decisão não autoriza merge, release, publicação nem mudança direta em `main`.

### Mudanças obrigatórias de rastreabilidade

- Atualizar requisitos, rastreabilidade, decisão de produto, fichas M0012/M0017, índice, roadmap, phase gates, board, backlog, risk register e project state.
- Criar `05_MISSIONS/M0017A_BROWSER_ISOLADO_E_FILE_CHOOSER.md` com ACs próprios, runtime de produção, perfil isolado, proxy obrigatório e comportamento fail-closed.
- Manter PD-M0002-05 parcialmente aberto até FR-014-BROWSER ser concluído.
- Registrar M0013 como READY porque suas dependências próprias estão DONE por evidência.

### Regra final de não retorno

Após o registro de M0012 como DONE no escopo MCP, a missão é imutável para fins de execução. Browser, licenças e resíduos DNS serão tratados nos novos pontos de rastreabilidade. O projeto não deve solicitar retorno à M0012 para concluir a Capri 1.0.
