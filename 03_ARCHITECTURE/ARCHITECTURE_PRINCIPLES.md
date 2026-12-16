# Princípios arquiteturais — Capri 1.0

1. Core independente de UI: domínio testável sem abrir GPUI.
2. Dependências direcionais: Application depende de Domain e ports; Infrastructure implementa ports; Presentation chama Application; Domain não conhece UI, rede, filesystem ou SDK concreto.
3. Contratos explícitos: APIs, schemas, erros, permissões, versionamento e invariantes definidos antes da integração.
4. Policy central autoritativa: a interface captura intenção/aprovação, mas o backend valida novamente antes de qualquer efeito externo.
5. Async sem travar UI: rede, disco, parsing pesado, criptografia e COM UI Automation fora do render/input thread.
6. Cancelamento verificável: cancellation token até o adapter quando suportado; distinguir requested, cancelled e outcome unknown.
7. Falha isolada: falha de provider, tool, Skill ou agent não corrompe conversa nem estado global.
8. Observabilidade segura: correlation ID, audit metadata e logs sanitizados; conteúdo omitido por padrão.
9. Configuração explícita: defaults deny-by-default; nenhuma permissão sensível por default oculto.
10. Compatibilidade verificável: API do SO e frameworks testados em OS/build reais.
11. Segurança por fronteiras: conteúdo de modelo, provider, browser, MCP, Skill, agente e ferramenta é não confiável.
12. Evolução incremental: modular monolith e pequeno número de crates; sem microserviços por estética.
13. Persistência local por padrão: sem sync automático; segredos não pertencem ao banco nem a export comum.
14. Falha fechada: versão, target, schema, approval ou capability desconhecidos resultam em negação, não em fallback amplo.
15. Evidência antes de conclusão: especificação, código, build e teste são estados distintos.

## Direção física de referência estabelecida em M0003

Cargo workspace de quatro unidades, no mesmo processo:
- apps/capri-desktop: binário GPUI e composition root;
- crates/capri-domain: entidades, invariantes e value objects puros;
- crates/capri-application: use cases, ports, policy e contratos;
- crates/capri-infrastructure: adapters concretos e integração nativa.

Domain não depende de outras crates internas. Application depende de Domain. Infrastructure implementa ports de Application. Desktop compõe Application + Infrastructure e apresenta GPUI. Não criar um crate por provider/tool/API.

## ADRs associados

ADR-CAPRI-010: modular monolith e quatro boundaries.  
ADR-CAPRI-011: Policy Engine e Effect Dispatcher único.  
ADR-CAPRI-012: SQLite local.  
ADR-CAPRI-013: Windows Credential Manager para segredos de provider.  
ADR-CAPRI-014: GPUI isolada na apresentação; pin em M0004.  
ADR-CAPRI-015: UI Automation em worker COM MTA.  
ADR-CAPRI-016: criptografia/retention/backup do histórico — PROPOSED, exige decisão do responsável de produto.

## Limites de decisão

Rust + GPUI e os alvos Windows são decisões aprovadas. A revisão/tag concreta da GPUI e toolchain são fixadas em M0004. SQLite foi escolhido como engine de referência; wrapper Rust e versão compilada serão auditados em M0004.

Retenção de dados, retenção de backup e criptografia adicional do histórico continuam escolhas do responsável de produto. Sem IPC, daemon, privilégio administrativo permanente, shell arbitrário ou AUTOMATION_SESSION por padrão.

Qualquer alteração de requisito, autonomia, segurança, transmissão, plataforma ou dados continua sujeita a Change Request.
