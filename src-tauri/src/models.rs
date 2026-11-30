// Generated from openapi.yaml. Run pnpm models after editing the contract.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppInfo {
    pub name: String,

    pub version: String,
}
