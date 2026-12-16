# Checklist de release Capri 1.0

## Produto e versão

- [ ] versão semântica e commit/tag identificados;
- [ ] escopo e requisitos Must com rastreabilidade;
- [ ] known issues e limitações publicados;
- [ ] release notes revisadas;
- [ ] recursos opcionais explicitamente incluídos ou adiados.

## Qualidade e segurança

- [ ] gates G7/G8 aprovados;
- [ ] testes e regressões executados;
- [ ] threat model revisado;
- [ ] secrets scan, dependency audit e análise de licenças;
- [ ] dados/backup/migração e recuperação testados;
- [ ] logs e exportação diagnóstica sanitizados;
- [ ] riscos residuais aceitos por responsável humano.

## Plataforma e instalação

- [ ] Windows/edição/build testados e registrados;
- [ ] situação de suporte de SO explicada;
- [ ] instalação, upgrade, desinstalação e recuperação testadas;
- [ ] assinatura/hash/artefato verificados;
- [ ] usuário sem privilégio administrativo testado quando aplicável;
- [ ] instalação limpa sem dependência oculta da máquina de desenvolvimento.

## Aprovação

- [ ] PR revisada;
- [ ] CI válida para commit final;
- [ ] aprovação humana explícita para merge/publicação;
- [ ] rollback/mitigação disponíveis;
- [ ] versão final arquivada e rastreável.
