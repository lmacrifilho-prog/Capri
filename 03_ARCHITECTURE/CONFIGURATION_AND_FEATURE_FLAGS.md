# Configuração e feature flags

## Tipos de configuração

- Preferência visual/UX.
- Configuração funcional do produto.
- Configuração de provider/endpoint.
- Segredo/credencial.
- Política de segurança/permissão.
- Feature flag experimental.

Cada tipo possui armazenamento, validação, escopo, exposição e fluxo de alteração próprios.

## Regras

- Defaults conservadores e documentados.
- Validar tipo, range e compatibilidade antes de aplicar.
- Mudanças de segurança exigem aprovação/elevação de autoridade apropriada.
- Flags não podem liberar capacidade sensível por acidente.
- Feature experimental deve ser desativável e não se torna estável sem critérios de release.
- Config inválida deve produzir erro claro e fallback seguro, nunca fallback permissivo.
- Migração de configuração deve preservar backup e versão.

## Diagnóstico

Exibir origem e effective value quando isso não expuser secret. Permitir exportação sanitizada. Não expor token via tela de debug.
