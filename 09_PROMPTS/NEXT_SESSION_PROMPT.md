# PROMPT DE CONTINUIDADE — CAPRI / M0010

Repo: https://github.com/lmacrifilho-prog/Capri
Main: 4940282a88f95b113654cf379df26d96cdd484f2 (inalterada).
Branch M0010: mission/M0010-skill-system, HEAD validado a5834c30969dc92d55d10949e9854709ad514086.
PR #9 Draft/aberta/sem merge. PR #10 GPUI hardening Draft, CI #716 2/2 SUCCESS. PR #12 captura dedicada Draft, corrigir PNG cortado e concluir CI #722/#721. PR #11 fechada como duplicata, sem merge.

## Estado
- M0010 IN_REVIEW, 7/7 AC funcionais PASS; não iniciar M0011.
- B-009 RESOLVED/PASS: diretório real → filesystem reader → Domain/Application → SQLite → reopen → ImportedInactive, sem consentimento restaurado e executor zero.
- CI push #712 Windows x64 SUCCESS; CI PR #713 Windows x64 + Windows 11 GUI 2/2 SUCCESS no mesmo HEAD a5834c3.
- PR #10 / CI #716 2/2 SUCCESS, ambos runners, com verificação de botão Negar dentro do viewport.
- B-008 continua GATED; nenhum grant Sensitive/Destructive.

## Gate pendente — captura dedicada
- Artefato anterior #17661303594: fixture inativa, capability text-metrics v1.0.0, risco ReadOnly e permissão ReadConversation; painel REVISÃO HUMANA OBRIGATÓRIA e botões Aprovar/Negar cortados.
- Não marcar R2 nem evidência visual de AC-03 como concluídos com esse PNG.
- PR #12 precisa mover o review panel para topo/rolar content_scroll e falhar fechado se a fixture não estiver ImportedInactive. Manter capability, risco, permissão e os dois botões visíveis; não clicar Aprovar/Negar nem conceder grants.
- CI #722 (PR) e #721 (push) precisam concluir. Depois baixar novo artefato, abrir PNG dedicado e inspecionar tudo.

## Depois da correção
- Se captura completa e CI passar: atualizar M0010-R2/AC-M0010-03 com artefato, rever DoD e riscos residuais.
- Se falhar, corrigir somente a causa demonstrada e repetir validação.
- Manter PRs Draft e não mescladas. Não alterar main. Não iniciar M0011. Não habilitar ferramenta Sensitive/Destructive.
