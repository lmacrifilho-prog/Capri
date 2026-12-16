# Atualização, integridade e cadeia de suprimentos

## Construção confiável

- Fixar commit de origem e dependências.
- Registrar toolchain e ambiente de build.
- Isolar secrets de assinatura e CI.
- Gerar artefato a partir de pipeline identificado.
- Produzir hash, provenance/SBOM quando apropriado.
- Executar secret scan e dependency audit antes da publicação.

## Atualização do aplicativo

M0018/M0019 devem decidir se a 1.0 inclui update automático. Se incluído, definir origem confiável, assinatura, verificação antes de instalar, rollback, canal stable/preview, política para falha, proteção contra downgrade e consentimento. O atualizador não pode executar payload não verificado.

## Supply chain

Avaliar dependências diretas e transitivas, crates nativas, scripts de build, artefatos binários, actions de CI e serviços externos. Fixar referências mutáveis; revisar permissões de tokens e workflows. Não usar secret com permissão total para tarefa de leitura.

## Testes

Artefato adulterado, assinatura inválida, hash divergente, download interrompido, downgrade, update parcial, ausência de rede, origem não confiável e rollback.
