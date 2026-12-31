# M0021 — Revisão visual completa, UX e Design System GPUI

**Programa:** CAPRI-POST1-EXP-0.1  
**Ordem:** 2  
**Estado inicial:** BLOCKED  
**Dependências:** M0020  
**Progresso inicial:** 0%

## 1. Objetivo

Revisar todas as telas e estados implementados, tornando a experiência consistente, acessível e responsiva sem aumentar o custo de renderização.

## 2. Resultado esperado

Inventário visual, registro VIS-XXX, Design System GPUI, correções graduais, capturas antes/depois e testes.

## 3. Condições de entrada

- Capri 1.0 (M0019) encerrada formalmente por evidência.
- Dependências desta missão em DONE por evidência verificável.
- Esta é a única missão IN_PROGRESS, selecionada conforme DAG/playbook.
- Repositório, branch, HEAD, PRs, CI e working tree acessíveis revalidados; estados não observáveis permanecem NOT_VERIFIED.
- DEC-021 e baseline CAPRI-POST1-EXP-0.1 integradas.
- Mudanças materiais seguem Change Control.

## 4. Tarefas

1. Inventariar rotas, telas, modais, componentes, estados, tokens, tipografia, ícones, espaçamentos e navegação.
2. Executar aplicação real em Windows suportado e capturar rotas/estados.
3. Criar VIS-XXX com screenshot, tela, impacto, severidade P0–P3, causa, proposta e critério.
4. Estudar Fluent 2, WCAG 2.2, heurísticas e a versão GPUI efetivamente fixada.
5. Definir tokens semânticos e componentes compartilhados apenas quando justificados.
6. Revisar hierarquia, densidade, alinhamento, navegação, feedback, formulários, erros e confirmações.
7. Revisar Conversas, Provedores, Ferramentas, Skills, Agentes, Browser/MCP, Computer Use e painel, conforme rotas reais.
8. Avaliar modularização da apresentação sem reescrita integral.
9. Eliminar efeitos custosos, animações permanentes e render work pesado somente quando comprovados.
10. Testar teclado, foco, contraste, DPI, resize, janela reduzida e árvore acessível quando suportada.

## 5. Restrições

- Rust como linguagem principal; GPUI permanece na UI desktop.
- Preservar modular monolith e quatro crates: Domain, Application, Infrastructure e Desktop.
- Domain não conhece UI/rede/filesystem; Application define use cases/ports; Infrastructure implementa adapters; Desktop compõe/apresenta.
- Preservar Policy Engine, Effect Dispatcher, least privilege, deny-by-default, fail-closed, aprovação humana, auditoria, budgets, deadlines e cancellation.
- Não adicionar microserviços, scripts arbitrários, permissões, serviços pagos ou providers sem decisão/CR necessária.
- Não presumir hardware, API, modelo ou sistema operacional sem fonte/teste.
- Não enfraquecer testes, CI, RustSec, SBOM ou critérios.
- Mock, stub, documentação e screenshot não equivalem a comportamento real.
- Nenhum merge, release ou efeito externo de alto impacto sem autorização específica.

## 6. Critérios de aceitação

- [ ] **AC-M0021-01:** Matriz cobre todas as rotas e estados encontrados.
- [ ] **AC-M0021-02:** VIS-XXX prioriza problemas com severidade, causa e critério mensurável.
- [ ] **AC-M0021-03:** Design System documenta tokens sem frontend paralelo.
- [ ] **AC-M0021-04:** Hierarquia, tipografia, espaçamento e cores são coerentes.
- [ ] **AC-M0021-05:** Estados vazios, loading, erro, sucesso e confirmação têm feedback consistente.
- [ ] **AC-M0021-06:** Teclado, foco, contraste, DPI e resize foram testados.
- [ ] **AC-M0021-07:** Capturas antes/depois produzidas e inspecionadas.
- [ ] **AC-M0021-08:** Medições não mostram regressão relevante em startup, memória, CPU ou responsividade.
- [ ] **AC-M0021-09:** Testes GPUI/integração e CI passam sem remover funcionalidades.
- [ ] **AC-M0021-10:** Mudanças permanecem Rust + GPUI.

Cada critério exige evidência própria ou referência inequívoca. Estados: PASS, FAIL, NOT_VERIFIED ou N/A_APPROVED. Não promover por inferência.

## 7. Validação

- Testes Domain/Application para casos positivos, negativos, limites, concorrência e falhas.
- Integração em SO/hardware/serviço real quando a capacidade depender deles.
- Rustfmt, Clippy, testes workspace e Release nos alvos aprovados.
- CI Windows exigida; alvos adicionais só quando formalmente suportados.
- Auditoria de origem, licença, dependências transitivas, RustSec, SBOM e Cargo.lock para alterações.
- Benchmarks revelam hardware, SO, toolchain, perfil, modelo/dados, cenário e repetições.

## 8. Riscos

1. Capturas podem omitir estados; mapear rotas/estados.
2. Componentes genéricos podem aumentar custo; exigir justificativa.
3. Alterações estéticas podem afetar acessibilidade; validar funcionalmente.

Riscos não resolvidos permanecem no Risk Register. Aceite residual crítico exige decisão humana expressa.

## 9. Entregáveis

- Código ou estudo correspondente ao escopo.
- ADR/CR para decisões materiais.
- Testes e relatório reproduzível.
- Evidências em 07_STATE/EVIDENCE/M0021/.
- Atualização da missão, board, state, risks, backlog e handoff.
- Prompt autocontido em 09_PROMPTS/NEXT_SESSION_PROMPT.md.

## 10. Relatório de execução

Preencher ao encerrar: data/ambiente; repo/branch/commit; resumo; arquivos alterados; testes/resultados; critérios PASS/FAIL/NOT_VERIFIED; riscos residuais; decisões/CRs; limitações; estado proposto.

## 11. Encerramento

DONE exige ACs obrigatórios aprovados por evidência, entregáveis revisáveis, CI concluída e riscos críticos tratados. Não iniciar a próxima missão no mesmo chat do encerramento.
