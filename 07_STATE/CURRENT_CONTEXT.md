# Contexto atual da Capri — M0007

**Atualizado:** 2026-12-17 (America/Sao_Paulo)  
**Repo:** https://github.com/lmacrifilho-prog/Capri  
**Main:** 215d5e761eddf0e38ccab12f35755905bec025b1  
**Branch ativa:** mission/M0007-provider-configuration-lifecycle  
**PR:** #5 Draft — https://github.com/lmacrifilho-prog/Capri/pull/5  
**M0006:** DONE, PR #1 merged.  
**M0007:** IN_PROGRESS; 0/6 AC PASS.

## Última validação de CI — 2026-12-17
- HEAD de código `9589b52d1710e6d34e2721f3a0d44236bcecbce2`; PR run [#166](https://github.com/lmacrifilho-prog/Capri/actions/runs/50114046209) SUCCESS nos jobs Windows x64 e Windows 11 GUI smoke.
- Rustfmt, Clippy, release build e 64 testes workspace passaram: Application 28, Desktop/GPUI 15, Domain 12, Infrastructure 9.
- Redaction no Debug de ProviderEndpoint/Profile passou em dois testes.
- Artifact ID `17146375275`, digest `3e7682f0567475c9971da870512e753001c36e40f78d114aacfad8eb17e0a2df`; seis PNGs e métricas inspecionados. Ver `07_STATE/EVIDENCE/M0007/CI-RUN-166-2026-12-17.md`.

## Implementado parcialmente
- Tipos de domínio para provider/model/profile/endpoint e catálogo vazio por padrão, com capabilities Unknown.
- ProviderSetupService valida catálogo/adaptador/segredo/revisão/capabilities e persiste perfis somente como AwaitingConnectionTest.
- Adapter SQLite concreto implementa salvar/listar/localizar/desativar/excluir, migration com versão/checksum e testes de persistência de arquivo após reabertura, duplicidade e estado inválido.
- O adapter SQLite NÃO está ainda composto no ApplicationRuntime; path privado LocalAppData e ACLs ainda precisam ser definidos/demonstrados na composição.
- Adapter Windows Credential Manager implementado com CredentialPersistence explícito, zeroize e sem fallback plaintext. Teste CI usa segredo sintético e Session; Persist em produção continua OPEN.
- ProviderConnectionTestService implementa contrato de aplicação com deadline/cancelamento cooperativo/evidência vinculada ao endpoint. Não há adapter HTTP real nem worker de rede.
- Tela Provedores apresenta estado vazio e decisões pendentes; ainda não integra CRUD ou lifecycle.

## CI e evidências
- Runs #114/#115: SUCCESS no HEAD `94380c6036ec4d80fcdfc4f563446f0b9598b04e`; #115 validou Windows x64 e GUI smoke Windows 11. Artefato ID `17052542527`, SHA-256 `46ae683e99581a72b60d5dcbe5242a1fd39c693db2df4ea665df691bae742e5d`.
- Run #152: SUCCESS no HEAD de código `11c6dfbe09d3c597a7c601243914a9dbad2a32cf`, evento pull_request, ambos os jobs SUCCESS. Artefato ID `17054624766`, SHA-256 `a5d989770ae99f1597c3891ec978bca90ae5e4be719c226abaf235bfb2be4cb5`; seis PNGs e arquivo de métricas inspecionados individualmente.
- Os registros de CI e a ficha AC-02 foram atualizados na branch. A run #155 associada ao commit intermédio `3fb190c...` foi cancelada pelo `cancel-in-progress` quando houve novo push. O HEAD da PR mudou depois para `de19532...`; é necessário aguardar/confirmar uma CI executada nesse SHA, não reutilizar o resultado do commit anterior.
- Limitações gráficas: Windows 11 Enterprise ARM64 com aplicação x64 emulada; não comprova Win10 22H2 nem Windows x64 nativo. DPI 96; `ForegroundActivationGranted=False`, sem provar teclado físico nem leitor de tela completo.

## Bloqueios
1. PD-M0002-01: provider/model nominal 1.0 e capabilities carecem de decisão de produto e fontes oficiais.
2. ADR-CAPRI-013: Persist (Session/LocalMachine/Enterprise) aberto.
3. Composição do SQLite e SecretStore no runtime, path/ACL e lifecycle.
4. Worker/runtime de rede, adapter HTTP real, timeout/cancelamento de transporte.
5. UI GPUI CRUD/lifecycle conectada aos serviços.
6. Contract tests de protocolo e auditoria de redaction em logs/config/export.

## Limitações de M0006
A validação gráfica usou Windows 11 Enterprise ARM64 e aplicação x64 emulada. Não comprova Windows x64 nativo nem Windows 10 22H2. DPI físico 96; escala 1,5× simulada. Smoke Win32 não comprova teclado físico ou auditoria completa de leitor de tela.