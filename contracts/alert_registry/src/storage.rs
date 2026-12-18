use soroban_sdk::{contracttype, Address, BytesN, Env};

pub const RULE_TTL_THRESHOLD: u32 = 17_280;
pub const RULE_TTL_EXTEND_TO: u32 = 518_400;

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DataKey {
    WorkspaceAdmin(BytesN<32>),
    WorkspaceOperator(BytesN<32>, Address),
    WorkspaceRule(BytesN<32>, u64),
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WorkspaceRule {
    pub workspace_id: BytesN<32>,
    pub rule_id: u64,
    pub rule_hash: BytesN<32>,
    pub enabled: bool,
    pub created_by: Address,
}

pub fn get_workspace_admin(env: &Env, workspace_id: &BytesN<32>) -> Option<Address> {
    env.storage()
        .persistent()
        .get(&DataKey::WorkspaceAdmin(workspace_id.clone()))
}

pub fn set_workspace_admin(env: &Env, workspace_id: &BytesN<32>, admin: &Address) {
    let key = DataKey::WorkspaceAdmin(workspace_id.clone());
    env.storage().persistent().set(&key, admin);
    env.storage()
        .persistent()
        .extend_ttl(&key, RULE_TTL_THRESHOLD, RULE_TTL_EXTEND_TO);
}

pub fn is_workspace_operator(
    env: &Env,
    workspace_id: &BytesN<32>,
    operator: &Address,
) -> bool {
    env.storage()
        .persistent()
        .get(&DataKey::WorkspaceOperator(
            workspace_id.clone(),
            operator.clone(),
        ))
        .unwrap_or(false)
}

pub fn set_workspace_operator(env: &Env, workspace_id: &BytesN<32>, operator: &Address) {
    let key = DataKey::WorkspaceOperator(workspace_id.clone(), operator.clone());
    env.storage().persistent().set(&key, &true);
    env.storage()
        .persistent()
        .extend_ttl(&key, RULE_TTL_THRESHOLD, RULE_TTL_EXTEND_TO);
}

pub fn remove_workspace_operator(env: &Env, workspace_id: &BytesN<32>, operator: &Address) {
    let key = DataKey::WorkspaceOperator(workspace_id.clone(), operator.clone());
    env.storage().persistent().remove(&key);
}

pub fn get_workspace_rule(
    env: &Env,
    workspace_id: &BytesN<32>,
    rule_id: u64,
) -> Option<WorkspaceRule> {
    env.storage()
        .persistent()
        .get(&DataKey::WorkspaceRule(workspace_id.clone(), rule_id))
}

pub fn set_workspace_rule(env: &Env, rule: &WorkspaceRule) {
    let key = DataKey::WorkspaceRule(rule.workspace_id.clone(), rule.rule_id);
    env.storage().persistent().set(&key, rule);
    env.storage()
        .persistent()
        .extend_ttl(&key, RULE_TTL_THRESHOLD, RULE_TTL_EXTEND_TO);
}

pub fn remove_workspace_rule(env: &Env, workspace_id: &BytesN<32>, rule_id: u64) {
    let key = DataKey::WorkspaceRule(workspace_id.clone(), rule_id);
    env.storage().persistent().remove(&key);
}

pub fn extend_rule_ttl(env: &Env, workspace_id: &BytesN<32>, rule_id: u64) -> bool {
    let key = DataKey::WorkspaceRule(workspace_id.clone(), rule_id);
    if !env.storage().persistent().has(&key) {
        return false;
    }
    env.storage()
        .persistent()
        .extend_ttl(&key, RULE_TTL_THRESHOLD, RULE_TTL_EXTEND_TO);
    true
}
