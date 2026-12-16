# Protocolo de validação

## Preparação

- confirmar branch/commit e working tree;
- identificar toolchain/revisão e ambiente;
- verificar que testes não modificam dados externos;
- isolar credenciais e configurar mocks quando possível.

## Execução

- executar primeiro validações baratas (format/lint/unit);
- depois integração, UI, sistema e segurança pertinentes;
- guardar saída suficiente para reproduzir;
- não misturar output de commits diferentes;
- ao falhar, classificar como regressão, flaky, ambiente, dependência ou teste incorreto.

## Avaliação

Teste passa somente se comando termina com sucesso e resultado esperado foi inspecionado. Exit code zero sem checagem de artefato não prova instalação. Build não prova runtime. Teste mock não prova integração real.

## Não executado

Registrar `NOT_RUN` com razão, impacto, dependência faltante e teste necessário para remover o risco. Se crítico para AC, a missão permanece incompleta.
