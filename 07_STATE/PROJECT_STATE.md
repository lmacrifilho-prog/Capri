# Estado persistente do projeto Capri

**Atualizado:** 2026-12-16  
**Repositório:** https://github.com/lmacrifilho-prog/Capri  
**Main:** 215d5e761eddf0e38ccab12f35755905bec025b1  
**Fase ativa:** P02 — shell, navegação e serviços centrais.  
**Missão ativa:** M0007 — Configuração e ciclo de vida dos provedores.  
**Branch:** mission/M0007-provider-configuration-lifecycle  
**PR:** #5 Draft — https://github.com/lmacrifilho-prog/Capri/pull/5.
**Última reconciliação documental:** commit 33daf4185e2b1e48564efd2d65ba670ecee4e75c.

## Estado das missões
- M0003: DONE, arquitetura e ADRs.
- M0004: DONE, ambiente Windows reproduzível.
- M0005: DONE, fundação GPUI, 6/6 PASS.
- M0006: DONE, 6/6 AC PASS, PR #1 merged, CI pré e pós-merge SUCCESS.
- M0007: IN_PROGRESS, base técnica parcial; 0/6 AC PASS até evidência integral.
- M0008 em diante: aguardam dependências e gates da DAG.

## Estado técnico de M0007
| Área | Estado atual |
|---|---|
| Tipos de provider/model/profile | Implementados no domínio |
| Endpoint | Validação HTTPS; HTTP somente para loopback explícito |
| Catálogo de modelos | Vazio por padrão; não há provider/model de produto aprovado |
| Capabilities | Unknown por padrão, sem presumir suporte |
| Configuração | Serviço valida catálogo, adaptador, secret reference e timeout antes de persistir |
| Estado de perfil | Novo perfil fica AwaitingConnectionTest; não é automaticamente ativado |
| Erros | Categorias tipadas e mensagens estáticas acionáveis |
| Cofre Windows | Adapter Credential Manager inicial com Persist explicitamente escolhido no construtor |
| Repositório durável de perfis | Não implementado |
| UI de ciclo de vida | Não integrada |
| Teste real de conectividade | Não implementado |
| Runtime/concorrência de rede | Não escolhido nem implementado |
| Testes de contrato reais | Não concluídos |

## Segurança e decisões
- PD-M0002-01 permanece OPEN: provider/model nominal da versão 1.0, endpoint/API e capabilities.
- ADR-CAPRI-013: Credential Manager é a direção aprovada; persistência Session/Local/Enterprise continua OPEN.
- Nenhum provider/model ou modo de persistência foi ativado por inferência.
- Não há fallback de credenciais para texto puro.
- O adapter serializa acesso ao Credential Manager dentro do processo e usa Zeroizing nos buffers temporários que lê.
- A integração real do Credential Manager requer validação em ambiente Windows apropriado, sem token real.

## M0006 — evidência integrada
PR #1 merged no commit 215d5e761eddf0e38ccab12f35755905bec025b1. Run #11 (pull_request) SUCCESS e run #12 (push pós-merge) SUCCESS. O job GUI do run #12 foi SKIPPED por condição do workflow; a evidência GUI permanece no run #11. Limitações de ARM64/x64 emulado, DPI e mensagens Win32 estão documentadas em 05_MISSIONS/M0006_SHELL_NAVEGACAO_E_ESTRUTURA_VISUAL.md.

## Validação M0007
Runs [#114](https://github.com/lmacrifilho-prog/Capri/actions/runs/49913346314) (push) e [#115](https://github.com/lmacrifilho-prog/Capri/actions/runs/49913354056) (pull_request) concluíram SUCCESS no HEAD de código `94380c6036ec4d80fcdfc4f563446f0b9598b04e`. No #115, ambos os jobs Windows x64 e Windows 11 GUI smoke passaram. Foram aprovados 28 testes de aplicação, 15 de desktop/GPUI, 11 de domínio e 3 de infraestrutura; o teste de lifecycle do Credential Manager usou segredo sintético com escopo Session. Artefato gráfico #115 ID `17052542527`, seis PNGs e métricas inspecionados, SHA-256 `46ae683e99581a72b60d5dcbe5242a1fd39c693db2df4ea665df691bae742e5d`. Registro completo: `07_STATE/EVIDENCE/M0007/CI-RUN-114-115-2026-12-16.md`. Isso valida o código no ambiente observado, mas não promove AC: M0007 segue 0/6 PASS. Persist, provider/model, repositório durável, UI lifecycle e transporte HTTP permanecem pendentes.

