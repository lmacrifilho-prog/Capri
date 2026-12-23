# Contexto atual da Capri

Atualizado em 2026-12-23 (America/Sao_Paulo). Repo: https://github.com/lmacrifilho-prog/Capri

## Estado observado
- Main 4940282a88f95b113654cf379df26d96cdd484f2 inalterada.
- Branch M0010 mission/M0010-skill-system, HEAD a5834c30969dc92d55d10949e9854709ad514086.
- PR #9 M0010 Draft/aberta/sem merge. PR #10 GPUI hardening Draft; CI #716 2/2 SUCCESS. PR #12 captura dedicada Draft; CI #722 em execução. PR #11 fechada como duplicata sem merge.

## Missões
- M0008 DONE, 7/7 AC PASS.
- M0009 DONE, 7/7 AC PASS; B-008 GATED.
- M0010 IN_REVIEW, 7/7 AC funcionais PASS. Não iniciar M0011.

## Validação M0010
- CI push #712: Windows x64 SUCCESS no HEAD a5834c3.
- CI PR #713: Windows x64 + Windows 11 GUI 2/2 SUCCESS no mesmo HEAD.
- Testes: Application 78; Desktop/GPUI 28; startup 2; Domain 30; Infrastructure 64; skill_catalog_import 1. Rustfmt, Clippy, Release build, smoke real Ollama e lifecycle Windows passaram.
- Testes de clique Revisar/Aprovar e Revisar/Negar passaram nos dois runners.
- PR #10 CI #716: 2/2 SUCCESS, incluindo pré-condição geométrica para botão Negar.
- B-009 RESOLVED/PASS: importação por diretório, leitor limitado, SQLite persistente, reopen, restauração ImportedInactive; ativação sem consentimento negada; executor zero.

## Gate visual restante — PR #12
- Artefato #17661303594 mostra Skills, fixture inativa, capability text-metrics v1.0.0, risco ReadOnly e permissão ReadConversation.
- PNG 1044×788, DPI 96; painel REVISÃO HUMANA OBRIGATÓRIA e botões Aprovar/Negar cortados no limite inferior. Não aprovar gate visual.
- Comentário enviado: mover painel para topo ou rolar content_scroll; falhar fechado se fixture não estiver ImportedInactive. CI #722 PR e #721 push em execução; aguardar nova captura e inspecionar.

## Segurança e governança
- B-008 GATED; nenhuma tool Sensitive/Destructive ou grant habilitado.
- Importação permanece inativa e scripts bloqueados; aprovação por versão/hash é de uso único e expira.
- Nenhuma PR mesclada; working tree local do usuário não observada.
