# ADRs — Capri 1.0

| ID | Tema | Estado | Escopo |
|---|---|---|---|
| ADR-CAPRI-010 | Monólito modular e quatro crates | APPROVED | Boundaries de compilação no mesmo processo. |
| ADR-CAPRI-011 | Policy central e Effect Dispatcher | APPROVED | Enforcement fail-closed de efeitos externos. |
| ADR-CAPRI-012 | SQLite local | APPROVED | Engine local; wrapper/version/build a auditar em M0004. |
| ADR-CAPRI-013 | Windows Credential Manager | APPROVED | Referências opacas para credenciais de provider; limite de blob documentado. |
| ADR-CAPRI-014 | GPUI na apresentação | APPROVED | GPUI isolada; versão imutável a fixar em M0004. |
| ADR-CAPRI-015 | UI Automation worker MTA | APPROVED | COM/UIA fora da thread GPUI, snapshots serializados. |
| ADR-CAPRI-016 | Criptografia/retention/backup | PROPOSED | Exige decisão explícita do responsável de produto. |

ADRs aprovados dentro da autoridade técnica da M0003 não alteram os limites de produto da baseline DEC-012. Uma alteração de requisitos, privacidade, autonomia, plataforma ou escopo continua sujeita a Change Request.
