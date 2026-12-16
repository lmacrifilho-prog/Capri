# Priorização orientada a risco

A ordem de missões é fixa pela DAG, mas a profundidade de validação deve acompanhar risco.

## Riscos prioritários iniciais

1. Acesso real ao repositório desconhecido.
2. Windows 10 22H2 sem suporte regular geral desde 14/10/2025; risco de segurança e de posicionamento da release.
3. GPUI pré-1.0 e API em evolução; risco de breaking changes.
4. Ferramentas e agentes podem executar side effects.
5. Prompt injection em dados externos.
6. Computer Use pode clicar/alterar contexto errado.
7. Segredos de providers podem vazar via storage/logs/prompts.
8. Dependência de provider externo pode mudar API/custo/limites.
9. Persistência pode corromper ou reter dados inesperadamente.
10. Distribuição de binários pode ser adulterada ou bloqueada pelo OS.

## Regras

- Resolver primeiro falhas que invalidem segurança ou arquitetura.
- Não sacrificar controles para acelerar roadmap.
- Colocar decisão de recurso opcional cedo o suficiente para não atrasar release.
- Testar a maior incerteza técnica em uma spike curta, mas manter sua evidência e não confundir spike com feature pronta.
- Se risco residual for aceito, nomear responsável, prazo de revisão e cenário de gatilho.
