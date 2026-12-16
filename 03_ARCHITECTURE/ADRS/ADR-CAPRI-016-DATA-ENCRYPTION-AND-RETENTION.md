# ADR-CAPRI-016 — Criptografia adicional, retenção e backups do histórico

- Estado: PROPOSED — requer decisão do responsável de produto; não é aprovação de política.
- Data: 2026-12-14.
- Responsáveis/aprovador: Responsável de produto/usuário; engenharia apresenta trade-offs.
- Missões relacionadas: M0003, M0008, M0015, M0017, M0018.

## Contexto e problema

O histórico da Capri é local e não sincronizado automaticamente. A arquitetura escolheu SQLite com ACL do perfil Windows, mas a baseline não definiu prazo de retenção, criptografia da base inteira, rotina de backup ou expurgo de cópias.

## Drivers

NFR-002 e NFR-006, confidencialidade de conversas/anexos, recuperação após falha e expectativa clara do usuário.

## Opções consideradas

### A — SQLite sob ACL do perfil, sem criptografia adicional implementada
Menor complexidade e sem gestão extra de chave, mas dados podem ser acessados por malware executado no contexto do usuário, administrador local ou acesso ao volume desbloqueado.

### B — Criptografia adicional do banco/anexos com chave protegida por Windows
Melhora proteção em repouso, porém cria escolha de algoritmo/biblioteca, gestão e recuperação de chave, migração, backups e dependência crítica.

### C — Nenhuma retenção/backup definido
Não é aceitável como decisão silenciosa; deixa expectativas e exclusão ambíguas.

### D — Política explícita pelo responsável de produto
Escolher criptografia, retenção, backup e expurgo depois de comparar risco, UX, custo de recuperação e limites de baseline.

## Proposta

Manter apenas storage local sob ACL e segredo separado como baseline técnica imediata. Não anunciar full-database encryption. Antes de implementar retenção automática, backup recorrente ou criptografia adicional, obter decisão explícita para:
- dados abrangidos;
- chave e recovery;
- retenção e expurgo;
- backups e cópias;
- exclusão em backup;
- impacto na migração e suporte.

## Consequências / riscos

A proteção por ACL não protege contra o próprio usuário, administrador local, malware no processo nem acesso ao perfil já desbloqueado. Sem política de backup, recuperação pode ser limitada. Sem regra de retention, a aplicação não pode inventar expurgo temporal automático nem prometer eliminação completa de cópias.

## Evidências e fontes

- 02_PRODUCT/OPEN_PRODUCT_DECISIONS.md, PD-M0002-02
- 01_GOVERNANCE/PRIVACY_AND_DATA_HANDLING.md
- 03_ARCHITECTURE/STORAGE_AND_MIGRATIONS.md

## Aprovação exigida

O responsável de produto deve escolher e registrar política antes de implementação que altere retenção, criptografia ou backup além do mecanismo de recuperação estritamente necessário. Uma mudança que altere escopo, privacidade ou comportamento exige Change Request conforme CHANGE_CONTROL.md.
