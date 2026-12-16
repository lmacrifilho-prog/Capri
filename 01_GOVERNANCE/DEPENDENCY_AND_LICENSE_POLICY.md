# Política de dependências e licenças

Antes de introduzir crate, SDK, serviço, modelo, Skill ou componente de terceiros:

1. Confirmar nome, versão/revisão, fonte oficial e manutenção atual.
2. Verificar licença e obrigações de distribuição (incluindo avisos e atribuição).
3. Verificar transitive dependencies, licença e risco de supply chain.
4. Verificar atividade de manutenção, issues críticas, releases e advisories.
5. Considerar peso, superfície de ataque, binários nativos, compatibilidade Windows e impacto no build.
6. Justificar por que a dependência é melhor do que implementação simples ou API do sistema.
7. Fixar versão/revisão e lockfile; não usar `*` em dependência de produção.
8. Registrar remoção/substituição e migração quando necessário.

## Proibições

- Não importar código de projeto com licença incompatível sem autorização.
- Não copiar implementações proprietárias/fechadas para evitar licença.
- Não tratar “open source” como licença única.
- Não atualizar dependências críticas em lote dentro de missão sem plano de regressão.
- Não assumir estabilidade de GPUI pré-1.0: revisar breaking changes e fixar commit/tag.

## Evidências

Guardar referência da licença oficial, versão exata, resultado de auditoria e avaliação feita. Automatização de verificação (cargo-deny, cargo-audit, SBOM) pode ser adicionada à CI quando a missão pertinente aprovar.
