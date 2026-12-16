# Matriz de plataforma e suporte

## Baseline aprovado

- Windows 10 22H2: alvo-base de compatibilidade solicitado.
- Windows 11: alvo secundário de compatibilidade.
- Arquitetura CPU, edição do Windows, build, pacote de runtime e hardware devem ser registrados em cada teste.

## Distinção obrigatória

Compatibilidade técnica não equivale a suporte de segurança do fornecedor. A Microsoft informa que o suporte regular do Windows 10 terminou em 14/10/2025 para as edições listadas na política geral; LTSC e ESU possuem condições próprias. Rust para target Windows MSVC exige Windows 10 ou superior para instalações cliente, mas isso não certifica que Capri, GPUI, drivers ou integrações tenham sido testados em todas as builds.

## Política de teste

| Ambiente | Papel | Teste mínimo |
|---|---|---|
| Windows 10 22H2 x64 | Matriz-base histórica | instalação, inicialização, UI, rede, armazenamento, shutdown, automação conforme escopo |
| Windows 11 x64 | Matriz secundária | mesma suíte smoke e regressão |
| Windows 10 com ESU elegível | Apenas quando aplicável | registrar edição, adesão ESU e patch level |
| Windows LTSC | Fora da matriz automática | avaliação separada por edição e lifecycle |
| ARM64 | Não assumido | só incluir após decisão, build e testes reais |

## Bloqueio de release

Se a versão de Windows alvo estiver sem atualizações de segurança, a release deve: (a) informar isso claramente; (b) evitar prometer ambiente seguro; (c) definir posição sobre ESU/LTSC; (d) recomendar ambiente com suporte vigente para uso conectado/privativo; e (e) obter aceitação humana explícita do risco comercial/segurança.

## Toolchain

M0004 fixa versão Rust, target MSVC, linker/Visual Studio Build Tools, Windows SDK, GPUI e dependências. Registrar versão exata, fonte oficial, data de verificação, instalação limpa e teste de build.
