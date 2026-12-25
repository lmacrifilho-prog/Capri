//! Registro, autorização e execução controlada de ferramentas.
//!
//! A UI não é uma fronteira de segurança: toda invocação é validada e
//! autorizada novamente nesta camada antes de alcançar o executor.

#![forbid(unsafe_code)]

use capri_domain::tools::ToolSchemaFailure;
pub use capri_domain::tools::{
    ToolId, ToolManifest, ToolOrigin, ToolPermission, ToolRisk, ToolSchema, ToolValue, ToolVersion,
};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex, RwLock};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const MAX_SCHEMA_DEPTH: usize = 16;
const MAX_APPROVAL_TTL: Duration = Duration::from_secs(300);
const MAX_ACTIVE_TOOL_WORKERS: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ToolPrincipal {
    System,
    Human,
    Model,
    Agent,
}

/// Policy starts empty. Grants are explicit and are held by the backend.
#[derive(Clone, Default)]
pub struct ToolPolicyEngine {
    grants: Arc<RwLock<BTreeMap<ToolPrincipal, BTreeSet<ToolPermission>>>>,
}

impl fmt::Debug for ToolPolicyEngine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ToolPolicyEngine([backend policy])")
    }
}

impl ToolPolicyEngine {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn grant(
        &self,
        principal: ToolPrincipal,
        permission: ToolPermission,
    ) -> Result<(), ToolPolicyFailure> {
        let mut grants = self
            .grants
            .write()
            .map_err(|_| ToolPolicyFailure::Unavailable)?;
        grants.entry(principal).or_default().insert(permission);
        Ok(())
    }

    pub fn revoke(
        &self,
        principal: ToolPrincipal,
        permission: ToolPermission,
    ) -> Result<bool, ToolPolicyFailure> {
        let mut grants = self
            .grants
            .write()
            .map_err(|_| ToolPolicyFailure::Unavailable)?;
        Ok(grants
            .get_mut(&principal)
            .is_some_and(|permissions| permissions.remove(&permission)))
    }

    pub fn replace_permissions(
        &self,
        principal: ToolPrincipal,
        permissions: BTreeSet<ToolPermission>,
    ) -> Result<(), ToolPolicyFailure> {
        let mut grants = self
            .grants
            .write()
            .map_err(|_| ToolPolicyFailure::Unavailable)?;
        if permissions.is_empty() {
            grants.remove(&principal);
        } else {
            grants.insert(principal, permissions);
        }
        Ok(())
    }

    pub fn authorize(
        &self,
        manifest: &ToolManifest,
        principal: ToolPrincipal,
    ) -> Result<(), ToolPolicyFailure> {
        if manifest.permissions().is_empty() {
            return Err(ToolPolicyFailure::NoDeclaredPermissions);
        }
        let grants = self
            .grants
            .read()
            .map_err(|_| ToolPolicyFailure::Unavailable)?;
        let granted = grants
            .get(&principal)
            .ok_or(ToolPolicyFailure::NoPermissionsGranted)?;
        for permission in manifest.permissions() {
            if !granted.contains(permission) {
                return Err(ToolPolicyFailure::PermissionNotGranted(*permission));
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolPolicyFailure {
    Unavailable,
    NoDeclaredPermissions,
    NoPermissionsGranted,
    PermissionNotGranted(ToolPermission),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolRegistryFailure {
    DuplicateTool,
    McpRequiresGuard,
}

#[derive(Clone, Default)]
pub struct ToolRegistry {
    entries: BTreeMap<ToolId, ToolManifest>,
}

impl fmt::Debug for ToolRegistry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ToolRegistry")
            .field("registered_tools", &self.entries.len())
            .finish()
    }
}

impl ToolRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Registration is deterministic and never silently replaces an entry.
    pub fn register(&mut self, manifest: ToolManifest) -> Result<(), ToolRegistryFailure> {
        // MCP IDs are a reserved namespace. A remote descriptor may never enter
        // the ordinary registry or inherit the generic executor by accident.
        if manifest.origin() == ToolOrigin::McpServer || manifest.id().as_str().starts_with("mcp-") {
            return Err(ToolRegistryFailure::McpRequiresGuard);
        }
        let id = manifest.id().clone();
        match self.entries.entry(id) {
            std::collections::btree_map::Entry::Vacant(entry) => {
                entry.insert(manifest);
                Ok(())
            }
            std::collections::btree_map::Entry::Occupied(_) => {
                Err(ToolRegistryFailure::DuplicateTool)
            }
        }
    }

    pub fn get(&self, id: &ToolId) -> Option<&ToolManifest> {
        self.entries.get(id)
    }

    pub fn manifests(&self) -> Vec<ToolManifest> {
        self.entries.values().cloned().collect()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct ToolInvocation {
    tool_id: ToolId,
    version: ToolVersion,
    target: Option<String>,
    input: ToolValue,
}

impl fmt::Debug for ToolInvocation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ToolInvocation")
            .field("tool_id", &self.tool_id.as_str())
            .field("version", &self.version)
            .field("target", &"[redacted]")
            .field("input", &"[redacted]")
            .finish()
    }
}

impl ToolInvocation {
    pub fn new(
        tool_id: ToolId,
        version: ToolVersion,
        target: Option<String>,
        input: ToolValue,
    ) -> Result<Self, ToolInvocationFailure> {
        if target.as_ref().is_some_and(|value| {
            value.is_empty() || value.len() > 512 || value.chars().any(char::is_control)
        }) {
            return Err(ToolInvocationFailure::InvalidTarget);
        }
        Ok(Self {
            tool_id,
            version,
            target,
            input,
        })
    }

    pub fn tool_id(&self) -> &ToolId {
        &self.tool_id
    }

    pub const fn version(&self) -> ToolVersion {
        self.version
    }

    pub fn target(&self) -> Option<&str> {
        self.target.as_deref()
    }

    pub fn input(&self) -> &ToolValue {
        &self.input
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolInvocationFailure {
    InvalidTarget,
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct ToolApprovalId(String);

impl fmt::Debug for ToolApprovalId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ToolApprovalId([redacted])")
    }
}

impl ToolApprovalId {
    pub fn new(value: impl Into<String>) -> Result<Self, ToolApprovalFailure> {
        let value = value.into();
        if !(16..=64).contains(&value.len())
            || !value
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        {
            return Err(ToolApprovalFailure::InvalidId);
        }
        Ok(Self(value))
    }
}

#[derive(Clone)]
pub struct ToolApprovalRequest {
    pub manifest: ToolManifest,
    pub invocation: ToolInvocation,
}

impl fmt::Debug for ToolApprovalRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ToolApprovalRequest")
            .field("tool_id", &self.invocation.tool_id.as_str())
            .field("version", &self.invocation.version)
            .field("risk", &self.manifest.risk())
            .field("target", &"[redacted]")
            .field("input", &"[redacted]")
            .finish()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToolApprovalDecision {
    Approved {
        approval_id: ToolApprovalId,
        valid_for: Duration,
    },
    Denied,
}

pub trait ToolApprovalPort: Send + Sync {
    /// This port must represent an explicit human decision, not model output.
    fn request_approval(
        &self,
        request: &ToolApprovalRequest,
    ) -> Result<ToolApprovalDecision, ToolApprovalFailure>;

    /// Requests approval while observing the task's cancellation token.
    ///
    /// Implementations with blocking human prompts should override this method
    /// and interrupt the wait when cancellation is requested. The default
    /// preserves compatibility with nonblocking/legacy ports and checks both
    /// before and after their approval request.
    fn request_approval_with_cancellation(
        &self,
        request: &ToolApprovalRequest,
        cancellation: &ToolCancellation,
    ) -> Result<ToolApprovalDecision, ToolApprovalFailure> {
        if cancellation.is_requested() {
            return Err(ToolApprovalFailure::Cancelled);
        }
        let decision = self.request_approval(request)?;
        if cancellation.is_requested() {
            return Err(ToolApprovalFailure::Cancelled);
        }
        Ok(decision)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolApprovalFailure {
    InvalidId,
    InvalidLifetime,
    DuplicateId,
    Unavailable,
    Denied,
    Missing,
    Expired,
    OperationMismatch,
    Cancelled,
}

#[derive(Clone)]
pub struct ToolApprovalLedger {
    entries: Arc<Mutex<BTreeMap<ToolApprovalId, StoredApproval>>>,
}

impl fmt::Debug for ToolApprovalLedger {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ToolApprovalLedger([opaque approvals])")
    }
}

struct StoredApproval {
    invocation: ToolInvocation,
    principal: ToolPrincipal,
    expires_at: Instant,
}

impl ToolApprovalLedger {
    pub fn new() -> Self {
        Self::default()
    }

    fn issue(
        &self,
        id: ToolApprovalId,
        invocation: ToolInvocation,
        principal: ToolPrincipal,
        valid_for: Duration,
    ) -> Result<(), ToolApprovalFailure> {
        if valid_for.is_zero() || valid_for > MAX_APPROVAL_TTL {
            return Err(ToolApprovalFailure::InvalidLifetime);
        }
        let expires_at = Instant::now()
            .checked_add(valid_for)
            .ok_or(ToolApprovalFailure::InvalidLifetime)?;
        let mut entries = self
            .entries
            .lock()
            .map_err(|_| ToolApprovalFailure::Unavailable)?;
        match entries.entry(id) {
            std::collections::btree_map::Entry::Vacant(entry) => {
                entry.insert(StoredApproval {
                    invocation,
                    principal,
                    expires_at,
                });
                Ok(())
            }
            std::collections::btree_map::Entry::Occupied(_) => {
                Err(ToolApprovalFailure::DuplicateId)
            }
        }
    }

    /// Removes the grant before checking it: even a mismatched attempt burns it.
    fn consume(
        &self,
        id: &ToolApprovalId,
        invocation: &ToolInvocation,
        principal: ToolPrincipal,
    ) -> Result<(), ToolApprovalFailure> {
        let approval = self
            .entries
            .lock()
            .map_err(|_| ToolApprovalFailure::Unavailable)?
            .remove(id)
            .ok_or(ToolApprovalFailure::Missing)?;
        if Instant::now() >= approval.expires_at {
            return Err(ToolApprovalFailure::Expired);
        }
        if approval.principal != principal || approval.invocation != *invocation {
            return Err(ToolApprovalFailure::OperationMismatch);
        }
        Ok(())
    }
}

impl Default for ToolApprovalLedger {
    fn default() -> Self {
        Self {
            entries: Arc::new(Mutex::new(BTreeMap::new())),
        }
    }
}

#[derive(Clone)]
pub struct ToolApprovalService {
    port: Arc<dyn ToolApprovalPort>,
    ledger: ToolApprovalLedger,
}

impl fmt::Debug for ToolApprovalService {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ToolApprovalService([configured])")
    }
}

impl ToolApprovalService {
    pub fn new(port: Arc<dyn ToolApprovalPort>, ledger: ToolApprovalLedger) -> Self {
        Self { port, ledger }
    }

    pub fn request(
        &self,
        registry: &ToolRegistry,
        policy: &ToolPolicyEngine,
        principal: ToolPrincipal,
        invocation: &ToolInvocation,
    ) -> Result<ToolApprovalId, ToolApprovalFailure> {
        self.request_inner(registry, policy, principal, invocation, None)
    }

    pub fn request_with_cancellation(
        &self,
        registry: &ToolRegistry,
        policy: &ToolPolicyEngine,
        principal: ToolPrincipal,
        invocation: &ToolInvocation,
        cancellation: &ToolCancellation,
    ) -> Result<ToolApprovalId, ToolApprovalFailure> {
        self.request_inner(registry, policy, principal, invocation, Some(cancellation))
    }

    fn request_inner(
        &self,
        registry: &ToolRegistry,
        policy: &ToolPolicyEngine,
        principal: ToolPrincipal,
        invocation: &ToolInvocation,
        cancellation: Option<&ToolCancellation>,
    ) -> Result<ToolApprovalId, ToolApprovalFailure> {
        if cancellation.is_some_and(ToolCancellation::is_requested) {
            return Err(ToolApprovalFailure::Cancelled);
        }
        let manifest = registry
            .get(invocation.tool_id())
            .ok_or(ToolApprovalFailure::Missing)?;
        if manifest.version() != invocation.version || manifest.risk() < ToolRisk::Sensitive {
            return Err(ToolApprovalFailure::Denied);
        }
        let input_bytes = json_size(&invocation.input).ok_or(ToolApprovalFailure::Denied)?;
        if input_bytes > manifest.max_input_bytes() {
            return Err(ToolApprovalFailure::Denied);
        }
        manifest
            .input_schema()
            .validate(&invocation.input, MAX_SCHEMA_DEPTH)
            .map_err(|_| ToolApprovalFailure::Denied)?;
        policy
            .authorize(manifest, principal)
            .map_err(|_| ToolApprovalFailure::Denied)?;

        let request = ToolApprovalRequest {
            manifest: manifest.clone(),
            invocation: invocation.clone(),
        };
        let decision = match cancellation {
            Some(cancellation) => self
                .port
                .request_approval_with_cancellation(&request, cancellation)?,
            None => self.port.request_approval(&request)?,
        };
        // Do not mint a short-lived grant if cancellation raced with approval.
        if cancellation.is_some_and(ToolCancellation::is_requested) {
            return Err(ToolApprovalFailure::Cancelled);
        }
        match decision {
            ToolApprovalDecision::Denied => Err(ToolApprovalFailure::Denied),
            ToolApprovalDecision::Approved {
                approval_id,
                valid_for,
            } => {
                self.ledger.issue(
                    approval_id.clone(),
                    invocation.clone(),
                    principal,
                    valid_for,
                )?;
                Ok(approval_id)
            }
        }
    }
}

#[derive(Clone, Default)]
pub struct ToolCancellation {
    requested: Arc<AtomicBool>,
}

impl ToolCancellation {
    pub fn new() -> Self {
        Self::default()
    }

    pub(crate) fn from_shared_flag(requested: Arc<AtomicBool>) -> Self {
        Self { requested }
    }

    pub fn request(&self) -> bool {
        !self.requested.swap(true, Ordering::AcqRel)
    }

    pub fn is_requested(&self) -> bool {
        self.requested.load(Ordering::Acquire)
    }
}

impl fmt::Debug for ToolCancellation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ToolCancellation")
            .field("requested", &self.is_requested())
            .finish()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolExecutionFailure {
    Cancelled,
    Failed,
}

pub trait ToolExecutor: Send + Sync {
    fn execute(
        &self,
        manifest: &ToolManifest,
        invocation: &ToolInvocation,
        cancellation: &ToolCancellation,
    ) -> Result<ToolValue, ToolExecutionFailure>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolAuditOutcome {
    Started,
    Succeeded,
    Rejected,
    TimedOutOutcomeUnknown,
    Cancelled,
    Failed,
    InvalidOutput,
    OutputTooLarge,
}

#[derive(Clone, PartialEq, Eq)]
pub struct ToolAuditEvent {
    pub timestamp_unix_ms: i64,
    pub tool_id: String,
    pub version: ToolVersion,
    pub principal: ToolPrincipal,
    pub risk: ToolRisk,
    pub outcome: ToolAuditOutcome,
    pub input_bytes: usize,
    pub output_bytes: usize,
    pub elapsed_ms: u64,
}

impl fmt::Debug for ToolAuditEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ToolAuditEvent")
            .field("timestamp_unix_ms", &self.timestamp_unix_ms)
            .field("tool_id", &self.tool_id)
            .field("version", &self.version)
            .field("principal", &self.principal)
            .field("risk", &self.risk)
            .field("outcome", &self.outcome)
            .field("input_bytes", &self.input_bytes)
            .field("output_bytes", &self.output_bytes)
            .field("elapsed_ms", &self.elapsed_ms)
            .field("payload", &"[not recorded]")
            .finish()
    }
}

pub trait ToolAuditSink: Send + Sync {
    fn record(&self, event: ToolAuditEvent) -> Result<(), ToolAuditFailure>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolAuditFailure {
    Unavailable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolDispatchFailure {
    UnknownTool,
    VersionMismatch,
    InvalidInput(ToolSchemaFailure),
    InputTooLarge,
    PermissionDenied(ToolPolicyFailure),
    ApprovalRequired,
    ApprovalInvalid(ToolApprovalFailure),
    CancelledBeforeExecution,
    Cancelled,
    ExecutorUnavailable,
    ConcurrencyLimitReached,
    ExecutionFailed,
    TimedOutOutcomeUnknown,
    InvalidOutput(ToolSchemaFailure),
    OutputTooLarge,
    AuditUnavailable,
    AuditFailedAfterExecution,
    McpBindingInvalid,
    McpRegistrationRejected,
    McpExecutionDisabled,
}

struct ActiveWorkerGuard(Arc<AtomicUsize>);

impl Drop for ActiveWorkerGuard {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::AcqRel);
    }
}

pub(crate) trait ToolDispatchGuard: Send + Sync {
    /// Revalidates the exact reviewed MCP contract and persisted local policy.
    fn is_current(&self) -> bool;
}

#[derive(Clone)]
struct GuardedMcpTool {
    manifest: ToolManifest,
    guard: Arc<dyn ToolDispatchGuard>,
}

pub struct ToolDispatcher {
    registry: Arc<ToolRegistry>,
    guarded_mcp_tools: RwLock<BTreeMap<ToolId, GuardedMcpTool>>,
    policy: ToolPolicyEngine,
    approvals: ToolApprovalLedger,
    approval_service: Arc<Mutex<Option<ToolApprovalService>>>,
    executor: Arc<dyn ToolExecutor>,
    audit: Arc<dyn ToolAuditSink>,
    active_workers: Arc<AtomicUsize>,
}

impl fmt::Debug for ToolDispatcher {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ToolDispatcher([backend enforcement])")
    }
}

impl ToolDispatcher {
    pub fn new(
        registry: ToolRegistry,
        policy: ToolPolicyEngine,
        approvals: ToolApprovalLedger,
        executor: Arc<dyn ToolExecutor>,
        audit: Arc<dyn ToolAuditSink>,
    ) -> Self {
        Self {
            registry: Arc::new(registry),
            guarded_mcp_tools: RwLock::new(BTreeMap::new()),
            policy,
            approvals,
            approval_service: Arc::new(Mutex::new(None)),
            executor,
            audit,
            active_workers: Arc::new(AtomicUsize::new(0)),
        }
    }

    /// Registers an MCP manifest only with a catalog-owned, revalidating guard.
    /// The guard is checked at dispatch and MCP is still denied before executor
    /// invocation until a separate remote-execution gate is implemented.
    pub(crate) fn register_guarded_mcp_tool(
        &self,
        manifest: ToolManifest,
        guard: Arc<dyn ToolDispatchGuard>,
    ) -> Result<(), ToolDispatchFailure> {
        if manifest.origin() != ToolOrigin::McpServer
            || !manifest.id().as_str().starts_with("mcp-")
        {
            return Err(ToolDispatchFailure::McpBindingInvalid);
        }
        if self.registry.get(manifest.id()).is_some() {
            return Err(ToolDispatchFailure::McpRegistrationRejected);
        }
        let mut entries = self
            .guarded_mcp_tools
            .write()
            .map_err(|_| ToolDispatchFailure::McpBindingInvalid)?;
        if entries.contains_key(manifest.id()) {
            return Err(ToolDispatchFailure::McpRegistrationRejected);
        }
        entries.insert(manifest.id().clone(), GuardedMcpTool { manifest, guard });
        Ok(())
    }

    /// Returns an immutable manifest snapshot for capability review.
    pub fn manifest(&self, id: &ToolId) -> Option<ToolManifest> {
        self.guarded_mcp_tools
            .read()
            .ok()
            .and_then(|entries| entries.get(id).map(|entry| entry.manifest.clone()))
            .or_else(|| self.registry.get(id).cloned())
    }

    pub fn manifests(&self) -> Vec<ToolManifest> {
        let mut manifests = self.registry.manifests();
        if let Ok(entries) = self.guarded_mcp_tools.read() {
            manifests.extend(entries.values().map(|entry| entry.manifest.clone()));
        }
        manifests.sort_by(|left, right| left.id().cmp(right.id()));
        manifests
    }

    /// Replaces Model grants explicitly. Task scopes still narrow these grants,
    /// and sensitive/destructive operations still require the human approval port.
    pub fn replace_agent_permissions(
        &self,
        permissions: BTreeSet<ToolPermission>,
    ) -> Result<(), ToolPolicyFailure> {
        self.policy
            .replace_permissions(ToolPrincipal::Agent, permissions)
    }

    /// Installs the UI approval boundary on the shared dispatcher. The catalog and
    /// backend policy remain unchanged; absent ports keep sensitive actions closed.
    pub fn set_approval_port(
        &self,
        port: Arc<dyn ToolApprovalPort>,
    ) -> Result<(), ToolApprovalFailure> {
        let mut approval_service = self
            .approval_service
            .lock()
            .map_err(|_| ToolApprovalFailure::Unavailable)?;
        *approval_service = Some(ToolApprovalService::new(port, self.approvals.clone()));
        Ok(())
    }

    /// Connects the approval boundary to a port that requires an explicit human decision.
    /// Sensitive tools remain unavailable when no approval port is configured.
    pub fn with_approval_port(self, port: Arc<dyn ToolApprovalPort>) -> Self {
        let _ = self.set_approval_port(port);
        self
    }

    pub fn dispatch(
        &self,
        invocation: ToolInvocation,
        approval_id: Option<&ToolApprovalId>,
        cancellation: &ToolCancellation,
    ) -> Result<ToolValue, ToolDispatchFailure> {
        self.dispatch_as(ToolPrincipal::Model, invocation, approval_id, cancellation)
    }

    pub(crate) fn dispatch_for_agent(
        &self,
        invocation: ToolInvocation,
        approval_id: Option<&ToolApprovalId>,
        cancellation: &ToolCancellation,
    ) -> Result<ToolValue, ToolDispatchFailure> {
        self.dispatch_as(ToolPrincipal::Agent, invocation, approval_id, cancellation)
    }

    fn dispatch_as(
        &self,
        principal: ToolPrincipal,
        invocation: ToolInvocation,
        approval_id: Option<&ToolApprovalId>,
        cancellation: &ToolCancellation,
    ) -> Result<ToolValue, ToolDispatchFailure> {
        if cancellation.is_requested() {
            return Err(ToolDispatchFailure::CancelledBeforeExecution);
        }
        let guarded_mcp = self
            .guarded_mcp_tools
            .read()
            .map_err(|_| ToolDispatchFailure::McpBindingInvalid)?
            .get(invocation.tool_id())
            .cloned();
        let manifest = match &guarded_mcp {
            Some(entry) => entry.manifest.clone(),
            None => self
                .registry
                .get(invocation.tool_id())
                .ok_or(ToolDispatchFailure::UnknownTool)?
                .clone(),
        };
        if manifest.version() != invocation.version {
            return Err(ToolDispatchFailure::VersionMismatch);
        }

        let input_bytes = json_size(&invocation.input).ok_or(ToolDispatchFailure::InputTooLarge)?;
        if input_bytes > manifest.max_input_bytes() {
            return Err(ToolDispatchFailure::InputTooLarge);
        }
        manifest
            .input_schema()
            .validate(&invocation.input, MAX_SCHEMA_DEPTH)
            .map_err(ToolDispatchFailure::InvalidInput)?;

        // A guarded MCP manifest is visible for review, but it is not an
        // execution capability. Revalidate the binding and local policy on
        // every attempt, audit the rejection, and stop before human approval,
        // worker creation, network I/O, or the generic ToolExecutor.
        if let Some(entry) = guarded_mcp {
            if !entry.guard.is_current() {
                self.record_event(
                    &manifest,
                    principal,
                    ToolAuditOutcome::Rejected,
                    input_bytes,
                    0,
                    0,
                )
                .map_err(|_| ToolDispatchFailure::AuditUnavailable)?;
                return Err(ToolDispatchFailure::McpBindingInvalid);
            }
            self.policy
                .authorize(&manifest, principal)
                .map_err(ToolDispatchFailure::PermissionDenied)?;
            self.record_event(
                &manifest,
                principal,
                ToolAuditOutcome::Rejected,
                input_bytes,
                0,
                0,
            )
            .map_err(|_| ToolDispatchFailure::AuditUnavailable)?;
            return Err(ToolDispatchFailure::McpExecutionDisabled);
        }

        self.policy
            .authorize(&manifest, principal)
            .map_err(ToolDispatchFailure::PermissionDenied)?;

        if manifest.risk() >= ToolRisk::Sensitive {
            let issued_id = match approval_id {
                Some(id) => id.clone(),
                None => {
                    let service = self
                        .approval_service
                        .lock()
                        .map_err(|_| {
                            ToolDispatchFailure::ApprovalInvalid(ToolApprovalFailure::Unavailable)
                        })?
                        .clone()
                        .ok_or(ToolDispatchFailure::ApprovalRequired)?;
                    match service.request_with_cancellation(
                        &self.registry,
                        &self.policy,
                        principal,
                        &invocation,
                        cancellation,
                    ) {
                        Ok(approval_id) => approval_id,
                        Err(ToolApprovalFailure::Cancelled) => {
                            return Err(ToolDispatchFailure::CancelledBeforeExecution);
                        }
                        Err(error) => {
                            return Err(ToolDispatchFailure::ApprovalInvalid(error));
                        }
                    }
                }
            };
            self.approvals
                .consume(&issued_id, &invocation, principal)
                .map_err(ToolDispatchFailure::ApprovalInvalid)?;
        }

        // Revalidate at the execution boundary, independently from any UI state.
        self.policy
            .authorize(&manifest, principal)
            .map_err(ToolDispatchFailure::PermissionDenied)?;

        if cancellation.is_requested() {
            return Err(ToolDispatchFailure::CancelledBeforeExecution);
        }

        let started = Instant::now();
        let active_workers = Arc::clone(&self.active_workers);
        if active_workers
            .try_update(Ordering::AcqRel, Ordering::Acquire, |active| {
                (active < MAX_ACTIVE_TOOL_WORKERS).then_some(active + 1)
            })
            .is_err()
        {
            self.record_event(
                &manifest,
                principal,
                ToolAuditOutcome::Rejected,
                input_bytes,
                0,
                0,
            )
            .map_err(|_| ToolDispatchFailure::AuditUnavailable)?;
            return Err(ToolDispatchFailure::ConcurrencyLimitReached);
        }
        let worker_guard = ActiveWorkerGuard(active_workers);

        self.record_event(
            &manifest,
            principal,
            ToolAuditOutcome::Started,
            input_bytes,
            0,
            0,
        )
        .map_err(|_| ToolDispatchFailure::AuditUnavailable)?;

        let (sender, receiver) = mpsc::sync_channel(1);
        let executor = Arc::clone(&self.executor);
        let worker_manifest = manifest.clone();
        let worker_invocation = invocation.clone();
        let worker_cancellation = cancellation.clone();
        let worker = thread::Builder::new()
            .name("capri-tool-executor".to_owned())
            .spawn(move || {
                let _worker_guard = worker_guard;
                let result =
                    executor.execute(&worker_manifest, &worker_invocation, &worker_cancellation);
                let _ = sender.send(result);
            });
        if worker.is_err() {
            self.finish_event(
                &manifest,
                principal,
                ToolAuditOutcome::Failed,
                input_bytes,
                0,
                started,
            )?;
            return Err(ToolDispatchFailure::ExecutorUnavailable);
        }

        let output = match receiver
            .recv_timeout(Duration::from_millis(manifest.timeout_ms() as u64))
        {
            Ok(Ok(output)) => output,
            Ok(Err(ToolExecutionFailure::Cancelled)) => {
                self.finish_event(
                    &manifest,
                    principal,
                    ToolAuditOutcome::Cancelled,
                    input_bytes,
                    0,
                    started,
                )?;
                return Err(ToolDispatchFailure::Cancelled);
            }
            Ok(Err(ToolExecutionFailure::Failed)) | Err(mpsc::RecvTimeoutError::Disconnected) => {
                self.finish_event(
                    &manifest,
                    principal,
                    ToolAuditOutcome::Failed,
                    input_bytes,
                    0,
                    started,
                )?;
                return Err(ToolDispatchFailure::ExecutionFailed);
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {
                cancellation.request();
                self.finish_event(
                    &manifest,
                    principal,
                    ToolAuditOutcome::TimedOutOutcomeUnknown,
                    input_bytes,
                    0,
                    started,
                )?;
                return Err(ToolDispatchFailure::TimedOutOutcomeUnknown);
            }
        };

        let Some(output_bytes) = json_size(&output) else {
            self.finish_event(
                &manifest,
                principal,
                ToolAuditOutcome::OutputTooLarge,
                input_bytes,
                0,
                started,
            )?;
            return Err(ToolDispatchFailure::OutputTooLarge);
        };
        if output_bytes > manifest.max_output_bytes() {
            self.finish_event(
                &manifest,
                principal,
                ToolAuditOutcome::OutputTooLarge,
                input_bytes,
                output_bytes,
                started,
            )?;
            return Err(ToolDispatchFailure::OutputTooLarge);
        }
        if let Err(error) = manifest.output_schema().validate(&output, MAX_SCHEMA_DEPTH) {
            self.finish_event(
                &manifest,
                principal,
                ToolAuditOutcome::InvalidOutput,
                input_bytes,
                output_bytes,
                started,
            )?;
            return Err(ToolDispatchFailure::InvalidOutput(error));
        }

        self.finish_event(
            &manifest,
            principal,
            ToolAuditOutcome::Succeeded,
            input_bytes,
            output_bytes,
            started,
        )?;
        Ok(output)
    }

    fn finish_event(
        &self,
        manifest: &ToolManifest,
        principal: ToolPrincipal,
        outcome: ToolAuditOutcome,
        input_bytes: usize,
        output_bytes: usize,
        started: Instant,
    ) -> Result<(), ToolDispatchFailure> {
        self.record_event(
            manifest,
            principal,
            outcome,
            input_bytes,
            output_bytes,
            started.elapsed().as_millis().min(u64::MAX as u128) as u64,
        )
        .map_err(|_| ToolDispatchFailure::AuditFailedAfterExecution)
    }

    fn record_event(
        &self,
        manifest: &ToolManifest,
        principal: ToolPrincipal,
        outcome: ToolAuditOutcome,
        input_bytes: usize,
        output_bytes: usize,
        elapsed_ms: u64,
    ) -> Result<(), ToolAuditFailure> {
        let timestamp_unix_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis()
            .min(i64::MAX as u128) as i64;
        self.audit.record(ToolAuditEvent {
            timestamp_unix_ms,
            tool_id: manifest.id().as_str().to_owned(),
            version: manifest.version(),
            principal,
            risk: manifest.risk(),
            outcome,
            input_bytes,
            output_bytes,
            elapsed_ms,
        })
    }
}

/// Computes compact JSON byte length without serializing or copying payloads.
fn json_size(value: &ToolValue) -> Option<usize> {
    match value {
        ToolValue::Null => Some(4),
        ToolValue::Boolean(true) => Some(4),
        ToolValue::Boolean(false) => Some(5),
        ToolValue::Integer(number) => Some(number.to_string().len()),
        ToolValue::String(text) => json_string_size(text),
        ToolValue::Array(values) => {
            let mut size = 2_usize;
            for (index, value) in values.iter().enumerate() {
                size = size.checked_add(json_size(value)?)?;
                if index > 0 {
                    size = size.checked_add(1)?;
                }
            }
            Some(size)
        }
        ToolValue::Object(values) => {
            let mut size = 2_usize;
            for (index, (key, value)) in values.iter().enumerate() {
                size = size.checked_add(json_string_size(key)?)?;
                size = size.checked_add(1)?;
                size = size.checked_add(json_size(value)?)?;
                if index > 0 {
                    size = size.checked_add(1)?;
                }
            }
            Some(size)
        }
    }
}

fn json_string_size(value: &str) -> Option<usize> {
    let mut size = 2_usize;
    for character in value.chars() {
        let escaped = match character {
            '"' | '\\' | '\u{0008}' | '\u{0009}' | '\u{000a}' | '\u{000c}' | '\u{000d}' => 2,
            value if value <= '\u{001f}' => 6,
            value => value.len_utf8(),
        };
        size = size.checked_add(escaped)?;
    }
    Some(size)
}

#[cfg(test)]
mod tests {
    use super::*;
    use capri_domain::tools::{ToolOrigin, ToolSchema};
    use std::collections::BTreeSet;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::mpsc;
    use std::sync::{Arc, Condvar, Mutex};

    fn manifest(
        risk: ToolRisk,
        permissions: BTreeSet<ToolPermission>,
        input_schema: ToolSchema,
        output_schema: ToolSchema,
        timeout_ms: u32,
        max_output_bytes: usize,
    ) -> ToolManifest {
        ToolManifest::new(
            ToolId::new("sample-tool").unwrap(),
            ToolVersion::new(1, 0, 0),
            "Bounded sample operation",
            ToolOrigin::BuiltIn,
            risk,
            permissions,
            input_schema,
            output_schema,
            timeout_ms,
            16_384,
            max_output_bytes,
            true,
        )
        .unwrap()
    }

    fn invocation(input: ToolValue) -> ToolInvocation {
        ToolInvocation::new(
            ToolId::new("sample-tool").unwrap(),
            ToolVersion::new(1, 0, 0),
            Some("workspace:item-1".to_owned()),
            input,
        )
        .unwrap()
    }

    #[derive(Default)]
    struct RecordingAudit {
        events: Mutex<Vec<ToolAuditEvent>>,
    }

    impl ToolAuditSink for RecordingAudit {
        fn record(&self, event: ToolAuditEvent) -> Result<(), ToolAuditFailure> {
            self.events.lock().unwrap().push(event);
            Ok(())
        }
    }

    struct StaticExecutor {
        output: ToolValue,
        calls: AtomicUsize,
    }

    impl ToolExecutor for StaticExecutor {
        fn execute(
            &self,
            _manifest: &ToolManifest,
            _invocation: &ToolInvocation,
            _cancellation: &ToolCancellation,
        ) -> Result<ToolValue, ToolExecutionFailure> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            Ok(self.output.clone())
        }
    }

    struct SlowExecutor;

    impl ToolExecutor for SlowExecutor {
        fn execute(
            &self,
            _manifest: &ToolManifest,
            _invocation: &ToolInvocation,
            cancellation: &ToolCancellation,
        ) -> Result<ToolValue, ToolExecutionFailure> {
            thread::sleep(Duration::from_millis(100));
            if cancellation.is_requested() {
                Err(ToolExecutionFailure::Cancelled)
            } else {
                Ok(ToolValue::Boolean(true))
            }
        }
    }

    struct GateExecutor {
        started: mpsc::Sender<()>,
        gate: Arc<(Mutex<bool>, Condvar)>,
    }

    impl ToolExecutor for GateExecutor {
        fn execute(
            &self,
            _manifest: &ToolManifest,
            _invocation: &ToolInvocation,
            _cancellation: &ToolCancellation,
        ) -> Result<ToolValue, ToolExecutionFailure> {
            self.started
                .send(())
                .expect("the test must keep the start receiver alive");
            let (released, condition) = &*self.gate;
            let mut released = released.lock().unwrap();
            while !*released {
                released = condition.wait(released).unwrap();
            }
            Ok(ToolValue::Boolean(true))
        }
    }

    struct ApprovePort;

    impl ToolApprovalPort for ApprovePort {
        fn request_approval(
            &self,
            _request: &ToolApprovalRequest,
        ) -> Result<ToolApprovalDecision, ToolApprovalFailure> {
            Ok(ToolApprovalDecision::Approved {
                approval_id: ToolApprovalId::new("approval-0000000001").unwrap(),
                valid_for: Duration::from_secs(30),
            })
        }
    }

    struct CancellationAwareApprovalPort {
        started: mpsc::Sender<()>,
    }

    impl ToolApprovalPort for CancellationAwareApprovalPort {
        fn request_approval(
            &self,
            _request: &ToolApprovalRequest,
        ) -> Result<ToolApprovalDecision, ToolApprovalFailure> {
            Err(ToolApprovalFailure::Unavailable)
        }

        fn request_approval_with_cancellation(
            &self,
            _request: &ToolApprovalRequest,
            cancellation: &ToolCancellation,
        ) -> Result<ToolApprovalDecision, ToolApprovalFailure> {
            self.started
                .send(())
                .expect("the test must keep the approval start receiver alive");
            while !cancellation.is_requested() {
                thread::sleep(Duration::from_millis(5));
            }
            Err(ToolApprovalFailure::Cancelled)
        }
    }

    #[test]
    fn registry_is_deterministic_and_rejects_duplicate_ids() {
        let definition = manifest(
            ToolRisk::ReadOnly,
            BTreeSet::from([ToolPermission::ReadWorkspace]),
            ToolSchema::String { max_length: 128 },
            ToolSchema::Boolean,
            1_000,
            128,
        );
        let mut registry = ToolRegistry::new();
        registry.register(definition.clone()).unwrap();
        assert_eq!(registry.len(), 1);
        assert_eq!(
            registry.register(definition),
            Err(ToolRegistryFailure::DuplicateTool)
        );
    }

    #[test]
    fn unknown_or_invalid_input_is_rejected_before_execution() {
        let mut registry = ToolRegistry::new();
        registry
            .register(manifest(
                ToolRisk::ReadOnly,
                BTreeSet::from([ToolPermission::ReadWorkspace]),
                ToolSchema::String { max_length: 16 },
                ToolSchema::Boolean,
                1_000,
                128,
            ))
            .unwrap();
        let policy = ToolPolicyEngine::new();
        policy
            .grant(ToolPrincipal::Model, ToolPermission::ReadWorkspace)
            .unwrap();
        let executor = Arc::new(StaticExecutor {
            output: ToolValue::Boolean(true),
            calls: AtomicUsize::new(0),
        });
        let dispatcher = ToolDispatcher::new(
            registry,
            policy,
            ToolApprovalLedger::new(),
            executor.clone(),
            Arc::new(RecordingAudit::default()),
        );
        let invalid = invocation(ToolValue::Boolean(false));
        assert!(matches!(
            dispatcher.dispatch(invalid, None, &ToolCancellation::new()),
            Err(ToolDispatchFailure::InvalidInput(
                ToolSchemaFailure::TypeMismatch
            ))
        ));
        assert_eq!(executor.calls.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn policy_is_deny_by_default_and_requires_explicit_permissions() {
        let definition = manifest(
            ToolRisk::ReadOnly,
            BTreeSet::from([ToolPermission::ReadWorkspace]),
            ToolSchema::String { max_length: 32 },
            ToolSchema::Boolean,
            1_000,
            128,
        );
        let policy = ToolPolicyEngine::new();
        assert_eq!(
            policy.authorize(&definition, ToolPrincipal::Model),
            Err(ToolPolicyFailure::NoPermissionsGranted)
        );
        policy
            .grant(ToolPrincipal::Model, ToolPermission::ReadWorkspace)
            .unwrap();
        assert!(policy.authorize(&definition, ToolPrincipal::Model).is_ok());
        policy
            .revoke(ToolPrincipal::Model, ToolPermission::ReadWorkspace)
            .unwrap();
        assert!(policy.authorize(&definition, ToolPrincipal::Model).is_err());
    }

    #[test]
    fn sensitive_approval_is_bound_to_exact_invocation_and_is_single_use() {
        let ledger = ToolApprovalLedger::new();
        let mut registry = ToolRegistry::new();
        registry
            .register(manifest(
                ToolRisk::Sensitive,
                BTreeSet::from([ToolPermission::WriteWorkspace]),
                ToolSchema::String { max_length: 32 },
                ToolSchema::Boolean,
                1_000,
                128,
            ))
            .unwrap();
        let policy = ToolPolicyEngine::new();
        policy
            .grant(ToolPrincipal::Model, ToolPermission::WriteWorkspace)
            .unwrap();
        let service = ToolApprovalService::new(Arc::new(ApprovePort), ledger.clone());
        let approved_invocation = invocation(ToolValue::String("approved-content".to_owned()));
        let approval = service
            .request(
                &registry,
                &policy,
                ToolPrincipal::Model,
                &approved_invocation,
            )
            .unwrap();
        assert!(
            ledger
                .consume(&approval, &approved_invocation, ToolPrincipal::Model)
                .is_ok()
        );
        assert_eq!(
            ledger.consume(&approval, &approved_invocation, ToolPrincipal::Model),
            Err(ToolApprovalFailure::Missing)
        );
    }

    #[test]
    fn sensitive_dispatch_fails_closed_without_an_approval_port() {
        let mut registry = ToolRegistry::new();
        registry
            .register(manifest(
                ToolRisk::Sensitive,
                BTreeSet::from([ToolPermission::WriteWorkspace]),
                ToolSchema::String { max_length: 32 },
                ToolSchema::Boolean,
                1_000,
                128,
            ))
            .unwrap();
        let policy = ToolPolicyEngine::new();
        policy
            .grant(ToolPrincipal::Model, ToolPermission::WriteWorkspace)
            .unwrap();
        let executor = Arc::new(StaticExecutor {
            output: ToolValue::Boolean(true),
            calls: AtomicUsize::new(0),
        });
        let dispatcher = ToolDispatcher::new(
            registry,
            policy,
            ToolApprovalLedger::new(),
            executor.clone(),
            Arc::new(RecordingAudit::default()),
        );

        assert_eq!(
            dispatcher.dispatch(
                invocation(ToolValue::String("unapproved-content".to_owned())),
                None,
                &ToolCancellation::new(),
            ),
            Err(ToolDispatchFailure::ApprovalRequired)
        );
        assert_eq!(executor.calls.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn sensitive_dispatch_requires_and_uses_the_configured_human_approval_port() {
        let mut registry = ToolRegistry::new();
        registry
            .register(manifest(
                ToolRisk::Sensitive,
                BTreeSet::from([ToolPermission::WriteWorkspace]),
                ToolSchema::String { max_length: 32 },
                ToolSchema::Boolean,
                1_000,
                128,
            ))
            .unwrap();
        let policy = ToolPolicyEngine::new();
        policy
            .grant(ToolPrincipal::Model, ToolPermission::WriteWorkspace)
            .unwrap();
        let executor = Arc::new(StaticExecutor {
            output: ToolValue::Boolean(true),
            calls: AtomicUsize::new(0),
        });
        let dispatcher = ToolDispatcher::new(
            registry,
            policy,
            ToolApprovalLedger::new(),
            executor.clone(),
            Arc::new(RecordingAudit::default()),
        )
        .with_approval_port(Arc::new(ApprovePort));

        let result = dispatcher.dispatch(
            invocation(ToolValue::String("approved-content".to_owned())),
            None,
            &ToolCancellation::new(),
        );

        assert_eq!(result, Ok(ToolValue::Boolean(true)));
        assert_eq!(executor.calls.load(Ordering::SeqCst), 1);
    }

    struct DenyPort;

    impl ToolApprovalPort for DenyPort {
        fn request_approval(
            &self,
            _request: &ToolApprovalRequest,
        ) -> Result<ToolApprovalDecision, ToolApprovalFailure> {
            Ok(ToolApprovalDecision::Denied)
        }
    }

    #[test]
    fn cancelling_a_pending_approval_aborts_dispatch_without_grant_or_execution() {
        let mut registry = ToolRegistry::new();
        registry
            .register(manifest(
                ToolRisk::Sensitive,
                BTreeSet::from([ToolPermission::WriteWorkspace]),
                ToolSchema::String { max_length: 32 },
                ToolSchema::Boolean,
                1_000,
                128,
            ))
            .unwrap();
        let policy = ToolPolicyEngine::new();
        policy
            .grant(ToolPrincipal::Agent, ToolPermission::WriteWorkspace)
            .unwrap();
        let executor = Arc::new(StaticExecutor {
            output: ToolValue::Boolean(true),
            calls: AtomicUsize::new(0),
        });
        let (started_tx, started_rx) = mpsc::channel();
        let dispatcher = Arc::new(
            ToolDispatcher::new(
                registry,
                policy,
                ToolApprovalLedger::new(),
                executor.clone(),
                Arc::new(RecordingAudit::default()),
            )
            .with_approval_port(Arc::new(CancellationAwareApprovalPort {
                started: started_tx,
            })),
        );
        let cancellation = ToolCancellation::new();
        let worker_dispatcher = Arc::clone(&dispatcher);
        let worker_cancellation = cancellation.clone();
        let operation = invocation(ToolValue::String("pending-cancel-test".to_owned()));
        let worker = thread::spawn(move || {
            worker_dispatcher.dispatch_for_agent(operation, None, &worker_cancellation)
        });

        started_rx
            .recv_timeout(Duration::from_secs(1))
            .expect("approval request should start");
        cancellation.request();

        assert_eq!(
            worker.join().unwrap(),
            Err(ToolDispatchFailure::CancelledBeforeExecution)
        );
        assert_eq!(executor.calls.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn sensitive_dispatch_never_executes_when_human_approval_is_denied() {
        let mut registry = ToolRegistry::new();
        registry
            .register(manifest(
                ToolRisk::Sensitive,
                BTreeSet::from([ToolPermission::WriteWorkspace]),
                ToolSchema::String { max_length: 32 },
                ToolSchema::Boolean,
                1_000,
                128,
            ))
            .unwrap();
        let policy = ToolPolicyEngine::new();
        policy
            .grant(ToolPrincipal::Model, ToolPermission::WriteWorkspace)
            .unwrap();
        let executor = Arc::new(StaticExecutor {
            output: ToolValue::Boolean(true),
            calls: AtomicUsize::new(0),
        });
        let dispatcher = ToolDispatcher::new(
            registry,
            policy,
            ToolApprovalLedger::new(),
            executor.clone(),
            Arc::new(RecordingAudit::default()),
        )
        .with_approval_port(Arc::new(DenyPort));

        assert_eq!(
            dispatcher.dispatch(
                invocation(ToolValue::String("denied-content".to_owned())),
                None,
                &ToolCancellation::new(),
            ),
            Err(ToolDispatchFailure::ApprovalInvalid(
                ToolApprovalFailure::Denied
            ))
        );
        assert_eq!(executor.calls.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn dispatcher_revalidates_policy_and_audits_without_payloads() {
        let mut registry = ToolRegistry::new();
        registry
            .register(manifest(
                ToolRisk::ReadOnly,
                BTreeSet::from([ToolPermission::ReadWorkspace]),
                ToolSchema::String { max_length: 64 },
                ToolSchema::Boolean,
                1_000,
                128,
            ))
            .unwrap();
        let policy = ToolPolicyEngine::new();
        policy
            .grant(ToolPrincipal::Model, ToolPermission::ReadWorkspace)
            .unwrap();
        let audit = Arc::new(RecordingAudit::default());
        let dispatcher = ToolDispatcher::new(
            registry,
            policy,
            ToolApprovalLedger::new(),
            Arc::new(StaticExecutor {
                output: ToolValue::Boolean(true),
                calls: AtomicUsize::new(0),
            }),
            audit.clone(),
        );
        let result = dispatcher
            .dispatch(
                invocation(ToolValue::String("sensitive-marker".to_owned())),
                None,
                &ToolCancellation::new(),
            )
            .unwrap();
        assert_eq!(result, ToolValue::Boolean(true));
        let events = audit.events.lock().unwrap();
        assert_eq!(events.len(), 2);
        assert_eq!(events[0].outcome, ToolAuditOutcome::Started);
        assert_eq!(events[1].outcome, ToolAuditOutcome::Succeeded);
        let rendered = format!("{:?}", events.as_slice());
        assert!(!rendered.contains("sensitive-marker"));
        assert!(!rendered.contains("workspace:item-1"));
    }

    #[test]
    fn timeout_reports_unknown_outcome_and_signals_cancellation() {
        let mut registry = ToolRegistry::new();
        registry
            .register(manifest(
                ToolRisk::ReadOnly,
                BTreeSet::from([ToolPermission::ReadWorkspace]),
                ToolSchema::String { max_length: 64 },
                ToolSchema::Boolean,
                10,
                128,
            ))
            .unwrap();
        let policy = ToolPolicyEngine::new();
        policy
            .grant(ToolPrincipal::Model, ToolPermission::ReadWorkspace)
            .unwrap();
        let audit = Arc::new(RecordingAudit::default());
        let dispatcher = ToolDispatcher::new(
            registry,
            policy,
            ToolApprovalLedger::new(),
            Arc::new(SlowExecutor),
            audit.clone(),
        );
        let cancellation = ToolCancellation::new();
        assert_eq!(
            dispatcher.dispatch(
                invocation(ToolValue::String("read".to_owned())),
                None,
                &cancellation,
            ),
            Err(ToolDispatchFailure::TimedOutOutcomeUnknown)
        );
        assert!(cancellation.is_requested());
        assert_eq!(
            audit.events.lock().unwrap().last().unwrap().outcome,
            ToolAuditOutcome::TimedOutOutcomeUnknown
        );
    }

    #[test]
    fn dispatcher_enforces_four_active_workers_and_audits_rejection() {
        let mut registry = ToolRegistry::new();
        registry
            .register(manifest(
                ToolRisk::ReadOnly,
                BTreeSet::from([ToolPermission::ReadWorkspace]),
                ToolSchema::String { max_length: 64 },
                ToolSchema::Boolean,
                10_000,
                128,
            ))
            .unwrap();
        let policy = ToolPolicyEngine::new();
        policy
            .grant(ToolPrincipal::Model, ToolPermission::ReadWorkspace)
            .unwrap();

        let (started_tx, started_rx) = mpsc::channel();
        let gate = Arc::new((Mutex::new(false), Condvar::new()));
        let audit = Arc::new(RecordingAudit::default());
        let dispatcher = Arc::new(ToolDispatcher::new(
            registry,
            policy,
            ToolApprovalLedger::new(),
            Arc::new(GateExecutor {
                started: started_tx,
                gate: Arc::clone(&gate),
            }),
            audit.clone(),
        ));

        let mut workers = Vec::with_capacity(MAX_ACTIVE_TOOL_WORKERS);
        for _ in 0..MAX_ACTIVE_TOOL_WORKERS {
            let dispatcher = Arc::clone(&dispatcher);
            workers.push(thread::spawn(move || {
                dispatcher.dispatch(
                    invocation(ToolValue::String("read".to_owned())),
                    None,
                    &ToolCancellation::new(),
                )
            }));
        }

        for _ in 0..MAX_ACTIVE_TOOL_WORKERS {
            started_rx
                .recv_timeout(Duration::from_secs(10))
                .expect("all four worker slots should become active");
        }

        assert_eq!(
            dispatcher.dispatch(
                invocation(ToolValue::String("read".to_owned())),
                None,
                &ToolCancellation::new(),
            ),
            Err(ToolDispatchFailure::ConcurrencyLimitReached)
        );

        {
            let (released, condition) = &*gate;
            *released.lock().unwrap() = true;
            condition.notify_all();
        }

        for worker in workers {
            assert_eq!(worker.join().unwrap(), Ok(ToolValue::Boolean(true)));
        }

        let events = audit.events.lock().unwrap();
        assert_eq!(
            events
                .iter()
                .filter(|event| event.outcome == ToolAuditOutcome::Started)
                .count(),
            MAX_ACTIVE_TOOL_WORKERS
        );
        assert_eq!(
            events
                .iter()
                .filter(|event| event.outcome == ToolAuditOutcome::Rejected)
                .count(),
            1
        );
        assert_eq!(
            events
                .iter()
                .filter(|event| event.outcome == ToolAuditOutcome::Succeeded)
                .count(),
            MAX_ACTIVE_TOOL_WORKERS
        );
    }

    #[test]
    fn excessive_output_is_blocked_and_recorded() {
        let mut registry = ToolRegistry::new();
        registry
            .register(manifest(
                ToolRisk::ReadOnly,
                BTreeSet::from([ToolPermission::ReadWorkspace]),
                ToolSchema::String { max_length: 64 },
                ToolSchema::String { max_length: 512 },
                1_000,
                4,
            ))
            .unwrap();
        let policy = ToolPolicyEngine::new();
        policy
            .grant(ToolPrincipal::Model, ToolPermission::ReadWorkspace)
            .unwrap();
        let audit = Arc::new(RecordingAudit::default());
        let dispatcher = ToolDispatcher::new(
            registry,
            policy,
            ToolApprovalLedger::new(),
            Arc::new(StaticExecutor {
                output: ToolValue::String("too much output".to_owned()),
                calls: AtomicUsize::new(0),
            }),
            audit.clone(),
        );
        assert_eq!(
            dispatcher.dispatch(
                invocation(ToolValue::String("read".to_owned())),
                None,
                &ToolCancellation::new(),
            ),
            Err(ToolDispatchFailure::OutputTooLarge)
        );
        assert_eq!(
            audit.events.lock().unwrap().last().unwrap().outcome,
            ToolAuditOutcome::OutputTooLarge
        );
    }

    #[test]
    fn unknown_tool_is_rejected_before_execution() {
        let registry = ToolRegistry::new();
        let executor = Arc::new(StaticExecutor {
            output: ToolValue::Boolean(true),
            calls: AtomicUsize::new(0),
        });
        let dispatcher = ToolDispatcher::new(
            registry,
            ToolPolicyEngine::new(),
            ToolApprovalLedger::new(),
            executor.clone(),
            Arc::new(RecordingAudit::default()),
        );
        let unknown = ToolInvocation::new(
            ToolId::new("unknown-tool").unwrap(),
            ToolVersion::new(1, 0, 0),
            None,
            ToolValue::String("read".to_owned()),
        )
        .unwrap();
        assert_eq!(
            dispatcher.dispatch(unknown, None, &ToolCancellation::new(),),
            Err(ToolDispatchFailure::UnknownTool)
        );
        assert_eq!(executor.calls.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn agent_dispatch_grants_do_not_expand_model_principal_permissions() {
        let mut registry = ToolRegistry::new();
        registry
            .register(manifest(
                ToolRisk::ReadOnly,
                BTreeSet::from([ToolPermission::ReadWorkspace]),
                ToolSchema::String { max_length: 16 },
                ToolSchema::Boolean,
                1_000,
                128,
            ))
            .unwrap();
        let policy = ToolPolicyEngine::new();
        policy
            .grant(ToolPrincipal::Agent, ToolPermission::ReadWorkspace)
            .unwrap();
        let executor = Arc::new(StaticExecutor {
            output: ToolValue::Boolean(true),
            calls: AtomicUsize::new(0),
        });
        let dispatcher = ToolDispatcher::new(
            registry,
            policy,
            ToolApprovalLedger::new(),
            executor.clone(),
            Arc::new(RecordingAudit::default()),
        );
        let operation = invocation(ToolValue::String("bounded".to_owned()));

        assert_eq!(
            dispatcher.dispatch(operation.clone(), None, &ToolCancellation::new(),),
            Err(ToolDispatchFailure::PermissionDenied(
                ToolPolicyFailure::NoPermissionsGranted
            ))
        );
        assert_eq!(
            dispatcher.dispatch_for_agent(operation, None, &ToolCancellation::new(),),
            Ok(ToolValue::Boolean(true))
        );
        assert_eq!(executor.calls.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn approval_is_bound_to_exact_input_and_mismatch_burns_the_grant() {
        let ledger = ToolApprovalLedger::new();
        let approved = invocation(ToolValue::String("approved".to_owned()));
        let changed = invocation(ToolValue::String("changed".to_owned()));
        let approval_id = ToolApprovalId::new("approval-0000000002").unwrap();
        ledger
            .issue(
                approval_id.clone(),
                approved.clone(),
                ToolPrincipal::Human,
                Duration::from_secs(30),
            )
            .unwrap();
        assert_eq!(
            ledger.consume(&approval_id, &changed, ToolPrincipal::Human),
            Err(ToolApprovalFailure::OperationMismatch)
        );
        assert_eq!(
            ledger.consume(&approval_id, &approved, ToolPrincipal::Human),
            Err(ToolApprovalFailure::Missing)
        );
    }

    #[test]
    fn backend_policy_revocation_blocks_an_already_approved_operation() {
        let mut registry = ToolRegistry::new();
        registry
            .register(manifest(
                ToolRisk::Sensitive,
                BTreeSet::from([ToolPermission::WriteWorkspace]),
                ToolSchema::String { max_length: 64 },
                ToolSchema::Boolean,
                1_000,
                128,
            ))
            .unwrap();
        let policy = ToolPolicyEngine::new();
        policy
            .grant(ToolPrincipal::Model, ToolPermission::WriteWorkspace)
            .unwrap();
        let ledger = ToolApprovalLedger::new();
        let approval_service = ToolApprovalService::new(Arc::new(ApprovePort), ledger.clone());
        let operation = invocation(ToolValue::String("change".to_owned()));
        let approval_id = approval_service
            .request(&registry, &policy, ToolPrincipal::Model, &operation)
            .unwrap();
        policy
            .revoke(ToolPrincipal::Model, ToolPermission::WriteWorkspace)
            .unwrap();

        let executor = Arc::new(StaticExecutor {
            output: ToolValue::Boolean(true),
            calls: AtomicUsize::new(0),
        });
        let dispatcher = ToolDispatcher::new(
            registry,
            policy,
            ledger,
            executor.clone(),
            Arc::new(RecordingAudit::default()),
        );
        assert_eq!(
            dispatcher.dispatch(operation, Some(&approval_id), &ToolCancellation::new(),),
            Err(ToolDispatchFailure::PermissionDenied(
                ToolPolicyFailure::PermissionNotGranted(ToolPermission::WriteWorkspace)
            ))
        );
        assert_eq!(executor.calls.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn invalid_output_schema_is_blocked_and_audited() {
        let mut registry = ToolRegistry::new();
        registry
            .register(manifest(
                ToolRisk::ReadOnly,
                BTreeSet::from([ToolPermission::ReadWorkspace]),
                ToolSchema::String { max_length: 64 },
                ToolSchema::Boolean,
                1_000,
                128,
            ))
            .unwrap();
        let policy = ToolPolicyEngine::new();
        policy
            .grant(ToolPrincipal::Model, ToolPermission::ReadWorkspace)
            .unwrap();
        let audit = Arc::new(RecordingAudit::default());
        let dispatcher = ToolDispatcher::new(
            registry,
            policy,
            ToolApprovalLedger::new(),
            Arc::new(StaticExecutor {
                output: ToolValue::String("wrong-type".to_owned()),
                calls: AtomicUsize::new(0),
            }),
            audit.clone(),
        );
        assert_eq!(
            dispatcher.dispatch(
                invocation(ToolValue::String("read".to_owned())),
                None,
                &ToolCancellation::new(),
            ),
            Err(ToolDispatchFailure::InvalidOutput(
                ToolSchemaFailure::TypeMismatch
            ))
        );
        assert_eq!(
            audit.events.lock().unwrap().last().unwrap().outcome,
            ToolAuditOutcome::InvalidOutput
        );
    }

    #[test]
    fn json_size_counts_escaped_strings_and_utf8_bytes() {
        assert_eq!(json_string_size("a\né"), Some(7));
        assert_eq!(json_size(&ToolValue::Boolean(false)), Some(5));
    }
}
