# Cargo.lock — reprodutibilidade dos artifacts CI #2051–#2065

**Repository:** lmacrifilho-prog/Capri  
**SHA-256 comum:** `0a877e3117fa0c1281067745d756dd0fc3057b64feeb80ae45a033417829e267`  
**Tamanho:** 169.346 bytes  
**Pacotes:** 668

| Run | Artifact | Observação |
|---|---:|---|
| #2051 | 18466528838 | byte-identical |
| #2053 | 18467710810 | byte-identical |
| #2059 | 18467238018 | byte-identical |
| #2060 | 18467982335 | byte-identical |
| #2063 | 18468970496 | byte-identical |
| #2065 | 18469092703 | byte-identical |

Foram extraídos e comparados byte a byte os artifacts #2059, #2060, #2063 e #2065 nesta sessão; cada arquivo extraído tem o mesmo SHA-256, tamanho e conteúdo. Os registros anteriores #2051 e #2053 também têm o mesmo SHA-256 e tamanho, conforme comparação já registrada nas evidências M0013.

A resolução inclui `windows-capture 2.1.0` e `uiautomation 0.25.2`. O arquivo ainda não está versionado na branch funcional. Isso demonstra resolução reprodutível no workflow, não substitui um build `--locked` contra um Cargo.lock commitado.

## Próximo gate

1. Deixar a CI #2065 concluir no HEAD `d447cdb3913dedd0d87ebe8a7ccb718f1add24d0`.
2. Copiar o Cargo.lock autêntico do artifact para a branch funcional em commit controlado.
3. Executar novamente check, Clippy, testes do workspace, smoke WGC/UIA e build com `--locked` usando o lockfile versionado.
4. Só então remover o bootstrap temporário de `cargo generate-lockfile` e os passos de staging da versão antiga do vendor UIA.
