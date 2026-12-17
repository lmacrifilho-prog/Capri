# Estado persistente do projeto Capri

**Atualizado:** 2026-12-17 (America/Sao_Paulo)  
**Repositório:** https://github.com/lmacrifilho-prog/Capri  
**Main integrada:** 215d5e761eddf0e38ccab12f35755905bec025b1  
**Branch ativa:** mission/M0007-provider-configuration-lifecycle  
**HEAD de código validado:** `9589b52d1710e6d34e2721f3a0d44236bcecbce2` (CI #166 SUCCESS)  
**PR:** #5 Draft, sem merge — https://github.com/lmacrifilho-prog/Capri/pull/5

## Estado das missões

- M0003: DONE, arquitetura e ADRs.
- M0004: DONE, ambiente Windows reproduzível.
- M0005: DONE, fundação GPUI, 6/6 PASS.
- M0006: DONE, 6/6 AC PASS, PR #1 merged e CI pré/pós-merge concluídas.
- M0007: IN_PROGRESS, implementação parcial; 0/6 AC PASS até evidência integral.
- M0008 em diante: aguardam dependências e gates da DAG.

## Estado técnico de M0007

| Área | Estado atual |
|---|---|
| Tipos provider/model/profile/endpoint | Implementados no domínio |
| Endpoint | HTTPS remoto; HTTP somente loopback explícito |
| Catálogo suportado | Vazio por padrão; provider/model de produto ainda não aprovado |
| Capabilities | Unknown por padrão; não presumidas |
| Configuração | ProviderSetupService fail-closed; perfil criado como AwaitingConnectionTest |
| Repositório SQLite | Adapter concreto implementado; migrations versionadas/checksum, operações de salvar/listar/localizar/desativar/excluir e testes de arquivo/reabertura |
| Integração do SQLite no runtime | Não composta; caminho privado LocalAppData/ACL ainda não demonstrado |
| Cofre Windows | Adapter Credential Manager implementado; CredentialPersistence explícito, sem Default; teste efêmero Session na CI |
| Política de persistência de produção do cofre | OPEN em ADR-CAPRI-013 (Session/LocalMachine/Enterprise) |
| UI de ciclo de vida | Tela Provedores informativa; CRUD e integração com serviços ainda não implementados |
| Serviço de teste de conexão | Contrato de aplicação com deadline, cancelamento cooperativo e evidência; chamada síncrona, precisa worker |
| Adapter de transporte real | Não implementado; ProviderConnectionAdapter usado por fakes nos testes |
| Contract tests de protocolo | Não concluídos |
| Logs/export/redaction ponta a ponta | Não concluídos |

## Atualização de validação — 2026-12-17

- Run [#166](https://github.com/lmacrifilho-prog/Capri/actions/runs/50114046209) (pull_request): SUCCESS nos jobs Windows x64 e Windows 11 GUI smoke. Run #165 (push) também SUCCESS no job x64; GUI skipped pela condição do workflow.
- Rustfmt, Clippy com `-D warnings`, 64 testes do workspace (28 Application, 15 Desktop/GPUI, 12 Domain, 9 Infrastructure), smoke de toolchain e builds release passaram.
- Redaction de Debug do ProviderEndpoint/Profile confirmado por dois testes dedicados.
- Artefato GUI ID `17146375275`, SHA-256 `3e7682f0567475c9971da870512e753001c36e40f78d114aacfad8eb17e0a2df`; seis PNGs e métricas inspecionados. Evidência: `07_STATE/EVIDENCE/M0007/CI-RUN-166-2026-12-17.md`.
- M0007 segue IN_PROGRESS, 0/6 AC PASS. AC-03 permanece NOT_VERIFIED: logs reais, configuração, export, backup e dumps ainda não foram auditados.

## Segurança e decisões

- PD-M0002-01 permanece OPEN: provider/model nominal da versão 1.0, endpoint/API, custo/privacidade e capabilities.
- ADR-CAPRI-013: Credential Manager aprovado como direção de SecretStore; subdecisão CREDENTIALW.Persist permanece OPEN.
- Não inferir provider/model, capabilities ou persistência de produção.
- Não há fallback para credenciais plaintext; perfis persistem somente referência opaca.
- Adapter de segredo usa Zeroizing para buffers lidos e serializa acesso do processo.
- Não executar operações de rede na thread de renderização GPUI.

## Evidência CI

- Runs #114/#115 passaram no HEAD `94380c6036ec4d80fcdfc4f563446f0b9598b04e`; #115 executou ambos os jobs Windows x64 e Windows 11 GUI smoke. Artifact ID `17052542527`, digest `46ae683e99581a72b60d5dcbe5242a1fd39c693db2df4ea665df691bae742e5d`.
- Run #152 passou no HEAD de código `11c6dfbe09d3c597a7c601243914a9dbad2a32cf`, evento `pull_request`, ambos os jobs Windows x64 e Windows 11 GUI smoke SUCCESS. Artifact ID `17054624766`, digest `a5d989770ae99f1597c3891ec978bca90ae5e4be719c226abaf235bfb2be4cb5`; seis PNGs e métricas inspecionados.
- Depois do registro do artefato #152, a documentação da branch foi atualizada; o novo HEAD exige CI correspondente antes de ser considerado validado.
- Limites do smoke gráfico: Windows 11 Enterprise ARM64 com aplicação x64 emulada; não comprova Windows 10 22H2 nem Windows x64 nativo. DPI físico 96. ForegroundActivationGranted=False; não equivale a teclado físico ou auditoria integral por leitor de tela.
- A CI verde não promove AC automaticamente. M0007 permanece 0/6 PASS.

## Próximos bloqueios técnicos

1. Resolver PD-M0002-01 com decisão nominal de produto; não popular catálogo por inferência.
2. Resolver Persist no ADR-CAPRI-013 antes de escolher escopo de produção do Credential Manager.
3. Compor SQLite e SecretStore no runtime com caminho/ACL seguros e lifecycle de inicialização/erro.
4. Implementar worker/runtime de rede, adapter real e timeout/cancelamento de transporte.
5. Integrar GPUI CRUD/lifecycle e feedback sem bloquear a renderização.
6. Implementar contract tests e auditoria de redaction em logs/config/export.
7. Revalidar cada AC individualmente no HEAD final e preservar evidência correspondente.

## Limitações de M0006

A validação gráfica registrada usou runner Windows 11 Enterprise ARM64 e aplicação x64 emulada. Não comprova Windows x64 nativo nem Windows 10 22H2. DPI físico 96; escala 1,5× apenas simulada. Smoke Win32 não comprova teclado físico nem leitor de tela completo.