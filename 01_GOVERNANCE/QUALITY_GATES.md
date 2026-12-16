# Quality Gates globais

| Gate | Momento | Condições mínimas |
|---|---|---|
| G0 Diagnóstico | fim M0001 | inventário reproduzível, estado Git conhecido, riscos mapeados |
| G1 Produto | fim M0002 | requisitos priorizados, fora de escopo e critérios aceitos |
| G2 Arquitetura | fim M0003 | contextos, componentes, fluxos, segurança e decisões registrados |
| G3 Fundação | fim M0005 | build reproduzível e janela GPUI mínima comprovada |
| G4 Núcleo | fim M0008 | shell, providers e chat básicos integrados e testáveis |
| G5 Extensibilidade | fim M0012 | ferramentas/Skills/agents/MCP com políticas e contratos |
| G6 Controle | fim M0015 | computer use e painel observáveis, com autorização e kill switch |
| G7 Release candidate | fim M0017 | testes de sistema, threat review e riscos críticos tratados |
| G8 Distribuição | fim M0018 | instalador/artefatos verificáveis e documentação de usuário |
| G9 1.0 | fim M0019 | checklist release aprovado, evidências e aprovação humana |

Um gate não é liberado por calendário. Deve haver evidência. Gate pode ser reaberto se uma mudança posterior invalidar a evidência.
