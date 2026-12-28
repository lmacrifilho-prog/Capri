# M0012 — proxy de saída com DNS pinning para WebView2 — 2026-12-28

## Estado

**Implementado em branch isolada; ainda NÃO VALIDADO pela CI Windows.**  
Branch: `fix/M0012-browser-dns-pinning`, derivada da correção IPv6 da PR #29.  
Nenhuma PR mesclada; `main` não foi alterada.

## Problema coberto

A policy anterior rejeitava destinos privados quando apareciam como IP literal, mas não controlava o endereço IP que o WebView2 utilizava ao resolver um hostname público. Isso deixava um intervalo de DNS rebinding/TOCTOU entre a validação textual da URL e a conexão de rede.

## Fronteira de rede implementada

Cada sessão isolada cria um proxy HTTP local em `127.0.0.1` numa porta efêmera. A inicialização do WebView2 só prossegue se o runtime Tokio e o listener do proxy iniciarem com sucesso; falha de inicialização encerra o início do Browser e não há fallback para conexão direta.

O WebView2 recebe os argumentos Chromium:

- `--proxy-server=http://127.0.0.1:<porta>`;
- `--proxy-bypass-list=<-loopback>`, removendo o bypass implícito para loopback e forçando a rota pelo proxy;
- `--disable-quic`;
- `--force-webrtc-ip-handling-policy=disable_non_proxied_udp`, para não permitir transporte UDP WebRTC sem proxy.

O proxy aceita somente `CONNECT` HTTPS na porta 443. Rejeita método diferente, authority inválida, Host ausente/duplicado/incompatível, corpo HTTP, Transfer-Encoding, credenciais, URL local e destino IP literal não público.

Para hostname, a resolução do sistema ocorre uma vez por CONNECT. A resposta é deduplicada e limitada a 32 endereços. **Todos** os resultados precisam passar por `McpServerEndpoint::validate_resolved_addresses`; uma resposta mista público/privado é negada por inteiro. A conexão abre diretamente para um dos `SocketAddr` aprovados, não para o hostname, e confere o IP do peer. Não há segunda resolução no conector.

TLS permanece fim a fim entre WebView2 e o host remoto. O proxy apenas encaminha bytes criptografados; não intercepta certificados, não altera SNI e não desativa validação TLS/hostname do WebView2.

## Limites e contenção

- Resolução DNS: deadline de 5 s e semáforo global de uma vaga. O resolver do sistema usado por `ToSocketAddrs` não pode ser cancelado à força; o permit permanece retido até o worker bloqueante sair, evitando a criação ilimitada de workers após timeouts.
- Conexão upstream: deadline total de 8 s.
- Tunnels simultâneos: máximo 8 por sessão.
- Duração máxima do tunnel: 30 minutos.
- Tamanho máximo do cabeçalho CONNECT: 8 KiB; limite de 64 headers.
- Proxy só escuta em loopback IPv4, e cada sessão recebe porta efêmera própria. O drop do proxy sinaliza shutdown; os tunnels ativos observam o mesmo sinal.
- Downloads, popups, permissões, host objects, mensagens web, DevTools, autofill e password save continuam bloqueados pelas opções do Browser existente.

O limite do resolver continua explícito: um worker DNS travado pode sobreviver ao deadline assíncrono até o sistema resolver retornar. O semáforo limita o dano e impede crescimento não limitado, mas não transforma a API síncrona do SO em cancelável.

## Testes incorporados

- CONNECT somente para HTTPS público na porta 443.
- Vetores negativos IPv4/IPv6: loopback, privados, link-local, CGNAT, documentação, 6to4, NAT64, IPv4-mapped e outros prefixos especiais.
- Conjunto misto com IP público e privado é rejeitado.
- IPs públicos IPv4/IPv6 passam na validação.
- Cabeçalhos malformados, Host incompatível/duplicado, Content-Length não zero e Transfer-Encoding são rejeitados.
- Requisição a `127.0.0.1:443` recebe 403 antes de qualquer dial.
- Listener é verificado como loopback IPv4 e argumentos Chromium incluem remoção do bypass de loopback.

## Evidência de runtime Windows

O fixture é compilado apenas com `ci-browser-session-smoke` e só é executado com `CAPRI_CI_BROWSER_SESSION_SMOKE=1`. O script abre uma janela Browser separada para `https://example.com/`, aguarda `NavigationCompleted`, verifica URL e título, confirma um perfil recém-criado, captura e fecha a janela.

Além do marcador de navegação, o proxy escreve um marcador CI-only quando um CONNECT foi efetivamente resolvido, validado e conectado. O PowerShell exige `target=example.com:443`. Portanto, uma navegação concluída por bypass não satisfaz o smoke.

## Gates ainda pendentes

1. Rustfmt, Clippy `-D warnings`, testes e build release em Windows x64 MSVC.
2. Build x64 no host Windows 11 ARM64, smoke da sessão WebView2, captura, fechamento isolado e validação do perfil.
3. Inspecionar o artefato de screenshots e logs para confirmar o marcador real `target=example.com:443`.
4. Verificar no runner que WebView2 respeita `AdditionalBrowserArguments` e o bypass list esperado.
5. Supply chain, SBOM e RustSec em execução distinta; advisory `paste` continua aberto até solução compatível.

**Nenhum critério Browser é promovido a PASS nesta evidência.** A evidência descreve implementação e testes adicionados, não resultados CI ainda inexistentes.


## Snapshot de validação CI #1693 — 2026-12-28

- Run: [52298142348](https://github.com/lmacrifilho-prog/Capri/actions/runs/52298142348), HEAD `261333737614acd063c698a891a745d83008f415`.
- Windows x64 MSVC e Windows 11 Enterprise host ARM64 / target x64 permanecem `IN_PROGRESS` na última consulta; os passos de compilação continuam ativos. A captura Browser e o marcador `CONNECT example.com:443` ainda não foram observados em logs concluídos.
- O job RustSec/SBOM terminou `FAIL`: as quatro SBOMs CycloneDX 1.6 foram geradas/validadas e o artifact #18051027492 foi carregado (118.188 bytes; SHA-256 `9f4831eb4abdc9e60a243d47ad01b43504e8edc7f7eef027c758af2916f6e139`). O audit reporta `paste 1.0.15`, `zbus 6.6.0` e `ttf-parser 0.25.1` do lockfile herdado da base #29. O diagnóstico de grafo de features e SBOM passou, mas o audit integral falhou.
- A PR #31 tem base `fix/M0012-ipv6-transition-address-policy` (#29), que ainda não inclui a atualização de dependências da PR #30. Portanto, o resultado desse audit é uma limitação de ordenação/integração da pilha, não uma validação da correção de supply chain atualmente em desenvolvimento na #30.
- Não promover nenhum critério Browser a PASS até ambos os jobs Windows concluírem e o artifact confirmar navegação, CONNECT pelo proxy, captura, janela isolada e cleanup.


- Atualização posterior: a PR head foi alterada apenas para acrescentar este snapshot documental (`cd9c90b750fb6cc4621ba05fdf9b577863fced33`). O GitHub cancelou os jobs Windows da execução #1693 antes de concluírem os testes e antes do smoke da janela (jobs `161738002213` e `161738002277`). Essa conclusão é CANCELLED/SUPERSEDED, não uma falha funcional nem um PASS. É necessária uma nova execução Windows no head documental atual, incluindo os testes da aplicação e o smoke Browser com CONNECT confirmado.
