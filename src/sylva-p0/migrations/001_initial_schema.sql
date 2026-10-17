-- Sylva P0 — Schema inicial
-- Migração 001: estrutura base do simulador

CREATE TABLE worlds (
    world_id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    schema_version INTEGER NOT NULL,
    seed INTEGER NOT NULL,
    current_tick INTEGER NOT NULL DEFAULT 0,
    state TEXT NOT NULL CHECK (state IN ('CREATED', 'RUNNING', 'PAUSED', 'COMPLETED', 'FAILED')),
    config_json TEXT NOT NULL,
    config_digest TEXT NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE regions (
    region_id TEXT PRIMARY KEY,
    world_id TEXT NOT NULL REFERENCES worlds(world_id),
    name TEXT NOT NULL,
    region_type TEXT NOT NULL,
    succession_state TEXT NOT NULL CHECK (succession_state IN ('BARE', 'COLONIZING', 'PIONEER', 'DEVELOPING', 'MATURE', 'STRESSED', 'DEGRADED', 'RECOVERING')),
    maturity_micro INTEGER NOT NULL DEFAULT 0,
    policy_version INTEGER NOT NULL,
    version INTEGER NOT NULL DEFAULT 1,
    UNIQUE (world_id, name)
);

CREATE TABLE soil_profiles (
    soil_id TEXT PRIMARY KEY,
    world_id TEXT NOT NULL REFERENCES worlds(world_id),
    soil_type TEXT NOT NULL CHECK (soil_type IN ('RICH', 'INTERMEDIATE', 'SHALLOW', 'DEGRADED', 'TOXIC')),
    compute_capacity INTEGER NOT NULL CHECK (compute_capacity >= 0),
    memory_capacity INTEGER NOT NULL CHECK (memory_capacity >= 0),
    energy_capacity INTEGER NOT NULL CHECK (energy_capacity >= 0),
    bandwidth_capacity INTEGER NOT NULL CHECK (bandwidth_capacity >= 0),
    reliability_micro INTEGER NOT NULL CHECK (reliability_micro BETWEEN 0 AND 1000000),
    attributes_json TEXT NOT NULL DEFAULT '{}'
);

CREATE TABLE locations (
    location_id TEXT PRIMARY KEY,
    world_id TEXT NOT NULL REFERENCES worlds(world_id),
    region_id TEXT NOT NULL REFERENCES regions(region_id),
    soil_id TEXT NOT NULL REFERENCES soil_profiles(soil_id),
    name TEXT NOT NULL,
    elevation INTEGER NOT NULL DEFAULT 0,
    pressure_micro INTEGER NOT NULL DEFAULT 0,
    status TEXT NOT NULL CHECK (status IN ('ACTIVE', 'STRESSED', 'ISOLATED', 'FAILED')),
    version INTEGER NOT NULL DEFAULT 1,
    UNIQUE (world_id, name)
);

CREATE TABLE links (
    link_id TEXT PRIMARY KEY,
    world_id TEXT NOT NULL REFERENCES worlds(world_id),
    source_location_id TEXT NOT NULL REFERENCES locations(location_id),
    target_location_id TEXT NOT NULL REFERENCES locations(location_id),
    latency_ticks INTEGER NOT NULL CHECK (latency_ticks >= 0),
    capacity INTEGER NOT NULL CHECK (capacity >= 0),
    reliability_micro INTEGER NOT NULL CHECK (reliability_micro BETWEEN 0 AND 1000000),
    trust_cost_micro INTEGER NOT NULL DEFAULT 0,
    semantic_cost_micro INTEGER NOT NULL DEFAULT 0,
    status TEXT NOT NULL CHECK (status IN ('ACTIVE', 'DEGRADED', 'PARTITIONED', 'FAILED')),
    bidirectional INTEGER NOT NULL CHECK (bidirectional IN (0, 1)),
    version INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE species_definitions (
    species_id TEXT PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    species_type TEXT NOT NULL CHECK (species_type IN ('PRODUCER', 'CONSUMER', 'DECOMPOSER', 'MUTUALIST', 'DEFENDER', 'PIONEER')),
    implementation TEXT NOT NULL,
    config_json TEXT NOT NULL,
    config_digest TEXT NOT NULL,
    version INTEGER NOT NULL,
    enabled INTEGER NOT NULL CHECK (enabled IN (0, 1))
);

CREATE TABLE lineages (
    lineage_id TEXT PRIMARY KEY,
    parent_lineage_id TEXT REFERENCES lineages(lineage_id),
    species_id TEXT NOT NULL REFERENCES species_definitions(species_id),
    generation INTEGER NOT NULL CHECK (generation >= 0),
    genome_json TEXT NOT NULL,
    genome_digest TEXT NOT NULL,
    created_tick INTEGER NOT NULL,
    retired_tick INTEGER
);

CREATE TABLE ecoids (
    ecoid_id TEXT PRIMARY KEY,
    world_id TEXT NOT NULL REFERENCES worlds(world_id),
    species_id TEXT NOT NULL REFERENCES species_definitions(species_id),
    lineage_id TEXT NOT NULL REFERENCES lineages(lineage_id),
    region_id TEXT NOT NULL REFERENCES regions(region_id),
    location_id TEXT NOT NULL REFERENCES locations(location_id),
    generation INTEGER NOT NULL CHECK (generation >= 0),
    lifecycle_state TEXT NOT NULL CHECK (lifecycle_state IN ('SEED', 'GERMINATING', 'ACTIVE', 'STRESSED', 'DORMANT', 'DEGRADED', 'QUARANTINED', 'DECOMPOSING', 'DEAD')),
    health_micro INTEGER NOT NULL CHECK (health_micro BETWEEN 0 AND 1000000),
    reputation_micro INTEGER NOT NULL CHECK (reputation_micro BETWEEN 0 AND 1000000),
    policy_version INTEGER NOT NULL,
    event_clock INTEGER NOT NULL DEFAULT 0,
    born_tick INTEGER NOT NULL,
    died_tick INTEGER,
    version INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE capabilities (
    capability_id TEXT PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    capability_type TEXT NOT NULL,
    critical INTEGER NOT NULL CHECK (critical IN (0, 1)),
    schema_json TEXT NOT NULL DEFAULT '{}'
);

CREATE TABLE ecoid_capabilities (
    ecoid_id TEXT NOT NULL REFERENCES ecoids(ecoid_id),
    capability_id TEXT NOT NULL REFERENCES capabilities(capability_id),
    quality_micro INTEGER NOT NULL CHECK (quality_micro BETWEEN 0 AND 1000000),
    capacity INTEGER NOT NULL CHECK (capacity >= 0),
    state TEXT NOT NULL CHECK (state IN ('AVAILABLE', 'BUSY', 'DEGRADED', 'DISABLED')),
    PRIMARY KEY (ecoid_id, capability_id)
);

CREATE TABLE resource_accounts (
    account_id TEXT PRIMARY KEY,
    world_id TEXT NOT NULL REFERENCES worlds(world_id),
    owner_type TEXT NOT NULL CHECK (owner_type IN ('WORLD', 'REGION', 'LOCATION', 'ECOID', 'TASK', 'RESERVE')),
    owner_id TEXT NOT NULL,
    resource_type TEXT NOT NULL CHECK (resource_type IN ('ENERGY', 'COMPUTE', 'MEMORY', 'BANDWIDTH', 'KNOWLEDGE')),
    available INTEGER NOT NULL CHECK (available >= 0),
    reserved INTEGER NOT NULL CHECK (reserved >= 0),
    allocated INTEGER NOT NULL CHECK (allocated >= 0),
    waste INTEGER NOT NULL CHECK (waste >= 0),
    capacity INTEGER NOT NULL CHECK (capacity >= 0),
    version INTEGER NOT NULL DEFAULT 1,
    UNIQUE (world_id, owner_type, owner_id, resource_type),
    CHECK (available + reserved + allocated + waste <= capacity)
);

CREATE TABLE resource_transactions (
    transaction_id TEXT PRIMARY KEY,
    world_id TEXT NOT NULL REFERENCES worlds(world_id),
    tick INTEGER NOT NULL,
    resource_type TEXT NOT NULL,
    source_account_id TEXT REFERENCES resource_accounts(account_id),
    target_account_id TEXT REFERENCES resource_accounts(account_id),
    amount INTEGER NOT NULL CHECK (amount > 0),
    reason TEXT NOT NULL,
    proposal_id TEXT,
    effect_id TEXT,
    state TEXT NOT NULL CHECK (state IN ('RESERVED', 'COMMITTED', 'REVERSED', 'REJECTED')),
    created_at TEXT NOT NULL
);

CREATE TABLE leaves (
    leaf_id TEXT PRIMARY KEY,
    world_id TEXT NOT NULL REFERENCES worlds(world_id),
    owner_ecoid_id TEXT NOT NULL REFERENCES ecoids(ecoid_id),
    task_id TEXT,
    leaf_type TEXT NOT NULL,
    state TEXT NOT NULL CHECK (state IN ('BUD', 'ACTIVE', 'STRESSED', 'SHEDDING', 'DROPPED', 'RECYCLED')),
    utility_micro INTEGER NOT NULL CHECK (utility_micro BETWEEN 0 AND 1000000),
    criticality_micro INTEGER NOT NULL CHECK (criticality_micro BETWEEN 0 AND 1000000),
    maintenance_cost INTEGER NOT NULL CHECK (maintenance_cost >= 0),
    wind_sensitivity_micro INTEGER NOT NULL CHECK (wind_sensitivity_micro BETWEEN 0 AND 1000000),
    created_tick INTEGER NOT NULL,
    last_used_tick INTEGER,
    dropped_tick INTEGER,
    payload_ref TEXT,
    version INTEGER NOT NULL DEFAULT 1
);

CREATE INDEX idx_leaves_owner_state ON leaves(owner_ecoid_id, state);
CREATE INDEX idx_leaves_task ON leaves(task_id);

CREATE TABLE tasks (
    task_id TEXT PRIMARY KEY,
    world_id TEXT NOT NULL REFERENCES worlds(world_id),
    origin_region_id TEXT NOT NULL REFERENCES regions(region_id),
    task_type TEXT NOT NULL CHECK (task_type IN ('OBSERVE', 'CLASSIFY', 'PREDICT', 'PLAN', 'RETRIEVE', 'REPAIR', 'RECYCLE', 'DEFEND')),
    priority INTEGER NOT NULL,
    critical INTEGER NOT NULL CHECK (critical IN (0, 1)),
    state TEXT NOT NULL CHECK (state IN ('CREATED', 'ANNOUNCED', 'ASSIGNED', 'RUNNING', 'VALIDATING', 'COMPLETED', 'FAILED', 'EXPIRED', 'CANCELLED')),
    created_tick INTEGER NOT NULL,
    deadline_tick INTEGER NOT NULL,
    completed_tick INTEGER,
    reward INTEGER NOT NULL DEFAULT 0,
    quality_threshold_micro INTEGER NOT NULL,
    input_json TEXT NOT NULL,
    result_json TEXT,
    version INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE task_requirements (
    task_id TEXT NOT NULL REFERENCES tasks(task_id),
    capability_id TEXT NOT NULL REFERENCES capabilities(capability_id),
    minimum_quality_micro INTEGER NOT NULL,
    minimum_capacity INTEGER NOT NULL,
    PRIMARY KEY (task_id, capability_id)
);

CREATE TABLE task_assignments (
    assignment_id TEXT PRIMARY KEY,
    task_id TEXT NOT NULL REFERENCES tasks(task_id),
    ecoid_id TEXT NOT NULL REFERENCES ecoids(ecoid_id),
    role TEXT NOT NULL,
    assigned_tick INTEGER NOT NULL,
    released_tick INTEGER,
    state TEXT NOT NULL CHECK (state IN ('PROPOSED', 'ACCEPTED', 'ACTIVE', 'RELEASED', 'FAILED')),
    UNIQUE (task_id, ecoid_id, role)
);

CREATE TABLE task_contributions (
    contribution_id TEXT PRIMARY KEY,
    task_id TEXT NOT NULL REFERENCES tasks(task_id),
    ecoid_id TEXT NOT NULL REFERENCES ecoids(ecoid_id),
    tick INTEGER NOT NULL,
    contribution_type TEXT NOT NULL,
    quality_micro INTEGER NOT NULL,
    resource_cost_json TEXT NOT NULL,
    payload_ref TEXT,
    digest TEXT NOT NULL
);

CREATE TABLE fruits (
    fruit_id TEXT PRIMARY KEY,
    world_id TEXT NOT NULL REFERENCES worlds(world_id),
    task_id TEXT NOT NULL REFERENCES tasks(task_id),
    producer_lineage_json TEXT NOT NULL,
    result_json TEXT NOT NULL,
    quality_micro INTEGER NOT NULL,
    validation_json TEXT NOT NULL,
    environment_snapshot_id TEXT,
    created_tick INTEGER NOT NULL,
    digest TEXT NOT NULL UNIQUE
);

CREATE TABLE relationships (
    relationship_id TEXT PRIMARY KEY,
    world_id TEXT NOT NULL REFERENCES worlds(world_id),
    source_ecoid_id TEXT NOT NULL REFERENCES ecoids(ecoid_id),
    target_ecoid_id TEXT NOT NULL REFERENCES ecoids(ecoid_id),
    relation_type TEXT NOT NULL CHECK (relation_type IN ('COOPERATION', 'MUTUALISM', 'COMPETITION', 'PREDATION', 'TRANSPORT', 'TRUST', 'MYCELIAL')),
    strength_micro INTEGER NOT NULL,
    trust_micro INTEGER NOT NULL,
    cost_micro INTEGER NOT NULL,
    state TEXT NOT NULL CHECK (state IN ('PROPOSED', 'ACTIVE', 'STRESSED', 'BROKEN')),
    created_tick INTEGER NOT NULL,
    updated_tick INTEGER NOT NULL,
    version INTEGER NOT NULL DEFAULT 1,
    UNIQUE (source_ecoid_id, target_ecoid_id, relation_type)
);

CREATE TABLE influence_canopies (
    ecoid_id TEXT PRIMARY KEY REFERENCES ecoids(ecoid_id),
    radius_micro INTEGER NOT NULL CHECK (radius_micro >= 0),
    minimum_radius_micro INTEGER NOT NULL CHECK (minimum_radius_micro >= 0),
    maximum_radius_micro INTEGER NOT NULL,
    overlap_cost_micro INTEGER NOT NULL DEFAULT 0,
    updated_tick INTEGER NOT NULL,
    CHECK (minimum_radius_micro <= radius_micro),
    CHECK (radius_micro <= maximum_radius_micro)
);

CREATE TABLE waste_items (
    waste_id TEXT PRIMARY KEY,
    world_id TEXT NOT NULL REFERENCES worlds(world_id),
    source_type TEXT NOT NULL,
    source_id TEXT NOT NULL,
    region_id TEXT NOT NULL REFERENCES regions(region_id),
    waste_type TEXT NOT NULL,
    state TEXT NOT NULL CHECK (state IN ('PENDING', 'ANALYZING', 'REUSABLE', 'ARCHIVED', 'RECYCLED', 'DESTROYABLE', 'DESTROYED', 'QUARANTINED')),
    size_units INTEGER NOT NULL CHECK (size_units >= 0),
    critical_copy INTEGER NOT NULL CHECK (critical_copy IN (0, 1)),
    retention_until_tick INTEGER NOT NULL,
    content_digest TEXT NOT NULL,
    metadata_json TEXT NOT NULL,
    created_tick INTEGER NOT NULL,
    updated_tick INTEGER NOT NULL
);

CREATE TABLE decomposition_jobs (
    job_id TEXT PRIMARY KEY,
    waste_id TEXT NOT NULL REFERENCES waste_items(waste_id),
    decomposer_ecoid_id TEXT NOT NULL REFERENCES ecoids(ecoid_id),
    action TEXT NOT NULL CHECK (action IN ('REUSE', 'COMPRESS', 'ARCHIVE', 'LEARN', 'DESTROY')),
    state TEXT NOT NULL CHECK (state IN ('PROPOSED', 'AUTHORIZED', 'RUNNING', 'COMPLETED', 'FAILED')),
    started_tick INTEGER,
    completed_tick INTEGER,
    resource_cost_json TEXT NOT NULL DEFAULT '{}',
    result_json TEXT,
    result_digest TEXT
);

CREATE TABLE recovered_materials (
    material_id TEXT PRIMARY KEY,
    source_waste_id TEXT NOT NULL REFERENCES waste_items(waste_id),
    job_id TEXT NOT NULL REFERENCES decomposition_jobs(job_id),
    material_type TEXT NOT NULL,
    utility_micro INTEGER NOT NULL,
    payload_ref TEXT,
    digest TEXT NOT NULL,
    created_tick INTEGER NOT NULL
);

CREATE TABLE seeds (
    seed_id TEXT PRIMARY KEY,
    world_id TEXT NOT NULL REFERENCES worlds(world_id),
    source_ecoid_id TEXT REFERENCES ecoids(ecoid_id),
    lineage_id TEXT NOT NULL REFERENCES lineages(lineage_id),
    species_id TEXT NOT NULL REFERENCES species_definitions(species_id),
    capability_manifest_json TEXT NOT NULL,
    requirements_json TEXT NOT NULL,
    germination_policy_json TEXT NOT NULL,
    tests_json TEXT NOT NULL,
    state TEXT NOT NULL CHECK (state IN ('AVAILABLE', 'IN_TRANSIT', 'GERMINATING', 'GERMINATED', 'INVALID')),
    created_tick INTEGER NOT NULL,
    expires_tick INTEGER,
    digest TEXT NOT NULL UNIQUE
);

CREATE TABLE mycelial_summaries (
    summary_id TEXT PRIMARY KEY,
    world_id TEXT NOT NULL REFERENCES worlds(world_id),
    region_id TEXT NOT NULL REFERENCES regions(region_id),
    snapshot_tick INTEGER NOT NULL,
    resource_digest TEXT NOT NULL,
    capability_digest TEXT NOT NULL,
    seed_digest TEXT NOT NULL,
    waste_digest TEXT NOT NULL,
    degradation_micro INTEGER NOT NULL,
    summary_json TEXT NOT NULL,
    created_tick INTEGER NOT NULL,
    UNIQUE (region_id, snapshot_tick)
);

CREATE TABLE mycelial_transfers (
    transfer_id TEXT PRIMARY KEY,
    world_id TEXT NOT NULL REFERENCES worlds(world_id),
    source_region_id TEXT NOT NULL REFERENCES regions(region_id),
    target_region_id TEXT NOT NULL REFERENCES regions(region_id),
    object_type TEXT NOT NULL,
    object_id TEXT NOT NULL,
    state TEXT NOT NULL CHECK (state IN ('REQUESTED', 'AUTHORIZED', 'IN_TRANSIT', 'DELIVERED', 'REJECTED', 'EXPIRED')),
    cursor_token TEXT,
    requested_tick INTEGER NOT NULL,
    delivered_tick INTEGER,
    bytes_simulated INTEGER NOT NULL DEFAULT 0,
    digest TEXT NOT NULL
);

CREATE TABLE action_proposals (
    proposal_id TEXT PRIMARY KEY,
    world_id TEXT NOT NULL REFERENCES worlds(world_id),
    actor_ecoid_id TEXT REFERENCES ecoids(ecoid_id),
    action_type TEXT NOT NULL,
    target_type TEXT NOT NULL,
    target_id TEXT,
    proposed_tick INTEGER NOT NULL,
    expires_tick INTEGER NOT NULL,
    policy_version INTEGER NOT NULL,
    expected_version INTEGER,
    payload_json TEXT NOT NULL,
    payload_digest TEXT NOT NULL,
    state TEXT NOT NULL CHECK (state IN ('PROPOSED', 'VALIDATING', 'AUTHORIZED', 'REJECTED', 'RESERVED', 'APPLIED', 'FAILED', 'ROLLED_BACK', 'EXPIRED'))
);

CREATE TABLE invariant_verdicts (
    verdict_id TEXT PRIMARY KEY,
    proposal_id TEXT NOT NULL REFERENCES action_proposals(proposal_id),
    invariant_code TEXT NOT NULL,
    outcome TEXT NOT NULL CHECK (outcome IN ('SATISFIED', 'VIOLATED', 'UNKNOWN')),
    explanation_json TEXT NOT NULL,
    checked_tick INTEGER NOT NULL,
    checker_version TEXT NOT NULL,
    UNIQUE (proposal_id, invariant_code)
);

CREATE TABLE effect_receipts (
    effect_id TEXT PRIMARY KEY,
    proposal_id TEXT NOT NULL UNIQUE REFERENCES action_proposals(proposal_id),
    world_id TEXT NOT NULL REFERENCES worlds(world_id),
    applied_tick INTEGER NOT NULL,
    previous_state_digest TEXT NOT NULL,
    resulting_state_digest TEXT NOT NULL,
    resource_transactions_json TEXT NOT NULL,
    state TEXT NOT NULL CHECK (state IN ('APPLIED', 'FAILED', 'ROLLED_BACK')),
    error_json TEXT
);

CREATE TABLE events (
    event_id TEXT PRIMARY KEY,
    world_id TEXT NOT NULL REFERENCES worlds(world_id),
    tick INTEGER NOT NULL,
    logical_clock INTEGER NOT NULL,
    event_type TEXT NOT NULL,
    source_type TEXT NOT NULL,
    source_id TEXT NOT NULL,
    region_id TEXT,
    correlation_id TEXT,
    causation_id TEXT,
    payload_json TEXT NOT NULL,
    payload_digest TEXT NOT NULL,
    previous_event_digest TEXT,
    event_digest TEXT NOT NULL UNIQUE,
    signature_json TEXT,
    created_at TEXT NOT NULL,
    UNIQUE (world_id, logical_clock)
);

CREATE INDEX idx_events_world_tick ON events(world_id, tick);
CREATE INDEX idx_events_correlation ON events(correlation_id);

CREATE TABLE snapshots (
    snapshot_id TEXT PRIMARY KEY,
    world_id TEXT NOT NULL REFERENCES worlds(world_id),
    tick INTEGER NOT NULL,
    state_format TEXT NOT NULL,
    state_blob BLOB NOT NULL,
    state_digest TEXT NOT NULL,
    last_event_id TEXT REFERENCES events(event_id),
    last_event_digest TEXT NOT NULL,
    created_at TEXT NOT NULL,
    UNIQUE (world_id, tick, state_digest)
);

CREATE TABLE experiments (
    experiment_id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    experiment_type TEXT NOT NULL,
    hypothesis TEXT NOT NULL,
    config_json TEXT NOT NULL,
    config_digest TEXT NOT NULL,
    state TEXT NOT NULL CHECK (state IN ('DRAFT', 'READY', 'RUNNING', 'COMPLETED', 'FAILED')),
    created_at TEXT NOT NULL
);

CREATE TABLE experiment_treatments (
    treatment_id TEXT PRIMARY KEY,
    experiment_id TEXT NOT NULL REFERENCES experiments(experiment_id),
    name TEXT NOT NULL,
    treatment_type TEXT NOT NULL,
    parameters_json TEXT NOT NULL,
    UNIQUE (experiment_id, name)
);

CREATE TABLE experiment_runs (
    run_id TEXT PRIMARY KEY,
    experiment_id TEXT NOT NULL REFERENCES experiments(experiment_id),
    treatment_id TEXT NOT NULL REFERENCES experiment_treatments(treatment_id),
    world_id TEXT NOT NULL REFERENCES worlds(world_id),
    replicate INTEGER NOT NULL,
    seed INTEGER NOT NULL,
    simulator_version TEXT NOT NULL,
    policy_digest TEXT NOT NULL,
    state TEXT NOT NULL CHECK (state IN ('QUEUED', 'RUNNING', 'COMPLETED', 'FAILED', 'CANCELLED')),
    started_at TEXT,
    completed_at TEXT,
    final_state_digest TEXT,
    failure_json TEXT,
    UNIQUE (experiment_id, treatment_id, replicate, seed)
);

CREATE TABLE interventions (
    intervention_id TEXT PRIMARY KEY,
    run_id TEXT NOT NULL REFERENCES experiment_runs(run_id),
    intervention_type TEXT NOT NULL,
    scheduled_tick INTEGER NOT NULL,
    duration_ticks INTEGER,
    parameters_json TEXT NOT NULL,
    applied_tick INTEGER,
    state TEXT NOT NULL CHECK (state IN ('SCHEDULED', 'APPLIED', 'COMPLETED', 'CANCELLED', 'FAILED'))
);

CREATE TABLE metric_definitions (
    metric_id TEXT PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    family TEXT NOT NULL,
    unit TEXT NOT NULL,
    aggregation TEXT NOT NULL,
    description TEXT NOT NULL,
    formula_version INTEGER NOT NULL
);

CREATE TABLE metric_samples (
    run_id TEXT NOT NULL REFERENCES experiment_runs(run_id),
    metric_id TEXT NOT NULL REFERENCES metric_definitions(metric_id),
    tick INTEGER NOT NULL,
    scope_type TEXT NOT NULL CHECK (scope_type IN ('WORLD', 'REGION', 'LOCATION', 'ECOID', 'SPECIES')),
    scope_id TEXT NOT NULL,
    value_micro INTEGER NOT NULL,
    dimensions_json TEXT NOT NULL DEFAULT '{}',
    PRIMARY KEY (run_id, metric_id, tick, scope_type, scope_id)
);

CREATE TABLE invariant_reports (
    report_id TEXT PRIMARY KEY,
    run_id TEXT NOT NULL REFERENCES experiment_runs(run_id),
    tick INTEGER NOT NULL,
    invariant_code TEXT NOT NULL,
    outcome TEXT NOT NULL CHECK (outcome IN ('SATISFIED', 'VIOLATED', 'UNKNOWN')),
    witness_json TEXT,
    state_digest TEXT NOT NULL
);
