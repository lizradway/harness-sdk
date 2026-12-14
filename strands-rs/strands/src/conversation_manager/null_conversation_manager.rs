//! The no-op conversation manager.

use async_trait::async_trait;

use super::{ConversationManager, ConversationManagerReduceOptions};
use crate::error::Result;

/// Leaves the history alone (`NullConversationManager`): `reduce` always returns `false`, so a
/// context-window overflow leaves the agent loop. Stateful models use it, since the provider
/// keeps the history.
///
/// Deprecated: removed in v2.0.0. Set
/// [`AgentConfig::context_manager`](crate::AgentConfig::context_manager) to
/// [`ContextManagerStrategy::Disabled`](crate::context_manager::ContextManagerStrategy::Disabled)
/// instead; see
/// [the migration guide](https://strandsagents.com/docs/user-guide/sdk/context-management/#migrating-to-the-strategy-api).
#[deprecated(
    note = "NullConversationManager is removed in v2.0.0. Set AgentConfig::context_manager to ContextManagerStrategy::Disabled instead. See the migration guide: https://strandsagents.com/docs/user-guide/sdk/context-management/#migrating-to-the-strategy-api"
)]
#[derive(Debug, Clone, Copy, Default)]
#[non_exhaustive]
pub struct NullConversationManager;

impl NullConversationManager {
    /// Creates the manager.
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl ConversationManager for NullConversationManager {
    fn name(&self) -> &str {
        "strands:null-conversation-manager"
    }

    async fn reduce(&self, _options: ConversationManagerReduceOptions<'_>) -> Result<bool> {
        Ok(false)
    }
}
