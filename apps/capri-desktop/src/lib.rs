            ),
            SkillStatus::Revoked => card.child(
                div()
                    .id("skills-revoked-status")
                    .role(Role::Status)
                    .text_size(px(11.))
                    .text_color(rgb(design_tokens::MUTED))
                    .child("Skill revogada"),
            ),
        }
    }

    fn agents_workspace(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mut panel = div()
            .id("agents-runtime-workspace")
            .role(Role::Group)
            .accessibility_id("capri.agents.runtime-workspace")
            .flex()
            .flex_col()
            .gap_3()
            .w_full()
            .child(
                div()
                    .id("agents-refresh-status")
                    .role(Role::Button)
                    .focusable()
                    .tab_stop(true)
                    .accessibility_id("capri.agents.refresh-status")
                    .aria_label("Atualizar o snapshot do runtime de orquestração.")
                    .on_click(cx.listener(|_view, _event, _window, cx| {
                        cx.notify();
                    }))
                    .px_3()
                    .py_2()
                    .rounded_md()
                    .bg(rgb(design_tokens::SURFACE_ACTIVE))
                    .text_color(rgb(design_tokens::TEXT_PRIMARY))
                    .child("Atualizar estado"),
            );

        let Some(session) = self.runtime.orchestration_session() else {
            return panel.child(Self::info_card(
                "RUNTIME DE ORQUESTRAÇÃO",
                "Não conectado",
                "O shell não recebeu uma sessão viva do orquestrador. Nenhuma tarefa fictícia é exibida e nenhuma execução é iniciada.",
                design_tokens::WARNING,
            ));
        };

        match session.snapshot() {
            Ok(snapshot) => {
                let progress = snapshot.progress;
                panel = panel
                    .child(
                        div()
                            .id("agents-run-summary")
                            .role(Role::Group)
                            .accessibility_id("capri.agents.run-summary")
                            .flex()
                            .flex_col()
                            .gap_2()
                            .p_4()
                            .rounded_lg()
                            .bg(rgb(design_tokens::OVERVIEW_SURFACE))
                            .child(
                                div()
                                    .text_size(px(10.))
                                    .text_color(rgb(design_tokens::OVERVIEW_ACCENT))
                                    .child("SESSÃO ATIVA"),
                            )
                            .child(
                                div()
                                    .text_size(px(14.))
                                    .text_color(rgb(design_tokens::TEXT_PRIMARY))
                                    .child(format!("Run {}", snapshot.run_id)),
                            )
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(rgb(design_tokens::OVERVIEW_TEXT))
                                    .child(format!(
                                        "Resultado: {:?} · eventos persistidos: {}",
                                        progress.outcome, progress.last_event_sequence
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_3()
                            .child(Self::info_card(
                                "TAREFAS",
                                format!("{}/{}", progress.succeeded, progress.total),
                                format!(
                                    "{} prontas · {} em execução · {} bloqueadas",
                                    progress.ready, progress.running, progress.blocked
                                ),
                                design_tokens::ACCENT,
                            ))
                            .child(Self::info_card(
                                "APROVAÇÃO HUMANA",
                                progress.waiting_approval.to_string(),
                                "Tarefas aguardando decisão explícita; esta tela ainda não executa o broker de aprovação.",
                                design_tokens::WARNING,
                            ))
                            .child(Self::info_card(
                                "TOKENS DE MODELO",
                                format!("{}/{}", progress.model_tokens_used, progress.model_tokens_limit),
                                format!("{} tentativa(s) contabilizada(s).", progress.total_attempts),
                                design_tokens::NEUTRAL_ACCENT,
                            )),
                    );

                for task in snapshot.task_states {
                    panel = panel.child(
                        div()
                            .id(SharedString::from(format!(
                                "agents-task-{}",
                                task.task_id.as_str()
                            )))
                            .role(Role::Status)
                            .accessibility_id(SharedString::from(format!(
                                "capri.agents.task.{}",
                                task.task_id.as_str()
                            )))
                            .flex()
                            .items_center()
                            .justify_between()
                            .p_3()
                            .rounded_md()
                            .bg(rgb(design_tokens::SURFACE))
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(rgb(design_tokens::TEXT_PRIMARY))
                                    .child(task.task_id.as_str().to_owned()),
                            )
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .text_color(rgb(design_tokens::TEXT_SECONDARY))
                                    .child(format!("{:?}", task.state)),
                            ),
                    );
                }
                panel
            }
            Err(OrchestrationSessionHandleFailure::Busy) => panel.child(Self::info_card(
                "RUNTIME DE ORQUESTRAÇÃO",
                "Ocupado",
                "A sessão está atualizando seu estado durável. A renderização não bloqueou a interface nem inferiu um estado.",
                design_tokens::WARNING,
            )),
            Err(OrchestrationSessionHandleFailure::Unavailable) => panel.child(Self::info_card(
                "RUNTIME DE ORQUESTRAÇÃO",
                "Indisponível",
                "Não foi possível obter um snapshot consistente da sessão.",
                design_tokens::ERROR,
            )),
        }
    }
