# Resposta a incidentes

## Eventos que acionam este protocolo

Vazamento de segredo, execução não autorizada, acesso remoto indevido, prompt injection com efeito, corrupção/perda de dados, comportamento privilegiado inesperado, exfiltração, crash com dado sensível, vulnerabilidade crítica ou comprometimento de dependência.

## Procedimento

1. **Parar:** interromper a operação afetada; não continuar tentando contornar controles.
2. **Conter:** revogar/desconectar credencial ou integração quando autorizado e possível; desabilitar ferramenta/capacidade comprometida.
3. **Preservar:** registrar horário, versão, sequência e evidências sanitizadas; evitar copiar dados sensíveis para relatório.
4. **Avaliar:** classificar severidade, ativos, alcance, dados, usuários e persistência.
5. **Comunicar:** informar o usuário/responsável com fatos conhecidos, incertezas e ações tomadas.
6. **Corrigir:** remover causa, rotacionar credenciais, corrigir política e dados afetados.
7. **Verificar:** testar cenário de ataque e regressão.
8. **Aprender:** registrar causa raiz, falhas de controle, ação corretiva e prevenção.

## Severidade

- S0 Crítica: execução/controle não autorizado, exposição grave ou comprometimento sistêmico.
- S1 Alta: vulnerabilidade explorável com impacto relevante ou credencial comprometida.
- S2 Média: falha limitada, mitigável, sem evidência de exploração.
- S3 Baixa: erro operacional sem exposição ou impacto relevante.

A IA não deve minimizar incidente por falta de evidência de abuso. “Não observado” não equivale a “não ocorreu”.
