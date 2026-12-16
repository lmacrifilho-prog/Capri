# Estado persistente do projeto Capri

**Versão do playbook:** 2.1.0  
**Data da atualização:** 2026-12-14  
**Fase ativa:** P00 — Descoberta e controle  
**Missão ativa:** M0001 — Inspeção do repositório e diagnóstico inicial  
**Estado:** IN_REVIEW  
**Progresso local M0001:** 100% (6/6 critérios PASS)  
**Implementação funcional confirmada:** 0,0%  
**Branch de revisão documental:** mission/M0001-repository-diagnostic  
**Base da revisão:** 87746ec1822ac9d6ae9d87d529ceab2cfd3a5710  
**Branch documental:** mission/M0001-repository-diagnostic (consultar o HEAD vigente diretamente na PR #2).  
**Merge:** não realizado; revisão humana pendente.

## Decisões vigentes

- Aplicação desktop Capri até 1.0.
- Rust + GPUI.
- ChatGPT no navegador como interface de desenvolvimento.
- Repositório privado macrifilho13-netizen/Capri.
- Branch por missão, PR e merge somente com aprovação humana.
- Windows 10 22H2 como alvo de compatibilidade; Windows 11 secundário, com risco de suporte.
- Painel próprio de desenvolvimento/operação integrado.
- Playbook exclusivamente Markdown.

## Estado remoto do produto

| Área | Estado observado |
|---|---|
| Repositório | Privado, acessível via integração GitHub |
| Branch main | HEAD 87746ec1822ac9d6ae9d87d529ceab2cfd3a5710 |
| Árvore remota | 123 Markdown; 13 diretórios |
| Código Rust / Cargo | Não encontrado |
| GPUI app | Não encontrado |
| Dependências de aplicação | Nenhum manifest Cargo encontrado |
| Build e testes de aplicação | Não identificados |
| GitHub Actions | Nenhum workflow encontrado |
| Status checks | Nenhum reportado |
| Working tree local | NOT_VERIFIED |
| Providers, conversa, tools, skills e agents | Não implementados no snapshot remoto |
| Browser/MCP | Não implementados no snapshot remoto |
| Computer Use | Não implementado no snapshot remoto |
| Painel | Requisito aprovado; implementação não encontrada |

## Critérios de M0001

- AC-M0001-01: PASS.
- AC-M0001-02: PASS — estado remoto Git preservado conforme critério revisado e DEC-011; working tree local e mudanças não publicadas continuam NOT_VERIFIED e fora do escopo deste AC.
- AC-M0001-03: PASS — inventário remoto de código, manifests, build/test, CI e documentação registrado.
- AC-M0001-04: PASS — conclusões materiais ligadas a caminhos e observações reais.
- AC-M0001-05: PASS — nenhuma alteração de código, dependências, workflow, produto ou arquitetura; somente documentação de governança, missão, estado, evidência, handoff e prompt nesta branch.
- AC-M0001-06: PASS — relatório e evidências salvos em 07_STATE/EVIDENCE/M0001/.

A missão está IN_REVIEW (6/6 critérios PASS no escopo aprovado). A conclusão final depende da revisão humana da PR #2; não houve merge. O estado local continua NOT_VERIFIED e não é declarado limpo.

## Bloqueios e riscos

1. A working tree local e alterações não publicadas continuam desconhecidas; DEC-011 aceita essa limitação exclusivamente como exclusão de escopo de M0001. Uma nova baseline local será obrigatória antes de qualquer operação futura que possa modificar esse workspace.
2. A branch main permanece no commit-base até que a revisão humana aprove o PR documental.
3. Ausência de implementação, toolchain, manifests e testes no snapshot remoto.
4. Windows 10 22H2 perdeu suporte geral regular para as edições abrangidas em 14/10/2025; ESU/LTSC exigem avaliação específica.
5. GPUI pré-1.0 requer fixação e validação de revisão em missão futura.

## Próxima ação

Revisar a PR #2 e decidir humanamente sobre sua integração; a revisão formal do AC-M0001-02 já está registrada em DEC-011. Não fazer merge sem autorização explícita e não iniciar M0002.

## Histórico

| Data | Alteração | Evidência |
|---|---|---|
| 2026-12-14 | Playbook 2.1.0 publicado; baseline documental | Commit 87746ec |
| 2026-12-14 | Diagnóstico remoto e evidências M0001 preparados em branch documental; sem merge | 07_STATE/EVIDENCE/M0001/DIAGNOSTIC_REPORT.md |


## Verificação adicional em 2026-12-14

A investigação remota confirmou preservação das refs publicadas anteriores: `main` permaneceu em `87746ec1822ac9d6ae9d87d529ceab2cfd3a5710`; `docs/import-playbook-2.1.0` permaneceu em `56d31f350ba9161059c60a101303184768c3b167`; PR #1 permaneceu fechada sem merge. O histórico de main consultado contém dois commits. A branch da missão foi criada a partir do HEAD original e não reescreveu refs anteriores.

Não existe ação Codespaces disponível na integração GitHub conectada, e a leitura de abas do navegador conectado não está acessível nesta sessão. Isso não demonstra que não exista workspace hospedado, mas impede acessá-lo por estas ferramentas.

AC-M0001-02 está PASS no escopo remoto revisado por DEC-011: as referências remotas preexistentes foram preservadas. A working tree e alterações locais não publicadas permanecem NOT_VERIFIED; essa limitação não é convertida em alegação de limpeza local. M0001 está IN_REVIEW, 6/6 critérios (100%), aguardando revisão humana da PR #2.
