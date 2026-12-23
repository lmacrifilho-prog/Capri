//! Domínio puro para grafos de tarefas e limites de orquestração.
//!
//! Este módulo não executa agentes nem ferramentas. Ele valida a estrutura,
//! a hierarquia de delegação e as regras de retomada antes da camada Application.

use crate::tools::ToolPermission;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

const MAX_TASK_ID_BYTES: usize = 96;
const MAX_OBJECTIVE_BYTES: usize = 16 * 1024;
const MAX_GRAPH_TASKS: usize = 128;
const MAX_DEPENDENCIES_PER_TASK: usize = 32;
pub const HARD_MAX_DELEGATION_DEPTH: u8 = 4;
pub const HARD_MAX_CONCURRENCY: u8 = 4;
pub const HARD_MAX_ITERATIONS: u16 = 100;
pub const HARD_MAX_MODEL_TOKENS: u32 = 65_536;
pub const DEFAULT_MODEL_TOKEN_BUDGET: u32 = 8_192;
pub const HARD_MAX_RUNTIME_MS: u64 = 10 * 60 * 1_000;
pub const HARD_MAX_CONTEXT_BYTES: usize = 256 * 1024;
pub const HARD_MAX_OUTPUT_BYTES: usize = 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskValueFailure {
    InvalidId,
    InvalidObjective,
    InvalidBudget,
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TaskId(String);

impl TaskId {
    pub fn new(value: impl Into<String>) -> Result<Self, TaskValueFailure> {
        let value = value.into();
        if value.is_empty()
            || value.len() > MAX_TASK_ID_BYTES
            || !value.as_bytes()[0].is_ascii_lowercase()
            || !value
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        {
            return Err(TaskValueFailure::InvalidId);
        }
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for TaskId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("TaskId").field(&self.0).finish()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskDefinition {
    id: TaskId,
    parent_id: Option<TaskId>,
    dependencies: Vec<TaskId>,
    objective: String,
    declared_permissions: BTreeSet<ToolPermission>,
}

impl TaskDefinition {
    pub fn new(
        id: TaskId,
        parent_id: Option<TaskId>,
        dependencies: Vec<TaskId>,
        objective: impl Into<String>,
        declared_permissions: BTreeSet<ToolPermission>,
    ) -> Result<Self, TaskValueFailure> {
        let objective = objective.into();
        if objective.trim().is_empty()
            || objective.trim() != objective
            || objective.len() > MAX_OBJECTIVE_BYTES
            || objective.chars().any(char::is_control)
        {
            return Err(TaskValueFailure::InvalidObjective);
        }
        if dependencies.len() > MAX_DEPENDENCIES_PER_TASK {
            return Err(TaskValueFailure::InvalidBudget);
        }
        Ok(Self {
            id,
            parent_id,
            dependencies,
            objective,
            declared_permissions,
        })
    }

    pub fn id(&self) -> &TaskId {
        &self.id
    }
    pub fn parent_id(&self) -> Option<&TaskId> {
        self.parent_id.as_ref()
    }
    pub fn dependencies(&self) -> &[TaskId] {
        &self.dependencies
    }
    pub fn objective(&self) -> &str {
        &self.objective
    }
    pub fn declared_permissions(&self) -> &BTreeSet<ToolPermission> {
        &self.declared_permissions
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskGraphFailure {
    Empty,
    TooManyTasks,
    DuplicateTask,
    MissingParent,
    MissingDependency,
    SelfDependency,
    DuplicateDependency,
    ParentCycle,
    DependencyCycle,
    ParentDependencyCycle,
    PermissionEscalation,
    DelegationTooDeep,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskGraph {
    tasks: BTreeMap<TaskId, TaskDefinition>,
    topological_order: Vec<TaskId>,
    depths: BTreeMap<TaskId, u8>,
}

impl TaskGraph {
    pub fn new(definitions: Vec<TaskDefinition>) -> Result<Self, TaskGraphFailure> {
        if definitions.is_empty() {
            return Err(TaskGraphFailure::Empty);
        }
        if definitions.len() > MAX_GRAPH_TASKS {
            return Err(TaskGraphFailure::TooManyTasks);
        }

        let mut tasks = BTreeMap::new();
        for definition in definitions {
            let id = definition.id.clone();
            if tasks.insert(id, definition).is_some() {
                return Err(TaskGraphFailure::DuplicateTask);
            }
        }

        for definition in tasks.values() {
            if let Some(parent_id) = definition.parent_id() {
                let parent = tasks
                    .get(parent_id)
                    .ok_or(TaskGraphFailure::MissingParent)?;
                if !definition
                    .declared_permissions()
                    .is_subset(parent.declared_permissions())
                {
                    return Err(TaskGraphFailure::PermissionEscalation);
                }
            }

            let mut seen = BTreeSet::new();
            for dependency in definition.dependencies() {
                if dependency == definition.id() {
                    return Err(TaskGraphFailure::SelfDependency);
                }
                if !seen.insert(dependency) {
                    return Err(TaskGraphFailure::DuplicateDependency);
                }
                if !tasks.contains_key(dependency) {
                    return Err(TaskGraphFailure::MissingDependency);
                }
            }
        }

        let mut depths = BTreeMap::new();
        for id in tasks.keys() {
            let mut visiting = BTreeSet::new();
            let depth = Self::parent_depth(id, &tasks, &mut visiting, &mut depths)?;
            if depth > HARD_MAX_DELEGATION_DEPTH {
                return Err(TaskGraphFailure::DelegationTooDeep);
            }
        }

        Self::validate_parent_dependency_cycles(&tasks)?;
        let topological_order = Self::topological_sort(&tasks)?;
        Ok(Self {
            tasks,
            topological_order,
            depths,
        })
    }

    /// Parent gating requires the parent to run before a child can become
    /// ready. Reject any dependency path from a parent back to one of its
    /// descendants, since that would deadlock readiness.
    fn validate_parent_dependency_cycles(
        tasks: &BTreeMap<TaskId, TaskDefinition>,
    ) -> Result<(), TaskGraphFailure> {
        for ancestor in tasks.keys() {
            let descendants: BTreeSet<TaskId> = tasks
                .values()
                .filter_map(|candidate| {
                    let mut parent = candidate.parent_id();
                    while let Some(parent_id) = parent {
                        if parent_id == ancestor {
                            return Some(candidate.id().clone());
                        }
                        parent = tasks.get(parent_id).and_then(TaskDefinition::parent_id);
                    }
                    None
                })
                .collect();

            let mut pending = tasks
                .get(ancestor)
                .ok_or(TaskGraphFailure::MissingParent)?
                .dependencies()
                .to_vec();
            let mut visited = BTreeSet::new();
            while let Some(dependency) = pending.pop() {
                if descendants.contains(&dependency) {
                    return Err(TaskGraphFailure::ParentDependencyCycle);
                }
                if !visited.insert(dependency.clone()) {
                    continue;
                }
                if let Some(definition) = tasks.get(&dependency) {
                    pending.extend(definition.dependencies().iter().cloned());
                }
            }
        }
        Ok(())
    }

    fn parent_depth(
        id: &TaskId,
        tasks: &BTreeMap<TaskId, TaskDefinition>,
        visiting: &mut BTreeSet<TaskId>,
        memo: &mut BTreeMap<TaskId, u8>,
    ) -> Result<u8, TaskGraphFailure> {
        if let Some(depth) = memo.get(id) {
            return Ok(*depth);
        }
        if !visiting.insert(id.clone()) {
            return Err(TaskGraphFailure::ParentCycle);
        }
        let depth = match tasks.get(id).and_then(TaskDefinition::parent_id) {
            Some(parent_id) => Self::parent_depth(parent_id, tasks, visiting, memo)?
                .checked_add(1)
                .ok_or(TaskGraphFailure::DelegationTooDeep)?,
            None => 0,
        };
        visiting.remove(id);
        memo.insert(id.clone(), depth);
        Ok(depth)
    }

    fn topological_sort(
        tasks: &BTreeMap<TaskId, TaskDefinition>,
    ) -> Result<Vec<TaskId>, TaskGraphFailure> {
        let mut indegree = BTreeMap::<TaskId, usize>::new();
        let mut dependents = BTreeMap::<TaskId, Vec<TaskId>>::new();
        for (id, definition) in tasks {
            indegree.insert(id.clone(), definition.dependencies().len());
            for dependency in definition.dependencies() {
                dependents
                    .entry(dependency.clone())
                    .or_default()
                    .push(id.clone());
            }
        }

        let mut ready: BTreeSet<TaskId> = indegree
            .iter()
            .filter_map(|(id, degree)| (*degree == 0).then_some(id.clone()))
            .collect();
        let mut order = Vec::with_capacity(tasks.len());

        while let Some(id) = ready.iter().next().cloned() {
            ready.remove(&id);
            order.push(id.clone());
            if let Some(children) = dependents.get(&id) {
                for child in children {
                    let degree = indegree
                        .get_mut(child)
                        .expect("dependent task must exist in indegree map");
                    *degree -= 1;
                    if *degree == 0 {
                        ready.insert(child.clone());
                    }
                }
            }
        }

        if order.len() != tasks.len() {
            return Err(TaskGraphFailure::DependencyCycle);
        }
        Ok(order)
    }

    pub fn task(&self, id: &TaskId) -> Option<&TaskDefinition> {
        self.tasks.get(id)
    }
    pub fn tasks(&self) -> impl Iterator<Item = &TaskDefinition> {
        self.tasks.values()
    }
    pub fn len(&self) -> usize {
        self.tasks.len()
    }
    pub fn is_empty(&self) -> bool {
        self.tasks.is_empty()
    }
    pub fn topological_order(&self) -> &[TaskId] {
        &self.topological_order
    }
    pub fn depth(&self, id: &TaskId) -> Option<u8> {
        self.depths.get(id).copied()
    }

    /// Stable fingerprint of the task graph contract. Any change in task
    /// identity, objective, parent/dependency edges or declared permissions
    /// invalidates a checkpoint created against the previous graph.
    pub fn fingerprint(&self) -> String {
        let mut hasher = Sha256::new();
        for definition in self.tasks.values() {
            hash_graph_field(&mut hasher, definition.id().as_str().as_bytes());
            hash_graph_field(
                &mut hasher,
                definition.parent_id().map_or("", TaskId::as_str).as_bytes(),
            );
            hash_graph_field(&mut hasher, definition.objective().as_bytes());

            let dependency_count = u64::try_from(definition.dependencies().len())
                .unwrap_or(u64::MAX)
                .to_be_bytes();
            hasher.update(dependency_count);
            for dependency in definition.dependencies() {
                hash_graph_field(&mut hasher, dependency.as_str().as_bytes());
            }

            let permission_count = u64::try_from(definition.declared_permissions().len())
                .unwrap_or(u64::MAX)
                .to_be_bytes();
            hasher.update(permission_count);
            for permission in definition.declared_permissions() {
                hash_graph_field(&mut hasher, format!("{permission:?}").as_bytes());
            }
        }

        let digest = hasher.finalize();
        let mut rendered = String::with_capacity(digest.len() * 2);
        for byte in digest {
            use std::fmt::Write as _;
            let _ = write!(&mut rendered, "{byte:02x}");
        }
        rendered
    }
}

fn hash_graph_field(hasher: &mut Sha256, value: &[u8]) {
    hasher.update((value.len() as u64).to_be_bytes());
    hasher.update(value);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TaskBudget {
    max_depth: u8,
    max_concurrency: u8,
    max_iterations: u16,
    max_model_tokens: u32,
    max_runtime_ms: u64,
    max_context_bytes: usize,
    max_output_bytes: usize,
}

impl TaskBudget {
    pub fn new(
        max_depth: u8,
        max_concurrency: u8,
        max_iterations: u16,
        max_runtime_ms: u64,
        max_context_bytes: usize,
        max_output_bytes: usize,
    ) -> Result<Self, TaskValueFailure> {
        if max_depth > HARD_MAX_DELEGATION_DEPTH
            || max_concurrency == 0
            || max_concurrency > HARD_MAX_CONCURRENCY
            || max_iterations == 0
            || max_iterations > HARD_MAX_ITERATIONS
            || max_runtime_ms == 0
            || max_runtime_ms > HARD_MAX_RUNTIME_MS
            || max_context_bytes == 0
            || max_context_bytes > HARD_MAX_CONTEXT_BYTES
            || max_output_bytes == 0
            || max_output_bytes > HARD_MAX_OUTPUT_BYTES
        {
            return Err(TaskValueFailure::InvalidBudget);
        }
        Ok(Self {
            max_depth,
            max_concurrency,
            max_iterations,
            max_model_tokens: DEFAULT_MODEL_TOKEN_BUDGET,
            max_runtime_ms,
            max_context_bytes,
            max_output_bytes,
        })
    }

    pub const fn max_depth(self) -> u8 {
        self.max_depth
    }
    pub const fn max_concurrency(self) -> u8 {
        self.max_concurrency
    }
    pub const fn max_iterations(self) -> u16 {
        self.max_iterations
    }
    /// Returns a copy with a stricter per-run model-token ceiling.
    pub fn with_model_token_budget(
        mut self,
        max_model_tokens: u32,
    ) -> Result<Self, TaskValueFailure> {
        if max_model_tokens == 0 || max_model_tokens > HARD_MAX_MODEL_TOKENS {
            return Err(TaskValueFailure::InvalidBudget);
        }
        self.max_model_tokens = max_model_tokens;
        Ok(self)
    }

    pub const fn max_model_tokens(self) -> u32 {
        self.max_model_tokens
    }
    pub const fn max_runtime_ms(self) -> u64 {
        self.max_runtime_ms
    }
    pub const fn max_context_bytes(self) -> usize {
        self.max_context_bytes
    }
    pub const fn max_output_bytes(self) -> usize {
        self.max_output_bytes
    }

    /// Stable fingerprint of every configured resource limit. Restoring a run
    /// under a different (especially larger) budget requires a new decision.
    pub fn fingerprint(self) -> String {
        let mut hasher = Sha256::new();
        hasher.update(b"capri-task-budget-v1");
        hash_graph_field(&mut hasher, &[self.max_depth]);
        hash_graph_field(&mut hasher, &[self.max_concurrency]);
        hash_graph_field(&mut hasher, &self.max_iterations.to_be_bytes());
        hash_graph_field(&mut hasher, &self.max_model_tokens.to_be_bytes());
        hash_graph_field(&mut hasher, &self.max_runtime_ms.to_be_bytes());
        hash_graph_field(
            &mut hasher,
            &u64::try_from(self.max_context_bytes)
                .unwrap_or(u64::MAX)
                .to_be_bytes(),
        );
        hash_graph_field(
            &mut hasher,
            &u64::try_from(self.max_output_bytes)
                .unwrap_or(u64::MAX)
                .to_be_bytes(),
        );

        let digest = hasher.finalize();
        let mut rendered = String::with_capacity(digest.len() * 2);
        for byte in digest {
            use std::fmt::Write as _;
            let _ = write!(&mut rendered, "{byte:02x}");
        }
        rendered
    }

    pub fn validate_graph(self, graph: &TaskGraph) -> Result<(), TaskGraphFailure> {
        if graph.depths.values().any(|depth| *depth > self.max_depth) {
            return Err(TaskGraphFailure::DelegationTooDeep);
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskState {
    Queued,
    Ready,
    Running,
    WaitingApproval,
    Cancelling,
    Succeeded,
    Failed,
    Cancelled,
    TimedOut,
    Blocked,
    OutcomeUnknown,
}

impl TaskState {
    pub const fn is_terminal(self) -> bool {
        matches!(
            self,
            Self::Succeeded
                | Self::Failed
                | Self::Cancelled
                | Self::TimedOut
                | Self::Blocked
                | Self::OutcomeUnknown
        )
    }

    pub const fn can_transition_to(self, next: Self) -> bool {
        use TaskState::*;
        matches!(
            (self, next),
            (Queued, Ready | Blocked | Cancelled | TimedOut)
                | (Ready, Running | Blocked | Cancelled | TimedOut)
                | (
                    Running,
                    WaitingApproval
                        | Cancelling
                        | Succeeded
                        | Failed
                        | Cancelled
                        | TimedOut
                        | OutcomeUnknown
                )
                | (
                    WaitingApproval,
                    Running | Blocked | Cancelled | TimedOut | Queued
                )
                | (
                    Cancelling,
                    Succeeded | Cancelled | Failed | OutcomeUnknown | TimedOut
                )
                | (OutcomeUnknown, Queued)
                | (Ready, Queued)
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SideEffectState {
    NotStarted,
    Started,
    Completed,
    OutcomeUnknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RetrySafety {
    Idempotent,
    NonIdempotent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResumeDecision {
    Retry,
    SkipCompleted,
    RequireHumanConfirmation,
}

/// Recovery never retries an uncertain non-idempotent operation by default.
pub const fn resume_decision(
    effect: SideEffectState,
    retry_safety: RetrySafety,
    confirmation_received: bool,
) -> ResumeDecision {
    match effect {
        SideEffectState::NotStarted => ResumeDecision::Retry,
        SideEffectState::Completed => ResumeDecision::SkipCompleted,
        SideEffectState::Started | SideEffectState::OutcomeUnknown => {
            if matches!(retry_safety, RetrySafety::Idempotent) || confirmation_received {
                ResumeDecision::Retry
            } else {
                ResumeDecision::RequireHumanConfirmation
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(value: &str) -> TaskId {
        TaskId::new(value).unwrap()
    }

    fn definition(
        name: &str,
        parent: Option<&str>,
        dependencies: &[&str],
        permissions: &[ToolPermission],
    ) -> TaskDefinition {
        TaskDefinition::new(
            id(name),
            parent.map(id),
            dependencies.iter().map(|value| id(value)).collect(),
            format!("Execute task {name}"),
            permissions.iter().copied().collect(),
        )
        .unwrap()
    }

    #[test]
    fn graph_is_sorted_and_rejects_dependency_cycles() {
        let graph = TaskGraph::new(vec![
            definition("task-c", None, &["task-b"], &[]),
            definition("task-b", None, &["task-a"], &[]),
            definition("task-a", None, &[], &[]),
        ])
        .unwrap();
        assert_eq!(
            graph.topological_order(),
            &[id("task-a"), id("task-b"), id("task-c")]
        );

        let cycle = TaskGraph::new(vec![
            definition("task-a", None, &["task-b"], &[]),
            definition("task-b", None, &["task-a"], &[]),
        ]);
        assert_eq!(cycle, Err(TaskGraphFailure::DependencyCycle));
    }

    #[test]
    fn graph_fingerprint_changes_when_objectives_edges_or_permissions_change() {
        let baseline = TaskGraph::new(vec![
            definition("task-a", None, &[], &[ToolPermission::ReadWorkspace]),
            definition(
                "task-b",
                Some("task-a"),
                &[],
                &[ToolPermission::ReadWorkspace],
            ),
        ])
        .unwrap();
        let changed_objective = TaskGraph::new(vec![
            TaskDefinition::new(
                id("task-a"),
                None,
                Vec::new(),
                "different objective",
                BTreeSet::from([ToolPermission::ReadWorkspace]),
            )
            .unwrap(),
            definition(
                "task-b",
                Some("task-a"),
                &[],
                &[ToolPermission::ReadWorkspace],
            ),
        ])
        .unwrap();
        let changed_parent = TaskGraph::new(vec![
            definition("task-a", None, &[], &[ToolPermission::ReadWorkspace]),
            definition("task-b", None, &[], &[ToolPermission::ReadWorkspace]),
        ])
        .unwrap();
        let changed_permission = TaskGraph::new(vec![
            definition(
                "task-a",
                None,
                &[],
                &[
                    ToolPermission::ReadWorkspace,
                    ToolPermission::WriteWorkspace,
                ],
            ),
            definition(
                "task-b",
                Some("task-a"),
                &[],
                &[ToolPermission::ReadWorkspace],
            ),
        ])
        .unwrap();

        assert_eq!(baseline.fingerprint().len(), 64);
        assert_ne!(baseline.fingerprint(), changed_objective.fingerprint());
        assert_ne!(baseline.fingerprint(), changed_parent.fingerprint());
        assert_ne!(baseline.fingerprint(), changed_permission.fingerprint());
        assert_eq!(baseline.fingerprint(), baseline.fingerprint());
    }

    #[test]
    fn graph_rejects_missing_references_and_duplicate_edges() {
        assert_eq!(
            TaskGraph::new(vec![definition("task-a", None, &["task-missing"], &[])]),
            Err(TaskGraphFailure::MissingDependency)
        );
        assert_eq!(
            TaskGraph::new(vec![
                definition("task-a", None, &[], &[]),
                definition("task-b", None, &["task-a", "task-a"], &[]),
            ]),
            Err(TaskGraphFailure::DuplicateDependency)
        );
    }

    #[test]
    fn graph_rejects_dependency_paths_that_require_a_parent_descendant_first() {
        let graph = TaskGraph::new(vec![
            definition("task-parent", None, &["task-middle"], &[]),
            definition("task-middle", None, &["task-child"], &[]),
            definition("task-child", Some("task-parent"), &[], &[]),
        ]);
        assert_eq!(graph, Err(TaskGraphFailure::ParentDependencyCycle));
    }

    #[test]
    fn child_cannot_escalate_parent_permissions() {
        let graph = TaskGraph::new(vec![
            definition("task-parent", None, &[], &[ToolPermission::ReadWorkspace]),
            definition(
                "task-child",
                Some("task-parent"),
                &[],
                &[ToolPermission::WriteWorkspace],
            ),
        ]);
        assert_eq!(graph, Err(TaskGraphFailure::PermissionEscalation));
    }

    #[test]
    fn parent_cycles_and_excessive_depth_are_rejected() {
        let parent_cycle = TaskGraph::new(vec![
            definition("task-a", Some("task-b"), &[], &[]),
            definition("task-b", Some("task-a"), &[], &[]),
        ]);
        assert_eq!(parent_cycle, Err(TaskGraphFailure::ParentCycle));

        let deep = TaskGraph::new(vec![
            definition("task-a", None, &[], &[]),
            definition("task-b", Some("task-a"), &[], &[]),
            definition("task-c", Some("task-b"), &[], &[]),
            definition("task-d", Some("task-c"), &[], &[]),
            definition("task-e", Some("task-d"), &[], &[]),
            definition("task-f", Some("task-e"), &[], &[]),
        ]);
        assert_eq!(deep, Err(TaskGraphFailure::DelegationTooDeep));
    }

    #[test]
    fn budgets_have_hard_upper_bounds() {
        assert!(TaskBudget::new(4, 4, 100, 600_000, 262_144, 1_048_576).is_ok());
        assert_eq!(
            TaskBudget::new(5, 4, 100, 600_000, 262_144, 1_048_576),
            Err(TaskValueFailure::InvalidBudget)
        );
        assert_eq!(
            TaskBudget::new(1, 5, 100, 600_000, 262_144, 1_048_576),
            Err(TaskValueFailure::InvalidBudget)
        );
    }

    #[test]
    fn budget_fingerprint_changes_when_any_resource_limit_changes() {
        let base = TaskBudget::new(1, 1, 8, 60_000, 16_384, 32_768).unwrap();
        let token_changed = base.with_model_token_budget(4_096).unwrap();
        let runtime_changed = TaskBudget::new(1, 1, 8, 30_000, 16_384, 32_768).unwrap();
        assert_eq!(base.fingerprint().len(), 64);
        assert_ne!(base.fingerprint(), token_changed.fingerprint());
        assert_ne!(base.fingerprint(), runtime_changed.fingerprint());
    }

    #[test]
    fn model_token_budget_has_a_hard_upper_bound_and_can_be_reduced() {
        let base = TaskBudget::new(1, 1, 8, 60_000, 16_384, 32_768).unwrap();
        assert_eq!(base.max_model_tokens(), DEFAULT_MODEL_TOKEN_BUDGET);
        assert_eq!(
            base.with_model_token_budget(0),
            Err(TaskValueFailure::InvalidBudget)
        );
        assert_eq!(
            base.with_model_token_budget(HARD_MAX_MODEL_TOKENS + 1),
            Err(TaskValueFailure::InvalidBudget)
        );
        let restricted = base.with_model_token_budget(4_096).unwrap();
        assert_eq!(restricted.max_model_tokens(), 4_096);
    }

    #[test]
    fn task_state_machine_rejects_terminal_reentry() {
        assert!(TaskState::Queued.can_transition_to(TaskState::Ready));
        assert!(TaskState::Running.can_transition_to(TaskState::Succeeded));
        assert!(!TaskState::Succeeded.can_transition_to(TaskState::Running));
        assert!(!TaskState::Failed.can_transition_to(TaskState::Ready));
    }

    #[test]
    fn uncertain_non_idempotent_effect_requires_confirmation_before_resume() {
        assert_eq!(
            resume_decision(
                SideEffectState::OutcomeUnknown,
                RetrySafety::NonIdempotent,
                false
            ),
            ResumeDecision::RequireHumanConfirmation
        );
        assert_eq!(
            resume_decision(SideEffectState::Started, RetrySafety::NonIdempotent, true),
            ResumeDecision::Retry
        );
        assert_eq!(
            resume_decision(
                SideEffectState::OutcomeUnknown,
                RetrySafety::Idempotent,
                false
            ),
            ResumeDecision::Retry
        );
        assert_eq!(
            resume_decision(
                SideEffectState::Completed,
                RetrySafety::NonIdempotent,
                false
            ),
            ResumeDecision::SkipCompleted
        );
    }
}
