# AC-M0013-06 — Testes de inacessibilidade das ações mutáveis

**Estado:** NOT_VERIFIED  
**Repositório:** lmacrifilho-prog/Capri  
**Branch funcional inspecionada:** mission/M0013-uia-read-only-inspection  
**HEAD inspecionado:** ddb662536b3545d95dd822c38e2e81f503481b24

## Critério

Os testes devem provar que ações mutáveis são inacessíveis neste modo.

## Evidência de validação automatizada existente

O script `scripts/dev/test-architecture-boundaries.ps1` executa verificações negativas sobre o vendor UIA. A lista `$disabledUiaMethods` inclui 32 métodos de foco, eventos, teclado, clipboard, clique, drag, screenshot, patterns e alteração de árvore. Para cada método, o script exige a declaração pública imediatamente precedida por `#[cfg(any())]`, garantindo que a API fique fora da compilação. Também falha se:
- módulos de input/mutação forem reexportados pelo vendor;
- a feature `input` for habilitada;
- a superfície de dependências violar as fronteiras arquiteturais;
- as raízes dos crates deixarem de proibir `unsafe_code`.

O script é invocado por `scripts/dev/validate-windows.ps1` antes de Clippy e da suite workspace. O job x64 do run #2059 e o job x64 do run #2060 avançaram até a etapa de lifecycle; portanto, as verificações anteriores passaram nesses commits. #2063 ainda não tinha resultado final na última consulta.

## Limite do que foi provado

A checagem atual é um validador estático com uma lista explícita de métodos proibidos, não um teste exaustivo de todos os pontos de entrada Win32/COM que poderiam ser adicionados futuramente. Ela comprova a exclusão dos métodos conhecidos enumerados e a ausência dos módulos UIA mutáveis previstos pelo contrato; não prova ausência universal de qualquer nova API.

O adapter em `crates/capri-infrastructure/src/windows_computer_use.rs` foi inspecionado separadamente e não mostrou chamadas a APIs de input/mutação nos nomes procurados. A validação live UIA nos runs #2059/#2060 também informou 19 elementos e ausência de chamadas a mouse/keyboard/focus/invoke/select/set-value; esse smoke é evidência complementar, mas não substitui um teste negativo do espaço completo de APIs.

## Pendências para fechar

1. Concluir #2063 com o mesmo validador no HEAD atual.
2. Criar teste negativo que derive a lista de símbolos públicos do vendor UIA ou gere falha quando uma assinatura mutável escapar do bloqueio.
3. Manter a superfície da trait `ReadOnlyDesktopPort` restrita aos três métodos observacionais.
4. Não introduzir APIs de input, padrões UIA mutáveis ou fallback de ação para melhorar o smoke.

**Conclusão:** o bloqueio de 32 métodos conhecidos está automatizado e integrado ao gate Windows; AC-M0013-06 permanece **NOT_VERIFIED** até que o validador rode com sucesso no HEAD atual e a prova negativa seja fortalecida.
