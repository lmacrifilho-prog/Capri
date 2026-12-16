# Matriz de plataforma e suporte

**Baseline aprovada:** `CAPRI-1.0-RB-0.1`.  
**Verificação de lifecycle:** 2026-12-14.

## 1. Alvos aprovados

- **Windows 10 22H2 x64:** alvo-base de compatibilidade solicitado e preservado por DEC-006. Compatibilidade técnica não significa suporte de segurança do fornecedor.
- **Windows 11 x64:** alvo secundário de compatibilidade e ambiente recomendado para uso conectado, desde que edição/build estejam em suporte vigente.
- **ARM64:** fora da matriz automática da 1.0 até decisão, build e testes reais.
- Edição, versão/build, arquitetura da CPU, patch level, hardware relevante, toolchain e GPUI devem ser registrados em cada teste.

## 2. Lifecycle e ESU — situação verificada

O suporte regular do Windows 10 para as edições alcançadas terminou em **14 de outubro de 2025**. O programa Extended Security Updates (ESU) fornece updates críticos/importantes de segurança para dispositivos Windows 10 22H2 elegíveis; ele não restaura suporte geral, novas funcionalidades ou suporte técnico regular.

A página oficial Microsoft para consumidores informa que o ESU de consumidor pode continuar até **12 de outubro de 2027**, sujeito à elegibilidade e aos pré-requisitos. A oferta de consumidor não se aplica a determinados cenários comerciais/gerenciados. O programa comercial tem regras próprias e não deve ser inferido a partir da elegibilidade de consumidor.

Fontes oficiais verificadas em 2026-12-14:
- Microsoft Learn — [Extended Security Updates (ESU) program for Windows 10](https://learn.microsoft.com/en-us/windows/whats-new/extended-security-updates).
- Microsoft — [Windows 10 Consumer Extended Security Updates](https://www.microsoft.com/en-us/windows/extended-security-updates).

Capri não deve tentar detectar ou declarar automaticamente que um dispositivo está inscrito no ESU sem mecanismo e permissão verificados. A aplicação deve comunicar a diferença entre compatibilidade e estado de suporte do SO.

## 3. Matriz de validação

| Ambiente | Papel | Testes mínimos |
|---|---|---|
| Windows 10 22H2 x64, patch level registrado | Compatibilidade-base histórica | instalação, startup/shutdown, UI, rede, storage, provider, acessibilidade e capacidades aprovadas |
| Windows 10 22H2 x64 com ESU elegível/ativo, quando aplicável | Subconjunto de ambiente com updates ESU | registrar evidência de edição/elegibilidade/patch; repetir smoke relevante; não inferir segurança geral |
| Windows 11 x64, build suportada registrada | Matriz secundária/recomendada | mesma smoke suite e regressão crítica |
| LTSC | Fora da matriz automática | avaliação por edição, lifecycle e APIs específicas |
| ARM64 | Não assumido | inclusão somente após CR/aprovação, build e testes reais |

## 4. Critério de release

A release deve:

1. Publicar a matriz exata de edições/builds efetivamente testadas.
2. Informar que Windows 10 22H2 encerrou suporte regular em 14/10/2025 e explicar ESU sem sugerir que isso restaura suporte geral.
3. Não prometer ambiente seguro apenas por Capri funcionar tecnicamente.
4. Recomendar sistema com atualizações de segurança vigentes para uso conectado e com dados sensíveis.
5. Registrar decisão/aceitação humana do risco de continuar oferecendo compatibilidade Windows 10, antes do GO/NO-GO.
6. Não ampliar a matriz para LTSC, ARM64 ou outras edições sem avaliação.

## 5. Toolchain

M0004 fixa versão Rust, target MSVC, linker/Visual Studio Build Tools, Windows SDK, GPUI e dependências. Registrar fonte oficial, data, versão exata, instalação limpa e teste de build. GPUI não é presumida compatível com todos os alvos apenas por compilar em um deles.
