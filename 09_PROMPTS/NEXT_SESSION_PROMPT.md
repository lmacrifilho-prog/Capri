# PROMPT DE CONTINUIDADE — CAPRI / M0010

Repo: https://github.com/lmacrifilho-prog/Capri
Main 4940282a88f95b113654cf379df26d96cdd484f2 inalterada.
Branch M0010 mission/M0010-skill-system, HEAD documental b7a448fe30e68beb5802357d6f82279246be0826; código validado em a5834c30969dc92d55d10949e9854709ad514086.
PR #9 Draft/aberta/sem merge. PR #10 GPUI hardening Draft, CI #716 2/2 SUCCESS. PR #12 captura dedicada Draft; CI #722 2/2 SUCCESS, push #721 SUCCESS, mas PNG visualmente incompleto. PR #11 fechada como duplicata.

## Estado
- M0010 IN_REVIEW, 7/7 AC funcionais PASS; não iniciar M0011.
- B-009 RESOLVED/PASS: diretório real → filesystem reader → Domain/Application → SQLite → reopen → ImportedInactive, sem consentimento restaurado e executor zero.
- CI push #712 Windows x64 SUCCESS; CI PR #713 Windows x64 + Windows 11 GUI 2/2 SUCCESS no HEAD a5834c3.
- PR #10 / CI #716 2/2 SUCCESS, ambos runners, com verificação de botão Negar dentro do viewport.
- B-008 GATED; nenhum grant Sensitive/Destructive.

## Gate visual pendente — PR #12
- CI #722 2/2 SUCCESS e push #721 SUCCESS; artefato #17661303594 disponível.
- PNG 1044×788 mostra fixture inativa, capability text-metrics v1.0.0, risco ReadOnly e permissão ReadConversation, mas painel REVISÃO HUMANA OBRIGATÓRIA e botões Aprovar/Negar ficam cortados.
- CI técnica PASS não equivale a gate visual PASS. Não marcar R2/AC-03 visual como concluído com esse PNG.
- PR #12 precisa mover review panel para o topo/rolar content_scroll deterministicamente e falhar fechado se fixture não estiver ImportedInactive. Não clicar Aprovar/Negar nem conceder grants.
- Aguardar novo commit/CI, baixar e inspecionar novo PNG dedicado.

## Depois da correção
- Se captura completa: atualizar M0010-R2/AC-M0010-03 com artefato, rever DoD e riscos residuais.
- Se falhar, corrigir somente a causa demonstrada e repetir validação.
- Manter PRs Draft e não mescladas. Não alterar main. Não iniciar M0011. Não habilitar ferramenta Sensitive/Destructive.
