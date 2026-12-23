use capri_application::skills::{
    SkillCatalogStore, SkillService, SkillServiceFailure, SkillStatus,
};
use capri_application::tools::{
    ToolApprovalLedger, ToolAuditEvent, ToolAuditFailure, ToolAuditSink, ToolCancellation,
    ToolDispatcher, ToolExecutionFailure, ToolExecutor, ToolPolicyEngine, ToolRegistry,
};
use capri_domain::skills::SkillPackage;
use capri_domain::tools::{
    ToolId, ToolManifest, ToolOrigin, ToolPermission, ToolRisk, ToolSchema, ToolValue, ToolVersion,
};
use capri_infrastructure::skill_package_directory_reader::FileSystemSkillPackageDirectoryReader;
use capri_infrastructure::sqlite_skill_catalog_store::SqliteSkillCatalogStore;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

struct CountingExecutor(Arc<AtomicUsize>);

impl ToolExecutor for CountingExecutor {
    fn execute(
        &self,
        _manifest: &ToolManifest,
        _invocation: &capri_application::tools::ToolInvocation,
        _cancellation: &ToolCancellation,
    ) -> Result<ToolValue, ToolExecutionFailure> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Ok(ToolValue::Boolean(true))
    }
}

struct NoopAudit;

impl ToolAuditSink for NoopAudit {
    fn record(&self, _event: ToolAuditEvent) -> Result<(), ToolAuditFailure> {
        Ok(())
    }
}

fn dispatcher(executions: Arc<AtomicUsize>) -> Arc<ToolDispatcher> {
    let manifest = ToolManifest::new(
        ToolId::new("text-metrics").expect("tool ID should be valid"),
        ToolVersion::new(1, 0, 0),
        "Read-only test capability",
        ToolOrigin::BuiltIn,
        ToolRisk::ReadOnly,
        BTreeSet::from([ToolPermission::ReadConversation]),
        ToolSchema::Null,
        ToolSchema::Boolean,
        5_000,
        128,
        128,
        true,
    )
    .expect("tool manifest should be valid");
    let mut registry = ToolRegistry::new();
    registry
        .register(manifest)
        .expect("tool should be registered once");

    Arc::new(ToolDispatcher::new(
        registry,
        ToolPolicyEngine::new(),
        ToolApprovalLedger::new(),
        Arc::new(CountingExecutor(executions)),
        Arc::new(NoopAudit),
    ))
}

fn temporary_root() -> std::path::PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock should be after Unix epoch")
        .as_nanos();
    std::env::temp_dir().join(format!(
        "capri-skill-import-e2e-{}-{nonce}",
        std::process::id()
    ))
}

#[test]
fn selected_directory_import_persists_to_sqlite_and_reopens_inactive() {
    let root = temporary_root();
    let package_directory = root.join("package");
    let database_path = root.join("skill-catalog.sqlite3");
    std::fs::create_dir_all(&package_directory)
        .expect("temporary package directory should be created");

    let package_files = BTreeMap::from([(
        "SKILL.md".to_owned(),
        "# Directory Import\nDeclarative content only.".to_owned(),
    )]);
    let content_hash = SkillPackage::compute_content_hash(&package_files);
    let manifest_json = format!(
        r#"{{"schema_version":1,"id":"directory-import","version":"1.0.0","name":"Directory Import","description":"A local declarative import fixture.","author":"Capri integration test","license":"MIT","origin":"local","sha256":"{}","capabilities":[{{"tool_id":"text-metrics","tool_version":"1.0.0"}}],"dependencies":[]}}"#,
        content_hash
    );
    std::fs::write(package_directory.join("manifest.json"), manifest_json)
        .expect("manifest should be written");
    std::fs::write(
        package_directory.join("SKILL.md"),
        &package_files["SKILL.md"],
    )
    .expect("Skill document should be written");

    let executions = Arc::new(AtomicUsize::new(0));
    let store = Arc::new(
        SqliteSkillCatalogStore::open(&database_path)
            .expect("SQLite catalog should initialize"),
    );
    let service = SkillService::new(dispatcher(executions.clone()))
        .with_catalog_store(store.clone())
        .expect("empty persistent catalog should load")
        .with_package_directory_reader(Arc::new(FileSystemSkillPackageDirectoryReader));

    let imported = service
        .import_from_directory(&package_directory)
        .expect("selected directory should pass the filesystem and Domain validators");
    assert_eq!(imported.status, SkillStatus::ImportedInactive);
    assert_eq!(imported.review.skill_id, "directory-import");
    assert_eq!(store.load_packages().unwrap().len(), 1);
    assert_eq!(executions.load(Ordering::SeqCst), 0);

    drop(service);
    drop(store);

    let reopened_store = Arc::new(
        SqliteSkillCatalogStore::open(&database_path)
            .expect("SQLite catalog should reopen after service restart"),
    );
    let restarted = SkillService::new(dispatcher(executions.clone()))
        .with_catalog_store(reopened_store)
        .expect("stored package should be revalidated on startup")
        .with_package_directory_reader(Arc::new(FileSystemSkillPackageDirectoryReader));
    let restored = restarted
        .inspect_version("directory-import", "1.0.0")
        .expect("persisted package should be present after restart");
    assert_eq!(restored.status, SkillStatus::ImportedInactive);
    assert_eq!(
        restarted.activate_version("directory-import", "1.0.0"),
        Err(SkillServiceFailure::ApprovalUnavailable),
        "restart must not restore an approval or activation grant"
    );
    assert_eq!(executions.load(Ordering::SeqCst), 0);

    drop(restarted);
    std::fs::remove_dir_all(&root).expect("temporary integration files should be removed");
}
