CREATE TABLE upgrade_proposals (
    id SERIAL PRIMARY KEY,
    onchain_proposal_id BIGINT,
    program_pubkey TEXT NOT NULL,
    buffer_pubkey TEXT NOT NULL,
    description TEXT,
    status VARCHAR(20) NOT NULL,
    proposed_by TEXT NOT NULL,
    proposed_at TIMESTAMP NOT NULL,
    timelock_until TIMESTAMP,
    executed_at TIMESTAMP
);

CREATE TABLE approvals (
    id SERIAL PRIMARY KEY,
    proposal_id INT REFERENCES upgrade_proposals(id),
    approver_pubkey TEXT NOT NULL,
    approved_at TIMESTAMP NOT NULL
);

CREATE TABLE migrations (
    id SERIAL PRIMARY KEY,
    proposal_id INT REFERENCES upgrade_proposals(id),
    total_accounts INT,
    migrated_accounts INT,
    progress NUMERIC(5,2),
    last_updated TIMESTAMP
);
