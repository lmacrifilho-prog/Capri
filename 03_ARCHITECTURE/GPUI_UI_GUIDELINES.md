# Diretrizes de UI com GPUI — M0003

## Fronteira

GPUI é Presentation + Desktop Shell, não Application Core nem Policy Authority. Views exibem state e emitem intents/commands. Não executam I/O de rede/disco, SQL, chamadas Credential Manager, processos, tool dispatch ou UI Automation.

## Estado e integração

- View models representam loading, empty, streaming/partial, complete, failed, cancelled, cancellation requested, offline e unknown separadamente.
- Atualização da UI por mensagens/eventos tipados e state projection; não expor domínio ou adapter como state mutável compartilhado.
- Confirmation dialog mostra ação, target, consequência, dados envolvidos e risco; approval token não é criado por UI.
- Accessibility/focus/keyboard/IME/scale/DPI são requisitos de primeira classe; testar capabilities reais da revisão GPUI.
- UI assíncrona deve usar as tarefas suportadas pela revisão GPUI pinada; APIs instáveis ficam atrás de um adapter pequeno.

## Estado do framework observado em 2026-12-14

- docs.rs apresentava crate GPUI 0.3.0, publicada em 2026-12-09.
- GPUI continua pre-1.0 e minor versions não-zero podem ser incompatíveis.
- A documentação de versioning exige atualizar GPUI e GPUI Platform em conjunto usando o par da release e recomenda verificar versões duplicadas com cargo tree -d.
- A documentação pública lista Windows como plataforma suportada, mas não comprova que todos os controles/acessibilidade necessários para Capri funcionem.
- A documentação específica da plataforma Windows informa que a versão do Windows SDK usada para compilar não define a versão mínima de runtime e recomenda testar no Windows mais antigo que o produto pretende suportar.
- Portanto, nenhuma afirmação de compatibilidade de runtime de GPUI 0.3.0 com Windows 10 22H2 é sustentada apenas pela documentação consultada.

## Gate técnico M0004/M0005/M0006

M0004 seleciona versão/revisão imutável e toolchain compatível, confere pair gpui/gpui_platform, licenças, dependências e release notes. M0005 deve executar build e smoke test em máquinas/ambientes reais Windows 10 22H2 x64 (plataforma mínima aprovada) e Windows 11 x64 (secundária), registrando versão do SO, SDK, toolchain, driver e resultado. Se o ambiente Windows 10 22H2 não estiver disponível, compatibilidade permanece NOT_VERIFIED; não inferir sucesso a partir do SDK ou da documentação. M0006 valida shell, interação e acessibilidade.

## Proibições

- Nenhuma view chama um adapter de infraestrutura diretamente.
- Um botão de aprovação não constitui autorização backend.
- Nenhum blocking I/O no render path.
- Não assumir paridade de features ou accessibility entre SOs.

## Fontes oficiais

- https://gpui.rs/docs/reference/versioning/
- https://gpui.rs/docs/platforms/windows/
- https://docs.rs/crate/gpui/latest
- https://github.com/zed-industries/gpui
