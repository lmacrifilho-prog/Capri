# Matriz de aprovações humanas

| Ação | Nível | Regra |
|---|---|---|
| Ler arquivos e executar testes locais não destrutivos | Rotina | Permitido dentro da missão |
| Editar código/documentos na branch da missão | Rotina | Permitido após plano e escopo definidos |
| Adicionar dependência comum | Moderado | Justificar, avaliar licença/manutenção e registrar |
| Acessar rede/provedor externo | Moderado | Confirmar destino, dados transmitidos e limites |
| Gravar arquivos fora do workspace | Alto | Confirmar caminho e efeito |
| Enviar dados/arquivos a serviço externo | Alto | Confirmar dados, destino e finalidade |
| Executar shell arbitrário/elevação/UAC | Alto | Aprovação específica e comando/efeito visível |
| Apagar/alterar arquivos do usuário | Alto | Preview e confirmação específica |
| Computer Use que altera UI/estado externo | Alto | Confirmação por operação ou política aprovada |
| Alterar credencial, permissões ou segurança | Alto | Aprovação humana explícita |
| Push para repositório privado | Conforme autorização | Confirmar repo, branch e escopo de token |
| Criar PR | Conforme autorização | Revisão humana antes de merge |
| Merge, release, publicação | Crítico | Aprovação humana obrigatória |

## Forma válida de aprovação

A confirmação deve identificar a ação, alvo, consequência e escopo. Uma autorização antiga para “desenvolver” não autoriza automaticamente apagar arquivos, fazer merge, enviar dados ou executar comandos privilegiados. Em caso de dúvida, não executar.
