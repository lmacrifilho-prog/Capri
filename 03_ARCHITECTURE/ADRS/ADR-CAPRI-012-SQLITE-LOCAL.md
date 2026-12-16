# ADR-CAPRI-012 — SQLite local e transacional

- Estado: APPROVED — escolha da engine no âmbito técnico de M0003.
- Data: 2026-12-14.
- Responsáveis/aprovador: Engenharia Capri.
- Missões relacionadas: M0003, M0004, M0005, M0008, M0015, M0017, M0018.

## Contexto e problema

A 1.0 precisa de histórico local durável, relações entre conversas/mensagens/anexos/tools e migrations recuperáveis. Não há requisito para servidor de banco separado nem sincronização automática.

## Drivers

NFR-002, NFR-003, NFR-006, simplicidade desktop, transações, backup e funcionamento offline.

## Opções consideradas

### A — Arquivos JSON/JSONL
Fáceis de inspecionar, porém difíceis para relações, exclusão transacional, índices, concorrência e migrations atômicas.

### B — SQLite embedded
Banco transacional em arquivo local, sem serviço separado, com constraints e índices.

### C — Servidor de banco local/remoto
Adiciona processo, deployment, credenciais e superfície de rede desnecessários para a 1.0 local.

## Decisão

Selecionar SQLite como engine local de referência, com arquivo no LocalAppData do usuário, foreign keys habilitadas, statements parametrizados, transações curtas e um writer lógico serializado.

WAL pode ser utilizado apenas em filesystem local no mesmo host. A versão efetiva deve ser >= 3.51.3 devido à correção do WAL-reset bug; M0004 deve fixar e inspecionar a versão compilada. A versão upstream observada em 2026-12-14 era 3.55.0.

Esta decisão escolhe a engine e, em M0004, seleciona `rusqlite = { version = "=0.44.0", features = ["bundled"] }`. O wrapper usa `libsqlite3-sys 0.41.0` e incorpora SQLite `3.55.0`, acima do mínimo aprovado `3.51.3`. O pin é documental nesta etapa; o lockfile efetivo do workspace Capri e a confirmação por build/metadata ficam para M0005/M0008, quando o workspace de produção existir. A escolha não define política de retenção, criptografia adicional de todo o histórico, rotina periódica de backup ou duração do backup.

## Consequências positivas

Histórico e metadados podem ser atualizados de forma transacional; não é necessário serviço de banco; modelo relacional suporta integridade e migrations.

## Consequências negativas/trade-offs

SQLite permite apenas um writer por arquivo; WAL tem sidecars e não é adequado a network filesystem; cópia de um banco ativo requer backup consistente. Um wrapper crate ainda precisa ser escolhido e auditado.

## Segurança/privacidade/compatibilidade

Arquivo sob perfil LocalAppData com ACL privada; anexos em diretório próprio e caminhos opacos. Segredos nunca ficam em SQLite. Não afirmar criptografia full-database: sua necessidade e mecanismo permanecem abertos ao responsável de produto.

## Plano de migração/rollback

M0004 fixa `rusqlite 0.44.0` (MIT) com `bundled`; a fonte SQLite incorporada é domínio público. M0005/M0008 gerarão e validarão o lockfile do workspace de produção e confirmarão a versão compilada. M0005 cria apenas o esqueleto. M0008 implementa schema e migrations com testes de banco vazio/anterior, falha, crash, disco cheio, backup/restore e exclusão.

## Evidências e fontes

- https://www.sqlite.org/transactional.html
- https://www.sqlite.org/wal.html
- https://sqlite.org/
- https://www.sqlite.org/copyright.html
- https://docs.rs/crate/rusqlite/0.44.0
- https://docs.rs/crate/libsqlite3-sys/0.41.0
- 03_ARCHITECTURE/STORAGE_AND_MIGRATIONS.md
- 02_PRODUCT/OPEN_PRODUCT_DECISIONS.md, PD-M0002-02

## Revisão futura / gatilho

Rever se requisitos de multi-processo, escala, sincronização ou criptografia de banco exigirem mecanismo incompatível com SQLite local.
