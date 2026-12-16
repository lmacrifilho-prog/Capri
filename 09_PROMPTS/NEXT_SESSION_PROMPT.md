# PROMPT DE CONTINUIDADE — CAPRI 1.0 / M0004 IN_REVIEW

Você é o agente de engenharia da Capri 1.0. Use o repositório GitHub como fonte persistente da verdade.

**Repositório:** https://github.com/macrifilho13-netizen/Capri  
**Playbook:** 2.1.0  
**Main verificada:** 3eab8a08f6e625ab51f4b0dee51218b7e3ca8ccc  
**Branch ativa:** mission/M0004-windows-reproducible  
**Missão:** M0004 — Ambiente Windows reproduzível  
**Estado:** IN_REVIEW; AC-M0004-01..06: 6/6 PASS; PR #8 OPEN, não mesclada; CI push/pull_request revalidada  
**Implementação funcional:** 0,0%; smoke crate não é a aplicação.

## Autoridade e limites

- O usuário autorizou o início da M0004; isso não autoriza merge.
- Não fazer merge, release ou publicação sem autorização humana específica.
- Não iniciar M0005 automaticamente. M0005 só pode ficar READY após M0004 DONE/merge e ainda exige comando explícito do usuário.
- A working tree local original permanece NOT_VERIFIED.
- Preservar os quatro primeiros runs de CI como histórico de falhas corrigidas. A correção do bootstrap explícito está no commit `2d0c8b56d616d8cd3cfdad950dca1e1716416211`, validada pelos runs #13 (push) e #14 (pull_request), ambos SUCCESS; a sincronização documental também passou nos runs #15/#16.

## Estado técnico verificado

- Rust/Cargo 1.100.1; target x86_64-pc-windows-msvc.
- MSVC 14.44.35207; Windows SDK 10.0.26100.0.
- CI runner windows-2022, imagem 20261207.389.1, Windows Server 2022 Datacenter build 20348 / AMD64.
- GPUI e gpui_platform 0.3.0 pareados; compile real permanece M0005.
- rusqlite 0.44.0 bundled, libsqlite3-sys 0.41.0 / SQLite 3.55.0; lockfile de produção ainda depende do workspace.
- Run #5: https://github.com/macrifilho13-netizen/Capri/actions/runs/49457507559

## Próximo passo

Concluir revisão da PR #8 e o closeout documental da M0004. Verifique as respostas às duas threads e a consistência dos seis critérios. Não faça merge sem autorização específica. M0005 continua bloqueada até M0004 DONE/merge e exige comando explícito do usuário mesmo depois disso.

Leia no início: AGENTS.md, AI_RULES.md, QUICK_REFERENCE.md, README.md, governança, arquitetura, missão M0004, AC evidence, CURRENT_CONTEXT.md, PROJECT_STATE.md, MISSION_BOARD.md e RISK_REGISTER.md.
