//! Shared test utilities for stratum-v2 tests

use blvm_node::module::ipc::protocol::ModuleMessage;
use blvm_node::module::traits::{EventType, NodeAPI};
use blvm_protocol::Hash;
use std::collections::HashMap;
use std::sync::Arc;

/// Minimal MockNodeAPI for stratum-v2 tests
pub struct MockNodeAPI {
    pub block_height: u64,
}

impl Default for MockNodeAPI {
    fn default() -> Self {
        Self { block_height: 100 }
    }
}

#[async_trait::async_trait]
impl NodeAPI for MockNodeAPI {
    async fn get_block_height(&self) -> Result<u64, blvm_node::module::traits::ModuleError> {
        Ok(self.block_height)
    }
    async fn get_block(
        &self,
        _: &Hash,
    ) -> Result<Option<blvm_protocol::Block>, blvm_node::module::traits::ModuleError> {
        Ok(None)
    }
    async fn get_block_header(
        &self,
        _: &Hash,
    ) -> Result<Option<blvm_protocol::BlockHeader>, blvm_node::module::traits::ModuleError> {
        Ok(None)
    }
    async fn get_transaction(
        &self,
        _: &Hash,
    ) -> Result<Option<blvm_protocol::Transaction>, blvm_node::module::traits::ModuleError> {
        Ok(None)
    }
    async fn has_transaction(
        &self,
        _: &Hash,
    ) -> Result<bool, blvm_node::module::traits::ModuleError> {
        Ok(false)
    }
    async fn get_chain_tip(&self) -> Result<Hash, blvm_node::module::traits::ModuleError> {
        Ok([0u8; 32])
    }
    async fn get_utxo(
        &self,
        _: &blvm_protocol::OutPoint,
    ) -> Result<Option<blvm_protocol::UTXO>, blvm_node::module::traits::ModuleError> {
        Ok(None)
    }
    async fn subscribe_events(
        &self,
        _: Vec<EventType>,
    ) -> Result<tokio::sync::mpsc::Receiver<ModuleMessage>, blvm_node::module::traits::ModuleError>
    {
        let (_tx, rx) = tokio::sync::mpsc::channel(100);
        Ok(rx)
    }
    async fn get_mempool_transactions(
        &self,
    ) -> Result<Vec<Hash>, blvm_node::module::traits::ModuleError> {
        Ok(Vec::new())
    }
    async fn get_mempool_transaction(
        &self,
        _: &Hash,
    ) -> Result<Option<blvm_protocol::Transaction>, blvm_node::module::traits::ModuleError> {
        Ok(None)
    }
    async fn get_mempool_size(
        &self,
    ) -> Result<blvm_node::module::traits::MempoolSize, blvm_node::module::traits::ModuleError>
    {
        Ok(blvm_node::module::traits::MempoolSize {
            transaction_count: 0,
            size_bytes: 0,
            total_fee_sats: 0,
        })
    }
    async fn get_network_stats(
        &self,
    ) -> Result<blvm_node::module::traits::NetworkStats, blvm_node::module::traits::ModuleError>
    {
        Ok(blvm_node::module::traits::NetworkStats {
            peer_count: 0,
            hash_rate: 0.0,
            bytes_sent: 0,
            bytes_received: 0,
        })
    }
    async fn get_network_peers(
        &self,
    ) -> Result<Vec<blvm_node::module::traits::PeerInfo>, blvm_node::module::traits::ModuleError>
    {
        Ok(Vec::new())
    }
    async fn get_chain_info(
        &self,
    ) -> Result<blvm_node::module::traits::ChainInfo, blvm_node::module::traits::ModuleError> {
        Ok(blvm_node::module::traits::ChainInfo {
            tip_hash: [0u8; 32],
            height: self.block_height,
            difficulty: 1.0,
            chain_work: 0,
            is_synced: true,
        })
    }
    async fn get_block_by_height(
        &self,
        _: u64,
    ) -> Result<Option<blvm_protocol::Block>, blvm_node::module::traits::ModuleError> {
        Ok(None)
    }
    async fn get_lightning_node_url(
        &self,
    ) -> Result<Option<String>, blvm_node::module::traits::ModuleError> {
        Ok(None)
    }
    async fn get_lightning_info(
        &self,
    ) -> Result<
        Option<blvm_node::module::traits::LightningInfo>,
        blvm_node::module::traits::ModuleError,
    > {
        Ok(None)
    }
    async fn get_payment_state(
        &self,
        _: &str,
    ) -> Result<
        Option<blvm_node::module::traits::PaymentState>,
        blvm_node::module::traits::ModuleError,
    > {
        Ok(None)
    }
    async fn check_transaction_in_mempool(
        &self,
        _: &Hash,
    ) -> Result<bool, blvm_node::module::traits::ModuleError> {
        Ok(false)
    }
    async fn get_fee_estimate(
        &self,
        _: u32,
    ) -> Result<u64, blvm_node::module::traits::ModuleError> {
        Ok(1)
    }
    async fn read_file(
        &self,
        _: String,
    ) -> Result<Vec<u8>, blvm_node::module::traits::ModuleError> {
        Ok(Vec::new())
    }
    async fn write_file(
        &self,
        _: String,
        _: Vec<u8>,
    ) -> Result<(), blvm_node::module::traits::ModuleError> {
        Ok(())
    }
    async fn delete_file(&self, _: String) -> Result<(), blvm_node::module::traits::ModuleError> {
        Ok(())
    }
    async fn list_directory(
        &self,
        _: String,
    ) -> Result<Vec<String>, blvm_node::module::traits::ModuleError> {
        Ok(Vec::new())
    }
    async fn create_directory(
        &self,
        _: String,
    ) -> Result<(), blvm_node::module::traits::ModuleError> {
        Ok(())
    }
    async fn get_file_metadata(
        &self,
        _: String,
    ) -> Result<
        blvm_node::module::ipc::protocol::FileMetadata,
        blvm_node::module::traits::ModuleError,
    > {
        Ok(blvm_node::module::ipc::protocol::FileMetadata {
            path: String::new(),
            size: 0,
            is_file: false,
            is_directory: false,
            modified: None,
            created: None,
        })
    }
    async fn get_all_metrics(
        &self,
    ) -> Result<
        HashMap<String, Vec<blvm_node::module::metrics::manager::Metric>>,
        blvm_node::module::traits::ModuleError,
    > {
        Ok(HashMap::new())
    }
    async fn register_rpc_endpoint(
        &self,
        _: String,
        _: String,
    ) -> Result<(), blvm_node::module::traits::ModuleError> {
        Ok(())
    }
    async fn unregister_rpc_endpoint(
        &self,
        _: &str,
    ) -> Result<(), blvm_node::module::traits::ModuleError> {
        Ok(())
    }
    async fn register_timer(
        &self,
        _: u64,
        _: Arc<dyn blvm_node::module::timers::manager::TimerCallback>,
    ) -> Result<blvm_node::module::timers::manager::TimerId, blvm_node::module::traits::ModuleError>
    {
        Ok(0)
    }
    async fn cancel_timer(
        &self,
        _: blvm_node::module::timers::manager::TimerId,
    ) -> Result<(), blvm_node::module::traits::ModuleError> {
        Ok(())
    }
    async fn schedule_task(
        &self,
        _: u64,
        _: Arc<dyn blvm_node::module::timers::manager::TaskCallback>,
    ) -> Result<blvm_node::module::timers::manager::TaskId, blvm_node::module::traits::ModuleError>
    {
        Ok(0)
    }
    async fn report_metric(
        &self,
        _: blvm_node::module::metrics::manager::Metric,
    ) -> Result<(), blvm_node::module::traits::ModuleError> {
        Ok(())
    }
    async fn get_module_metrics(
        &self,
        _: &str,
    ) -> Result<
        Vec<blvm_node::module::metrics::manager::Metric>,
        blvm_node::module::traits::ModuleError,
    > {
        Ok(Vec::new())
    }
    async fn initialize_module(
        &self,
        _: String,
        _: std::path::PathBuf,
        _: std::path::PathBuf,
    ) -> Result<(), blvm_node::module::traits::ModuleError> {
        Ok(())
    }
    async fn discover_modules(
        &self,
    ) -> Result<Vec<blvm_node::module::traits::ModuleInfo>, blvm_node::module::traits::ModuleError>
    {
        Ok(Vec::new())
    }
    async fn get_module_info(
        &self,
        _: &str,
    ) -> Result<Option<blvm_node::module::traits::ModuleInfo>, blvm_node::module::traits::ModuleError>
    {
        Ok(None)
    }
    async fn is_module_available(
        &self,
        _: &str,
    ) -> Result<bool, blvm_node::module::traits::ModuleError> {
        Ok(false)
    }
    async fn publish_event(
        &self,
        _: EventType,
        _: blvm_node::module::ipc::protocol::EventPayload,
    ) -> Result<(), blvm_node::module::traits::ModuleError> {
        Ok(())
    }
    async fn call_module(
        &self,
        _: Option<&str>,
        _: &str,
        _: Vec<u8>,
    ) -> Result<Vec<u8>, blvm_node::module::traits::ModuleError> {
        Ok(Vec::new())
    }
    async fn register_module_api(
        &self,
        _: Arc<dyn blvm_node::module::inter_module::api::ModuleAPI>,
    ) -> Result<(), blvm_node::module::traits::ModuleError> {
        Ok(())
    }
    async fn unregister_module_api(&self) -> Result<(), blvm_node::module::traits::ModuleError> {
        Ok(())
    }
    async fn get_module_health(
        &self,
        _: &str,
    ) -> Result<
        Option<blvm_node::module::process::monitor::ModuleHealth>,
        blvm_node::module::traits::ModuleError,
    > {
        Ok(None)
    }
    async fn get_all_module_health(
        &self,
    ) -> Result<
        Vec<(String, blvm_node::module::process::monitor::ModuleHealth)>,
        blvm_node::module::traits::ModuleError,
    > {
        Ok(Vec::new())
    }
    async fn report_module_health(
        &self,
        _: blvm_node::module::process::monitor::ModuleHealth,
    ) -> Result<(), blvm_node::module::traits::ModuleError> {
        Ok(())
    }
    async fn send_mesh_packet_to_module(
        &self,
        _: &str,
        _: Vec<u8>,
        _: String,
    ) -> Result<(), blvm_node::module::traits::ModuleError> {
        Ok(())
    }
    async fn send_mesh_packet_to_peer(
        &self,
        _: String,
        _: Vec<u8>,
    ) -> Result<(), blvm_node::module::traits::ModuleError> {
        Ok(())
    }
    async fn send_peer_transport_payload(
        &self,
        _: String,
        _: Vec<u8>,
    ) -> Result<(), blvm_node::module::traits::ModuleError> {
        Ok(())
    }
    async fn get_block_template(
        &self,
        _: Vec<String>,
        _: Option<Vec<u8>>,
        _: Option<String>,
    ) -> Result<blvm_protocol::mining::BlockTemplate, blvm_node::module::traits::ModuleError> {
        Err(blvm_node::module::traits::ModuleError::Other(
            "not implemented".into(),
        ))
    }
    async fn submit_block(
        &self,
        _: blvm_protocol::Block,
    ) -> Result<blvm_node::module::traits::SubmitBlockResult, blvm_node::module::traits::ModuleError>
    {
        Err(blvm_node::module::traits::ModuleError::Other(
            "not implemented".into(),
        ))
    }
    async fn submit_mempool_transaction(
        &self,
        _: blvm_protocol::Transaction,
        _: Option<Vec<blvm_protocol::Witness>>,
    ) -> Result<bool, blvm_node::module::traits::ModuleError> {
        Ok(true)
    }
    async fn register_core_rpc_override(
        &self,
        _: String,
        _: String,
    ) -> Result<(), blvm_node::module::traits::ModuleError> {
        Ok(())
    }
    async fn unregister_core_rpc_override(
        &self,
        _: &str,
    ) -> Result<(), blvm_node::module::traits::ModuleError> {
        Ok(())
    }
    async fn merge_block_serve_denylist(
        &self,
        _: &[Hash],
    ) -> Result<(), blvm_node::module::traits::ModuleError> {
        Ok(())
    }
    async fn get_block_serve_denylist_snapshot(
        &self,
    ) -> Result<
        blvm_node::module::traits::BlockServeDenylistSnapshot,
        blvm_node::module::traits::ModuleError,
    > {
        Ok(blvm_node::module::traits::BlockServeDenylistSnapshot {
            total_count: 0,
            truncated: false,
            hashes: vec![],
        })
    }
    async fn clear_block_serve_denylist(
        &self,
    ) -> Result<(), blvm_node::module::traits::ModuleError> {
        Ok(())
    }
    async fn replace_block_serve_denylist(
        &self,
        _: &[Hash],
    ) -> Result<(), blvm_node::module::traits::ModuleError> {
        Ok(())
    }
    async fn merge_tx_serve_denylist(
        &self,
        _: &[Hash],
    ) -> Result<(), blvm_node::module::traits::ModuleError> {
        Ok(())
    }
    async fn get_tx_serve_denylist_snapshot(
        &self,
    ) -> Result<
        blvm_node::module::traits::TxServeDenylistSnapshot,
        blvm_node::module::traits::ModuleError,
    > {
        Ok(blvm_node::module::traits::TxServeDenylistSnapshot {
            total_count: 0,
            truncated: false,
            hashes: vec![],
        })
    }
    async fn clear_tx_serve_denylist(&self) -> Result<(), blvm_node::module::traits::ModuleError> {
        Ok(())
    }
    async fn replace_tx_serve_denylist(
        &self,
        _: &[Hash],
    ) -> Result<(), blvm_node::module::traits::ModuleError> {
        Ok(())
    }
    async fn get_sync_status(
        &self,
    ) -> Result<blvm_node::module::traits::SyncStatus, blvm_node::module::traits::ModuleError> {
        Ok(blvm_node::module::traits::SyncStatus {
            phase: "idle".to_string(),
            progress: 1.0,
            is_synced: true,
            error_message: None,
        })
    }
    async fn ban_peer(
        &self,
        _: &str,
        _: Option<u64>,
    ) -> Result<(), blvm_node::module::traits::ModuleError> {
        Ok(())
    }
    async fn set_block_serve_maintenance_mode(
        &self,
        _: bool,
    ) -> Result<(), blvm_node::module::traits::ModuleError> {
        Ok(())
    }
}

/// MockNodeAPI that records submitted blocks (for integration tests).
///
/// Each integration-test binary compiles this module on its own, and only some of
/// those binaries construct the mock.
#[allow(dead_code)]
pub struct SubmittingMockNodeAPI {
    inner: MockNodeAPI,
    pub submitted_blocks: std::sync::Arc<tokio::sync::RwLock<Vec<blvm_protocol::Block>>>,
    pub ingested_txids: std::sync::Arc<tokio::sync::RwLock<Vec<Hash>>>,
    pub reject_mempool: std::sync::atomic::AtomicBool,
}

impl Default for SubmittingMockNodeAPI {
    fn default() -> Self {
        Self {
            inner: MockNodeAPI::default(),
            submitted_blocks: std::sync::Arc::new(tokio::sync::RwLock::new(Vec::new())),
            ingested_txids: std::sync::Arc::new(tokio::sync::RwLock::new(Vec::new())),
            reject_mempool: std::sync::atomic::AtomicBool::new(false),
        }
    }
}

#[async_trait::async_trait]
impl NodeAPI for SubmittingMockNodeAPI {
    async fn get_block_height(&self) -> Result<u64, blvm_node::module::traits::ModuleError> {
        self.inner.get_block_height().await
    }
    async fn get_block(
        &self,
        h: &Hash,
    ) -> Result<Option<blvm_protocol::Block>, blvm_node::module::traits::ModuleError> {
        self.inner.get_block(h).await
    }
    async fn get_block_header(
        &self,
        h: &Hash,
    ) -> Result<Option<blvm_protocol::BlockHeader>, blvm_node::module::traits::ModuleError> {
        self.inner.get_block_header(h).await
    }
    async fn get_transaction(
        &self,
        h: &Hash,
    ) -> Result<Option<blvm_protocol::Transaction>, blvm_node::module::traits::ModuleError> {
        self.inner.get_transaction(h).await
    }
    async fn has_transaction(
        &self,
        h: &Hash,
    ) -> Result<bool, blvm_node::module::traits::ModuleError> {
        self.inner.has_transaction(h).await
    }
    async fn get_chain_tip(&self) -> Result<Hash, blvm_node::module::traits::ModuleError> {
        self.inner.get_chain_tip().await
    }
    async fn get_utxo(
        &self,
        o: &blvm_protocol::OutPoint,
    ) -> Result<Option<blvm_protocol::UTXO>, blvm_node::module::traits::ModuleError> {
        self.inner.get_utxo(o).await
    }
    async fn subscribe_events(
        &self,
        t: Vec<EventType>,
    ) -> Result<tokio::sync::mpsc::Receiver<ModuleMessage>, blvm_node::module::traits::ModuleError>
    {
        self.inner.subscribe_events(t).await
    }
    async fn get_mempool_transactions(
        &self,
    ) -> Result<Vec<Hash>, blvm_node::module::traits::ModuleError> {
        self.inner.get_mempool_transactions().await
    }
    async fn get_mempool_transaction(
        &self,
        h: &Hash,
    ) -> Result<Option<blvm_protocol::Transaction>, blvm_node::module::traits::ModuleError> {
        self.inner.get_mempool_transaction(h).await
    }
    async fn get_mempool_size(
        &self,
    ) -> Result<blvm_node::module::traits::MempoolSize, blvm_node::module::traits::ModuleError>
    {
        self.inner.get_mempool_size().await
    }
    async fn get_network_stats(
        &self,
    ) -> Result<blvm_node::module::traits::NetworkStats, blvm_node::module::traits::ModuleError>
    {
        self.inner.get_network_stats().await
    }
    async fn get_network_peers(
        &self,
    ) -> Result<Vec<blvm_node::module::traits::PeerInfo>, blvm_node::module::traits::ModuleError>
    {
        self.inner.get_network_peers().await
    }
    async fn get_chain_info(
        &self,
    ) -> Result<blvm_node::module::traits::ChainInfo, blvm_node::module::traits::ModuleError> {
        self.inner.get_chain_info().await
    }
    async fn get_block_by_height(
        &self,
        h: u64,
    ) -> Result<Option<blvm_protocol::Block>, blvm_node::module::traits::ModuleError> {
        self.inner.get_block_by_height(h).await
    }
    async fn get_lightning_node_url(
        &self,
    ) -> Result<Option<String>, blvm_node::module::traits::ModuleError> {
        self.inner.get_lightning_node_url().await
    }
    async fn get_lightning_info(
        &self,
    ) -> Result<
        Option<blvm_node::module::traits::LightningInfo>,
        blvm_node::module::traits::ModuleError,
    > {
        self.inner.get_lightning_info().await
    }
    async fn get_payment_state(
        &self,
        s: &str,
    ) -> Result<
        Option<blvm_node::module::traits::PaymentState>,
        blvm_node::module::traits::ModuleError,
    > {
        self.inner.get_payment_state(s).await
    }
    async fn check_transaction_in_mempool(
        &self,
        h: &Hash,
    ) -> Result<bool, blvm_node::module::traits::ModuleError> {
        self.inner.check_transaction_in_mempool(h).await
    }
    async fn get_fee_estimate(
        &self,
        t: u32,
    ) -> Result<u64, blvm_node::module::traits::ModuleError> {
        self.inner.get_fee_estimate(t).await
    }
    async fn read_file(
        &self,
        p: String,
    ) -> Result<Vec<u8>, blvm_node::module::traits::ModuleError> {
        self.inner.read_file(p).await
    }
    async fn write_file(
        &self,
        p: String,
        d: Vec<u8>,
    ) -> Result<(), blvm_node::module::traits::ModuleError> {
        self.inner.write_file(p, d).await
    }
    async fn delete_file(&self, p: String) -> Result<(), blvm_node::module::traits::ModuleError> {
        self.inner.delete_file(p).await
    }
    async fn list_directory(
        &self,
        p: String,
    ) -> Result<Vec<String>, blvm_node::module::traits::ModuleError> {
        self.inner.list_directory(p).await
    }
    async fn create_directory(
        &self,
        p: String,
    ) -> Result<(), blvm_node::module::traits::ModuleError> {
        self.inner.create_directory(p).await
    }
    async fn get_file_metadata(
        &self,
        p: String,
    ) -> Result<
        blvm_node::module::ipc::protocol::FileMetadata,
        blvm_node::module::traits::ModuleError,
    > {
        self.inner.get_file_metadata(p).await
    }
    async fn get_all_metrics(
        &self,
    ) -> Result<
        std::collections::HashMap<String, Vec<blvm_node::module::metrics::manager::Metric>>,
        blvm_node::module::traits::ModuleError,
    > {
        self.inner.get_all_metrics().await
    }
    async fn register_rpc_endpoint(
        &self,
        m: String,
        d: String,
    ) -> Result<(), blvm_node::module::traits::ModuleError> {
        self.inner.register_rpc_endpoint(m, d).await
    }
    async fn unregister_rpc_endpoint(
        &self,
        m: &str,
    ) -> Result<(), blvm_node::module::traits::ModuleError> {
        self.inner.unregister_rpc_endpoint(m).await
    }
    async fn register_timer(
        &self,
        i: u64,
        c: Arc<dyn blvm_node::module::timers::manager::TimerCallback>,
    ) -> Result<blvm_node::module::timers::manager::TimerId, blvm_node::module::traits::ModuleError>
    {
        self.inner.register_timer(i, c).await
    }
    async fn cancel_timer(
        &self,
        t: blvm_node::module::timers::manager::TimerId,
    ) -> Result<(), blvm_node::module::traits::ModuleError> {
        self.inner.cancel_timer(t).await
    }
    async fn schedule_task(
        &self,
        d: u64,
        c: Arc<dyn blvm_node::module::timers::manager::TaskCallback>,
    ) -> Result<blvm_node::module::timers::manager::TaskId, blvm_node::module::traits::ModuleError>
    {
        self.inner.schedule_task(d, c).await
    }
    async fn report_metric(
        &self,
        m: blvm_node::module::metrics::manager::Metric,
    ) -> Result<(), blvm_node::module::traits::ModuleError> {
        self.inner.report_metric(m).await
    }
    async fn get_module_metrics(
        &self,
        m: &str,
    ) -> Result<
        Vec<blvm_node::module::metrics::manager::Metric>,
        blvm_node::module::traits::ModuleError,
    > {
        self.inner.get_module_metrics(m).await
    }
    async fn initialize_module(
        &self,
        id: String,
        d: std::path::PathBuf,
        b: std::path::PathBuf,
    ) -> Result<(), blvm_node::module::traits::ModuleError> {
        self.inner.initialize_module(id, d, b).await
    }
    async fn discover_modules(
        &self,
    ) -> Result<Vec<blvm_node::module::traits::ModuleInfo>, blvm_node::module::traits::ModuleError>
    {
        self.inner.discover_modules().await
    }
    async fn get_module_info(
        &self,
        m: &str,
    ) -> Result<Option<blvm_node::module::traits::ModuleInfo>, blvm_node::module::traits::ModuleError>
    {
        self.inner.get_module_info(m).await
    }
    async fn is_module_available(
        &self,
        m: &str,
    ) -> Result<bool, blvm_node::module::traits::ModuleError> {
        self.inner.is_module_available(m).await
    }
    async fn publish_event(
        &self,
        t: EventType,
        p: blvm_node::module::ipc::protocol::EventPayload,
    ) -> Result<(), blvm_node::module::traits::ModuleError> {
        self.inner.publish_event(t, p).await
    }
    async fn call_module(
        &self,
        t: Option<&str>,
        m: &str,
        p: Vec<u8>,
    ) -> Result<Vec<u8>, blvm_node::module::traits::ModuleError> {
        self.inner.call_module(t, m, p).await
    }
    async fn register_module_api(
        &self,
        a: Arc<dyn blvm_node::module::inter_module::api::ModuleAPI>,
    ) -> Result<(), blvm_node::module::traits::ModuleError> {
        self.inner.register_module_api(a).await
    }
    async fn unregister_module_api(&self) -> Result<(), blvm_node::module::traits::ModuleError> {
        self.inner.unregister_module_api().await
    }
    async fn get_module_health(
        &self,
        m: &str,
    ) -> Result<
        Option<blvm_node::module::process::monitor::ModuleHealth>,
        blvm_node::module::traits::ModuleError,
    > {
        self.inner.get_module_health(m).await
    }
    async fn get_all_module_health(
        &self,
    ) -> Result<
        Vec<(String, blvm_node::module::process::monitor::ModuleHealth)>,
        blvm_node::module::traits::ModuleError,
    > {
        self.inner.get_all_module_health().await
    }
    async fn report_module_health(
        &self,
        h: blvm_node::module::process::monitor::ModuleHealth,
    ) -> Result<(), blvm_node::module::traits::ModuleError> {
        self.inner.report_module_health(h).await
    }
    async fn send_mesh_packet_to_module(
        &self,
        m: &str,
        p: Vec<u8>,
        a: String,
    ) -> Result<(), blvm_node::module::traits::ModuleError> {
        self.inner.send_mesh_packet_to_module(m, p, a).await
    }
    async fn send_mesh_packet_to_peer(
        &self,
        a: String,
        p: Vec<u8>,
    ) -> Result<(), blvm_node::module::traits::ModuleError> {
        self.inner.send_mesh_packet_to_peer(a, p).await
    }
    async fn send_peer_transport_payload(
        &self,
        a: String,
        p: Vec<u8>,
    ) -> Result<(), blvm_node::module::traits::ModuleError> {
        self.inner.send_peer_transport_payload(a, p).await
    }
    async fn get_block_template(
        &self,
        r: Vec<String>,
        c: Option<Vec<u8>>,
        a: Option<String>,
    ) -> Result<blvm_protocol::mining::BlockTemplate, blvm_node::module::traits::ModuleError> {
        self.inner.get_block_template(r, c, a).await
    }
    async fn submit_block(
        &self,
        block: blvm_protocol::Block,
    ) -> Result<blvm_node::module::traits::SubmitBlockResult, blvm_node::module::traits::ModuleError>
    {
        self.submitted_blocks.write().await.push(block);
        Ok(blvm_node::module::traits::SubmitBlockResult::Accepted)
    }
    async fn submit_mempool_transaction(
        &self,
        tx: blvm_protocol::Transaction,
        _: Option<Vec<blvm_protocol::Witness>>,
    ) -> Result<bool, blvm_node::module::traits::ModuleError> {
        if self
            .reject_mempool
            .load(std::sync::atomic::Ordering::SeqCst)
        {
            return Err(blvm_node::module::traits::ModuleError::OperationError(
                "mempool policy".into(),
            ));
        }
        let txid = blvm_protocol::block::calculate_tx_id(&tx);
        self.ingested_txids.write().await.push(txid);
        Ok(true)
    }
    async fn register_core_rpc_override(
        &self,
        m: String,
        d: String,
    ) -> Result<(), blvm_node::module::traits::ModuleError> {
        self.inner.register_core_rpc_override(m, d).await
    }
    async fn unregister_core_rpc_override(
        &self,
        m: &str,
    ) -> Result<(), blvm_node::module::traits::ModuleError> {
        self.inner.unregister_core_rpc_override(m).await
    }
    async fn merge_block_serve_denylist(
        &self,
        h: &[Hash],
    ) -> Result<(), blvm_node::module::traits::ModuleError> {
        self.inner.merge_block_serve_denylist(h).await
    }
    async fn get_block_serve_denylist_snapshot(
        &self,
    ) -> Result<
        blvm_node::module::traits::BlockServeDenylistSnapshot,
        blvm_node::module::traits::ModuleError,
    > {
        self.inner.get_block_serve_denylist_snapshot().await
    }
    async fn clear_block_serve_denylist(
        &self,
    ) -> Result<(), blvm_node::module::traits::ModuleError> {
        self.inner.clear_block_serve_denylist().await
    }
    async fn replace_block_serve_denylist(
        &self,
        h: &[Hash],
    ) -> Result<(), blvm_node::module::traits::ModuleError> {
        self.inner.replace_block_serve_denylist(h).await
    }
    async fn merge_tx_serve_denylist(
        &self,
        h: &[Hash],
    ) -> Result<(), blvm_node::module::traits::ModuleError> {
        self.inner.merge_tx_serve_denylist(h).await
    }
    async fn get_tx_serve_denylist_snapshot(
        &self,
    ) -> Result<
        blvm_node::module::traits::TxServeDenylistSnapshot,
        blvm_node::module::traits::ModuleError,
    > {
        self.inner.get_tx_serve_denylist_snapshot().await
    }
    async fn clear_tx_serve_denylist(&self) -> Result<(), blvm_node::module::traits::ModuleError> {
        self.inner.clear_tx_serve_denylist().await
    }
    async fn replace_tx_serve_denylist(
        &self,
        h: &[Hash],
    ) -> Result<(), blvm_node::module::traits::ModuleError> {
        self.inner.replace_tx_serve_denylist(h).await
    }
    async fn get_sync_status(
        &self,
    ) -> Result<blvm_node::module::traits::SyncStatus, blvm_node::module::traits::ModuleError> {
        self.inner.get_sync_status().await
    }
    async fn ban_peer(
        &self,
        a: &str,
        d: Option<u64>,
    ) -> Result<(), blvm_node::module::traits::ModuleError> {
        self.inner.ban_peer(a, d).await
    }
    async fn set_block_serve_maintenance_mode(
        &self,
        e: bool,
    ) -> Result<(), blvm_node::module::traits::ModuleError> {
        self.inner.set_block_serve_maintenance_mode(e).await
    }
}
