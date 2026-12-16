# Revisão de dependências

Antes de adicionar ou atualizar crate:

1. Consultar registry oficial e repositório upstream.
2. Verificar versão corrente, release date, manutenção, advisories e compatibilidade da toolchain.
3. Ler licença e dependências transitivas.
4. Identificar código nativo, requisitos Windows e impacto de distribuição.
5. Comparar alternativa nativa/standard library.
6. Fixar versão; revisar lockfile.
7. Rodar auditoria de vulnerabilidade/licença quando configurada.
8. Documentar a razão e a política de atualização.

Para GPUI, registrar tag/commit testado e mudanças incompatíveis desde a referência anterior. Não assumir que tutorial da main branch corresponde ao crate fixado.
