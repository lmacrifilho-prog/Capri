# Estratégia de distribuição

M0018 deve escolher o formato de pacote e atualizar este documento com justificativa. Avaliar MSIX, instalador tradicional ou pacote portátil conforme requisitos, dependências nativas, atualização, assinatura, política de Windows e experiência do usuário.

## Requisitos de release

- Versão e commit identificáveis.
- Artefato obtido de pipeline/repositório confiável.
- Hash e assinatura quando aplicável.
- Instalação limpa, upgrade e desinstalação testados.
- Dados de usuário preservados ou removidos conforme política explícita.
- Dependências runtime incluídas/explicadas.
- Verificação de SmartScreen/signing e permissões.
- Canal de atualização, rollback e política de suporte documentados.
- Release notes, known issues e matriz de compatibilidade.

## Proibições

Não distribuir build local não identificada como release final. Não armazenar credenciais no instalador. Não elevar privilégios sem requisito justificado e explicação.
