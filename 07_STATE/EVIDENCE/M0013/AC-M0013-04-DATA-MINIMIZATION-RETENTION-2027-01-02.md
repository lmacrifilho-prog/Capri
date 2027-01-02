# AC-M0013-04 — Minimização e retenção de dados observados

**Estado:** NOT_VERIFIED  
**HEAD funcional inspecionado:** d447cdb3913dedd0d87ebe8a7ccb718f1add24d0

## Evidências de minimização

- `WindowTargetId` é opaco e o contrato proíbe HWND, caminho e título dentro do identificador.
- O adapter limita o número e profundidade de elementos e os comprimentos dos textos acessíveis.
- Para elementos password, `is_password()` é consultado antes de AutomationId e Name; `read_element_labels` retorna `(None, None)` sem invocar o provider. O teste `password_elements_skip_sensitive_label_provider_calls` verifica zero chamadas.
- `CapturedFrame` zera os pixels em `Drop`. A construção inválida também zera o buffer de entrada antes de retornar erro. O tamanho do frame é limitado no domínio.
- O adapter mantém os registros de alvo em uma `HashMap` privada do worker; a porta read-only não declara operação de persistência.

## Lacunas de retenção e sensibilidade

- A política de privacidade do repositório define que screenshots de Computer Use não devem ser salvos por padrão e proíbe dados em logs, crash reports e arquivos temporários. Essa política, por si só, não demonstra que todos os fluxos executáveis a cumprem.
- A inspeção ainda pode retornar títulos de janela e nomes de controles não-password. Não foi demonstrado que esses campos são sempre removidos após a tarefa, nem existe teste cobrindo expurgo completo do conjunto de snapshots.
- A documentação de arquitetura chama observações OCR de efêmeras, mas M0013 não implementa OCR e essa declaração não prova retenção zero da UIA/captura.
- Ainda falta teste ou evidência de runtime que confirme ausência de escrita em disco/SQLite/logs para snapshots e frames, além de uma política explícita de expiração dos metadados.

**Conclusão:** a minimização sensível e a zeroização dos pixels têm controles concretos; retenção integral ainda não está comprovada. AC-M0013-04 permanece NOT_VERIFIED.
