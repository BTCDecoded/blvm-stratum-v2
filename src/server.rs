//! Stratum V2 server implementation

use crate::error::StratumV2Error;
use crate::jd::JobDeclarationState;
use crate::messages::StratumV2Message;
use crate::pool::StratumV2Pool;
use crate::template::BlockTemplateGenerator;
use blvm_node::module::ipc::protocol::EventPayload;
use blvm_node::module::ipc::protocol::ModuleMessage;
use blvm_node::module::traits::{EventType, NodeAPI};
use blvm_protocol::{Block, Hash};
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::RwLock;
use tokio::sync::mpsc;
use tracing::{debug, error, info, warn};

/// Max TLV frame body (after 4-byte LE length prefix); same cap as the historical in-node listener.
const MAX_STRATUM_FRAME_BODY: usize = 1024 * 1024;

/// Miner TCP connections accepted when the config value is missing or unreadable.
const DEFAULT_MAX_CONNECTIONS: u32 = 100;

/// Accept another miner while `active` is below `cap`.
pub(crate) fn admit_miner(active: usize, cap: u32) -> bool {
    active < cap as usize
}

/// Stratum V2 server
pub struct StratumV2Server {
    /// Server configuration
    listen_addr: String,
    /// Mining pool for managing miners and jobs
    pool: Arc<RwLock<StratumV2Pool>>,
    /// Node API for querying node state
    node_api: Arc<dyn NodeAPI>,
    /// Block template generator
    template_generator: Arc<BlockTemplateGenerator>,
    /// Whether server is running
    running: Arc<RwLock<bool>>,
    /// Module-owned miner TCP: responses go here first; key is `SocketAddr::to_string()`.
    local_miner_tx: Arc<RwLock<HashMap<String, mpsc::UnboundedSender<Vec<u8>>>>>,
    /// Actual bound address after module TCP `bind` (set for `127.0.0.1:0` / tests; `None` if bind failed or not started).
    module_tcp_bound_addr: Arc<RwLock<Option<SocketAddr>>>,
    /// Miner TCP cap. Missing config uses [`DEFAULT_MAX_CONNECTIONS`].
    max_connections: u32,
    jd: Arc<RwLock<JobDeclarationState>>,
}

impl StratumV2Server {
    /// Create a new Stratum V2 server (wrapping in [`Arc`] for listener tasks and `start`).
    pub async fn new(
        ctx: &blvm_node::module::traits::ModuleContext,
        node_api: Arc<dyn NodeAPI>,
    ) -> Result<Arc<Self>, StratumV2Error> {
        let listen_addr = ctx.get_config_or("stratum_v2.listen_addr", "127.0.0.1:3333");
        let difficulty_target: u32 = ctx
            .get_config_or("stratum_v2.difficulty_target", "1")
            .parse()
            .unwrap_or(1);
        let max_connections = ctx
            .get_config_or(
                "stratum_v2.max_connections",
                &DEFAULT_MAX_CONNECTIONS.to_string(),
            )
            .parse()
            .unwrap_or(DEFAULT_MAX_CONNECTIONS);

        let pool = Arc::new(RwLock::new(StratumV2Pool::with_default_difficulty(
            difficulty_target,
        )));
        let template_generator = Arc::new(BlockTemplateGenerator::new(Arc::clone(&node_api)));

        Ok(Arc::new(Self {
            listen_addr,
            pool,
            node_api,
            template_generator,
            running: Arc::new(RwLock::new(false)),
            local_miner_tx: Arc::new(RwLock::new(HashMap::new())),
            module_tcp_bound_addr: Arc::new(RwLock::new(None)),
            max_connections,
            jd: Arc::new(RwLock::new(JobDeclarationState::default())),
        }))
    }

    /// OS-assigned local address when module TCP is listening (`None` if bind failed or before `start`).
    pub async fn module_tcp_local_addr(&self) -> Option<SocketAddr> {
        *self.module_tcp_bound_addr.read().await
    }

    /// Send Stratum wire bytes to a miner: **module-owned TCP first**, then `NodeAPI::send_peer_transport_payload` (P2P / transport).
    pub async fn send_to_miner(&self, endpoint: &str, data: Vec<u8>) -> Result<(), StratumV2Error> {
        {
            let map = self.local_miner_tx.read().await;
            if let Some(tx) = map.get(endpoint) {
                tx.send(data).map_err(|_| {
                    StratumV2Error::ServerError("local miner channel closed".into())
                })?;
                return Ok(());
            }
        }
        self.node_api
            .send_peer_transport_payload(endpoint.to_string(), data)
            .await
            .map_err(|e| StratumV2Error::ServerError(format!("NodeAPI peer transport send: {e}")))
    }

    /// Start module-owned Stratum TCP (length-prefixed TLV framing; see module `handle_message`).
    ///
    /// If bind fails (e.g. address in use), logs a warning
    /// and continues — inbound still works via `StratumV2MessageReceived` (e.g. P2P).
    pub async fn start(self: &Arc<Self>) -> Result<(), StratumV2Error> {
        let mut running = self.running.write().await;
        if *running {
            return Err(StratumV2Error::ConfigError(
                "Server already running".to_string(),
            ));
        }

        let listen_addr: SocketAddr = self.listen_addr.parse().map_err(|e| {
            StratumV2Error::ConfigError(format!("Invalid stratum_v2.listen_addr: {e}"))
        })?;

        let listener = match TcpListener::bind(listen_addr).await {
            Ok(l) => l,
            Err(e) => {
                warn!(
                    "Stratum module TCP bind failed on {} ({}): miner TCP disabled; inbound only via \
                     `StratumV2MessageReceived` (e.g. P2P). Use a free port or change `listen_addr`.",
                    self.listen_addr, e
                );
                *self.module_tcp_bound_addr.write().await = None;
                *running = true;
                return Ok(());
            }
        };

        let local = listener.local_addr().map_err(|e| {
            StratumV2Error::ConfigError(format!("Stratum module TCP local_addr: {e}"))
        })?;
        *self.module_tcp_bound_addr.write().await = Some(local);

        info!(
            "Stratum V2 module TCP listener on {} (requested {}; parallel to node path until legacy retired)",
            local, self.listen_addr
        );

        *running = true;
        drop(running);

        let server = Arc::clone(self);
        tokio::spawn(async move {
            loop {
                match listener.accept().await {
                    Ok((stream, peer_addr)) => {
                        let active = server.local_miner_tx.read().await.len();
                        if !admit_miner(active, server.max_connections) {
                            drop(stream);
                            warn!(
                                "Stratum V2 refused {} ({} active, max_connections={})",
                                peer_addr, active, server.max_connections
                            );
                            continue;
                        }
                        info!("Stratum V2 (module TCP) connection from {}", peer_addr);

                        let endpoint = peer_addr.to_string();
                        let (miner_tx, mut miner_rx) = mpsc::unbounded_channel::<Vec<u8>>();
                        {
                            let mut map = server.local_miner_tx.write().await;
                            map.insert(endpoint.clone(), miner_tx.clone());
                        }

                        let (mut reader, mut writer) = stream.into_split();
                        let map_cleanup = Arc::clone(&server.local_miner_tx);
                        let ep_write = endpoint.clone();

                        tokio::spawn(async move {
                            while let Some(data) = miner_rx.recv().await {
                                if writer.write_all(&data).await.is_err() {
                                    break;
                                }
                            }
                            let mut m = map_cleanup.write().await;
                            m.remove(&ep_write);
                            debug!("Stratum module TCP writer ended: {}", ep_write);
                        });

                        let server_read = Arc::clone(&server);
                        let ep_read = endpoint.clone();
                        let miner_tx_read = miner_tx.clone();
                        tokio::spawn(async move {
                            let mut hdr = [0u8; 6];
                            loop {
                                if reader.read_exact(&mut hdr).await.is_err() {
                                    break;
                                }
                                let (_typ, frame_len) =
                                    match crate::protocol::parse_sv2_header(&hdr) {
                                        Ok(parsed) => parsed,
                                        Err(e) => {
                                            warn!("Rejected Stratum frame from {}: {}", ep_read, e);
                                            break;
                                        }
                                    };
                                if frame_len > MAX_STRATUM_FRAME_BODY {
                                    warn!(
                                        "Invalid Stratum V2 frame length {} from {}",
                                        frame_len, ep_read
                                    );
                                    break;
                                }
                                let mut frame = vec![0u8; 6 + frame_len];
                                frame[0..6].copy_from_slice(&hdr);
                                if frame_len > 0
                                    && reader.read_exact(&mut frame[6..]).await.is_err()
                                {
                                    break;
                                }
                                match server_read.handle_message(frame, ep_read.clone()).await {
                                    Ok(response_data) => {
                                        if miner_tx_read.send(response_data).is_err() {
                                            break;
                                        }
                                    }
                                    Err(e) => {
                                        warn!(
                                            "handle_message failed for module TCP {}: {}",
                                            ep_read, e
                                        );
                                        break;
                                    }
                                }
                            }
                            let mut m = server_read.local_miner_tx.write().await;
                            m.remove(&ep_read);
                            debug!("Stratum module TCP read ended: {}", ep_read);
                        });
                    }
                    Err(e) => {
                        error!("Stratum module TCP accept error: {}", e);
                    }
                }
            }
        });

        Ok(())
    }

    /// Stop the server
    pub async fn stop(&self) -> Result<(), StratumV2Error> {
        let mut running = self.running.write().await;
        if !*running {
            return Ok(());
        }

        info!("Stopping Stratum V2 server");
        *running = false;
        Ok(())
    }

    /// Handle an event from the node
    pub async fn handle_event(
        &self,
        event: &ModuleMessage,
        node_api: &dyn NodeAPI,
    ) -> Result<(), StratumV2Error> {
        match event {
            ModuleMessage::Event(event_msg) => {
                match event_msg.event_type {
                    EventType::BlockMined => {
                        debug!("Block mined event received");
                        if let EventPayload::BlockMined {
                            block_hash, height, ..
                        } = &event_msg.payload
                        {
                            info!(
                                "Block mined: hash={:x?}, height={}",
                                &block_hash[..8],
                                height
                            );
                            // Update pool with new block
                            // Notify miners of new block via SetNewPrevHashMessage
                            if let Some(block) =
                                node_api.get_block(block_hash).await.map_err(|e| {
                                    StratumV2Error::ServerError(format!("Failed to get block: {e}"))
                                })?
                            {
                                // The mined header is not installed as a job. A share that repeats
                                // it would pass proof of work, the node would answer duplicate, and
                                // find credit would go to whoever opened a channel.
                                // Decision: docs/decisions/mined-header-not-a-job.md

                                // Broadcast SetNewPrevHashMessage to all miners
                                // Get all active miners and their channels
                                let pool = self.pool.read().await;
                                let miners: Vec<(String, Vec<u32>)> = pool
                                    .miners
                                    .iter()
                                    .map(|(endpoint, miner)| {
                                        let channels: Vec<u32> =
                                            miner.channels.keys().cloned().collect();
                                        (endpoint.clone(), channels)
                                    })
                                    .collect();
                                drop(pool);

                                let min_txn_count = block.transactions.len() as u32;
                                // Send SetNewPrevHashMessage to each miner's channels
                                for (endpoint, channels) in miners {
                                    for channel_id in channels {
                                        let msg = crate::messages::SetNewPrevHashMessage {
                                            channel_id,
                                            job_id: 0, // Will be set per job
                                            prev_hash: *block_hash,
                                            min_txn_count,
                                        };

                                        // Serialize and encode message
                                        let payload = msg.to_bytes().map_err(|e| {
                                            StratumV2Error::ProtocolError(format!(
                                                "Failed to serialize SetNewPrevHash: {e}"
                                            ))
                                        })?;

                                        let mut encoder = crate::protocol::TlvEncoder::new();
                                        let encoded = encoder
                                            .encode(msg.message_type(), &payload)
                                            .map_err(|e| {
                                                StratumV2Error::ProtocolError(format!(
                                                    "Failed to encode SetNewPrevHash: {e}"
                                                ))
                                            })?;

                                        // Send message to miner (module TCP first, then node path)
                                        if let Err(e) =
                                            self.send_to_miner(&endpoint, encoded.clone()).await
                                        {
                                            warn!(
                                                "Failed to send SetNewPrevHash to miner {}: {}",
                                                endpoint, e
                                            );
                                        } else {
                                            debug!(
                                                "Sent SetNewPrevHash to miner {} channel {}",
                                                endpoint, channel_id
                                            );
                                        }
                                    }
                                }
                            }
                        }
                    }
                    EventType::BlockTemplateUpdated => {
                        debug!("Block template updated event received");
                        if let EventPayload::BlockTemplateUpdated {
                            prev_hash,
                            height,
                            tx_count,
                        } = &event_msg.payload
                        {
                            info!(
                                "Block template updated: prev_hash={:x?}, height={}, tx_count={}",
                                &prev_hash[..8],
                                height,
                                tx_count
                            );

                            // Generate new block template
                            match self.template_generator.generate_template().await {
                                Ok(template) => {
                                    let snap = self.template_generator.last_commons_snapshot();
                                    self.update_block_template(template).await?;
                                    self.pool.write().await.set_commons_snapshot_id(snap);
                                    self.overlay_declared_jobs().await;
                                }
                                Err(e) => {
                                    warn!("Failed to generate block template: {}", e);
                                }
                            }
                        }
                    }
                    EventType::MiningDifficultyChanged => {
                        debug!("Mining difficulty changed event received");
                        if let EventPayload::MiningDifficultyChanged {
                            old_difficulty,
                            new_difficulty,
                            height,
                        } = &event_msg.payload
                        {
                            info!(
                                "Mining difficulty changed: old={}, new={}, height={}",
                                old_difficulty, new_difficulty, height
                            );
                            // Update pool difficulty settings
                            // The pool will recalculate channel targets on next job creation
                            debug!("Pool difficulty will be updated on next job creation");
                        }
                    }
                    EventType::StratumV2MessageReceived => {
                        debug!("Stratum V2 message received event");
                        if let EventPayload::StratumV2MessageReceived {
                            message_data,
                            peer_addr,
                        } = &event_msg.payload
                        {
                            // Handle incoming Stratum V2 message
                            match self
                                .handle_message(message_data.clone(), peer_addr.clone())
                                .await
                            {
                                Ok(response_data) => {
                                    // Send response back to miner
                                    if let Err(e) =
                                        self.send_to_miner(peer_addr, response_data).await
                                    {
                                        warn!(
                                            "Failed to send Stratum V2 response to {}: {}",
                                            peer_addr, e
                                        );
                                    }
                                }
                                Err(e) => {
                                    warn!(
                                        "Failed to handle Stratum V2 message from {}: {}",
                                        peer_addr, e
                                    );
                                }
                            }
                        }
                    }
                    _ => {
                        // Ignore other events
                    }
                }
            }
            _ => {
                // Not an event message
            }
        }

        Ok(())
    }

    /// Update block template and distribute to miners
    async fn update_block_template(&self, template: Block) -> Result<(), StratumV2Error> {
        use crate::messages::{NewMiningJobMessage, StratumV2Message};
        use crate::protocol::TlvEncoder;

        let mut pool = self.pool.write().await;
        pool.set_banned_miners(self.template_generator.last_commons_banned());
        let (job_id, job_distributions) = pool.set_template(template.clone());

        info!(
            "Updated block template: job_id={}, channels={}",
            job_id,
            job_distributions.len()
        );

        // Extract merkle path and coinbase from template
        let (coinbase_prefix, coinbase_suffix, merkle_path) =
            self.extract_template_parts(&template);

        // Send NewMiningJob messages to all channels
        for (endpoint, channel_id) in job_distributions {
            let job_msg = NewMiningJobMessage {
                channel_id,
                job_id,
                prev_hash: template.header.prev_block_hash,
                coinbase_prefix: coinbase_prefix.clone(),
                coinbase_suffix: coinbase_suffix.clone(),
                merkle_path: merkle_path.clone(),
            };

            // Serialize message
            let payload = job_msg.to_bytes().map_err(|e| {
                StratumV2Error::ProtocolError(format!("Failed to serialize job message: {e}"))
            })?;

            // Encode with TLV
            let mut encoder = TlvEncoder::new();
            let encoded = encoder
                .encode(job_msg.message_type(), &payload)
                .map_err(|e| {
                    StratumV2Error::ProtocolError(format!("Failed to encode job message: {e}"))
                })?;

            debug!(
                "Prepared job {} for miner {} channel {}",
                job_id, endpoint, channel_id
            );

            // Send encoded message to miner via network layer
            if let Err(e) = self.send_to_miner(&endpoint, encoded.clone()).await {
                warn!("Failed to send job message to miner {}: {}", endpoint, e);
            } else {
                debug!(
                    "Sent job {} to miner {} channel {}",
                    job_id, endpoint, channel_id
                );
            }
        }

        Ok(())
    }

    /// Job for one miner from that connection's declaration.
    async fn update_block_template_for(
        &self,
        owner: &str,
        template: Block,
    ) -> Result<(), StratumV2Error> {
        use crate::messages::{NewMiningJobMessage, StratumV2Message};
        use crate::protocol::TlvEncoder;

        let mut pool = self.pool.write().await;
        pool.set_banned_miners(self.template_generator.last_commons_banned());
        let (job_id, job_distributions) = pool.set_template_for(owner, template.clone());

        info!(
            "Updated declared template: job_id={}, owner={}, channels={}",
            job_id,
            owner,
            job_distributions.len()
        );

        let (coinbase_prefix, coinbase_suffix, merkle_path) =
            self.extract_template_parts(&template);

        for (endpoint, channel_id) in job_distributions {
            let job_msg = NewMiningJobMessage {
                channel_id,
                job_id,
                prev_hash: template.header.prev_block_hash,
                coinbase_prefix: coinbase_prefix.clone(),
                coinbase_suffix: coinbase_suffix.clone(),
                merkle_path: merkle_path.clone(),
            };
            let payload = job_msg.to_bytes().map_err(|e| {
                StratumV2Error::ProtocolError(format!("Failed to serialize job message: {e}"))
            })?;
            let mut encoder = TlvEncoder::new();
            let encoded = encoder
                .encode(job_msg.message_type(), &payload)
                .map_err(|e| {
                    StratumV2Error::ProtocolError(format!("Failed to encode job message: {e}"))
                })?;
            if let Err(e) = self.send_to_miner(&endpoint, encoded).await {
                warn!("Failed to send declared job to miner {}: {}", endpoint, e);
            }
        }

        Ok(())
    }

    async fn apply_owner_declaration(&self, endpoint: &str, ids: Vec<Hash>) {
        self.template_generator
            .set_declared_txids(endpoint, Some(ids));
        match self
            .template_generator
            .generate_template_for(endpoint)
            .await
        {
            Ok(template) => {
                let snap = self.template_generator.last_commons_snapshot();
                if let Err(e) = self.update_block_template_for(endpoint, template).await {
                    warn!("declared job for {endpoint}: {e}");
                }
                self.pool.write().await.set_commons_snapshot_id(snap);
            }
            Err(e) => {
                warn!("declared template for {endpoint}: {e}");
            }
        }
    }

    async fn overlay_declared_jobs(&self) {
        for owner in self.template_generator.declared_owners() {
            match self.template_generator.generate_template_for(&owner).await {
                Ok(template) => {
                    if let Err(e) = self.update_block_template_for(&owner, template).await {
                        warn!("JD overlay {owner}: {e}");
                    }
                }
                Err(e) => {
                    warn!("JD overlay generate {owner}: {e}");
                }
            }
        }
    }

    /// Extract template parts for Stratum V2 job message (pub for tests)
    pub fn extract_template_parts(&self, template: &Block) -> (Vec<u8>, Vec<u8>, Vec<Hash>) {
        use sha2::{Digest, Sha256};

        // For Stratum V2, we need to split the coinbase transaction
        // and provide merkle path for transaction inclusion

        let coinbase = if !template.transactions.is_empty() {
            &template.transactions[0]
        } else {
            // No coinbase - return empty
            return (Vec::new(), Vec::new(), Vec::new());
        };

        // Serialize coinbase transaction properly
        // For Stratum V2, we split at a specific point to allow miners to modify
        // the coinbase script while keeping the structure intact
        let coinbase_bytes = self.serialize_transaction(coinbase);

        // Split coinbase for Stratum V2
        // Split after: version (4) + input count (varint, typically 1 byte) +
        // first input (prevout hash 32 + index 4 + script length varint + script + sequence 4)
        // We'll split after the script length varint, allowing miners to modify the script
        // Decision: docs/decisions/coinbase-split-after-script-len.md
        let mut split_point = 4; // version
        if coinbase_bytes.len() > split_point {
            // Skip input count varint (typically 1 byte for count=1)
            split_point += 1;
        }
        if coinbase_bytes.len() > split_point + 36 {
            // Skip prevout (32 bytes hash + 4 bytes index)
            split_point += 36;
        }
        if coinbase_bytes.len() > split_point {
            // Read script length varint (1-9 bytes)
            let (_script_len, script_len_bytes) = self.read_varint(&coinbase_bytes[split_point..]);
            split_point += script_len_bytes;
        }
        // Split after script length - miners can modify script
        // Ensure we have a reasonable split point
        if split_point >= coinbase_bytes.len() {
            split_point = coinbase_bytes.len() / 2;
        }

        let coinbase_prefix = coinbase_bytes[..split_point].to_vec();
        let coinbase_suffix = coinbase_bytes[split_point..].to_vec();

        // Calculate merkle path for transactions
        // Merkle path is the list of sibling hashes needed to compute merkle root from coinbase
        let mut merkle_path = Vec::new();

        if template.transactions.len() > 1 {
            // Calculate transaction hashes (double SHA256)
            let mut tx_hashes = Vec::new();
            for tx in template.transactions.iter() {
                let tx_bytes = self.serialize_transaction(tx);
                let hash1 = Sha256::digest(&tx_bytes);
                let hash2 = Sha256::digest(hash1);
                let mut tx_hash = [0u8; 32];
                tx_hash.copy_from_slice(&hash2);
                tx_hashes.push(tx_hash);
            }

            // Build merkle tree and extract path from coinbase (index 0) to root
            // Track coinbase position through tree levels
            let mut level = tx_hashes;
            let mut coinbase_pos = 0; // Coinbase is always at index 0 in first level

            while level.len() > 1 {
                let mut next_level = Vec::new();
                let mut sibling_hash: Option<Hash> = None;

                // Process pairs
                for i in (0..level.len()).step_by(2) {
                    if i + 1 < level.len() {
                        // Pair of hashes - combine and hash
                        let mut combined = level[i].to_vec();
                        combined.extend_from_slice(&level[i + 1]);
                        let hash1 = Sha256::digest(&combined);
                        let hash2 = Sha256::digest(hash1);
                        let mut parent_hash = [0u8; 32];
                        parent_hash.copy_from_slice(&hash2);
                        next_level.push(parent_hash);

                        // Track coinbase's sibling
                        let pair_index = i / 2;
                        if coinbase_pos == i {
                            // Coinbase is first in pair, sibling is second
                            sibling_hash = Some(level[i + 1]);
                            coinbase_pos = pair_index;
                        } else if coinbase_pos == i + 1 {
                            // Coinbase is second in pair, sibling is first
                            sibling_hash = Some(level[i]);
                            coinbase_pos = pair_index;
                        } else if coinbase_pos == pair_index {
                            // Coinbase is in this pair's parent, no sibling at this level
                        }
                    } else {
                        // Odd one out - duplicate and hash
                        let mut combined = level[i].to_vec();
                        combined.extend_from_slice(&level[i]);
                        let hash1 = Sha256::digest(&combined);
                        let hash2 = Sha256::digest(hash1);
                        let mut parent_hash = [0u8; 32];
                        parent_hash.copy_from_slice(&hash2);
                        next_level.push(parent_hash);

                        // If coinbase is the odd one, no sibling
                        let pair_index = i / 2;
                        if coinbase_pos == i {
                            coinbase_pos = pair_index;
                            // No sibling when duplicated
                        }
                    }
                }

                // Add sibling to path if found
                if let Some(sibling) = sibling_hash {
                    merkle_path.push(sibling);
                }

                level = next_level;
            }
        }

        (coinbase_prefix, coinbase_suffix, merkle_path)
    }

    /// Serialize transaction for hashing (matches consensus layer format)
    pub fn serialize_transaction(&self, tx: &blvm_protocol::Transaction) -> Vec<u8> {
        let mut data = Vec::new();

        // Version (4 bytes, little-endian)
        data.extend_from_slice(&(tx.version as u32).to_le_bytes());

        // Input count (varint)
        data.extend_from_slice(&self.encode_varint(tx.inputs.len() as u64));

        // Inputs
        for input in &tx.inputs {
            // Previous output hash (32 bytes)
            data.extend_from_slice(&input.prevout.hash);
            // Previous output index (4 bytes, little-endian)
            data.extend_from_slice(&input.prevout.index.to_le_bytes());
            // Script length (varint)
            data.extend_from_slice(&self.encode_varint(input.script_sig.len() as u64));
            // Script
            data.extend_from_slice(&input.script_sig);
            // Sequence (4 bytes, little-endian)
            data.extend_from_slice(&(input.sequence as u32).to_le_bytes());
        }

        // Output count (varint)
        data.extend_from_slice(&self.encode_varint(tx.outputs.len() as u64));

        // Outputs
        for output in &tx.outputs {
            // Value (8 bytes, little-endian)
            data.extend_from_slice(&output.value.to_le_bytes());
            // Script length (varint)
            data.extend_from_slice(&self.encode_varint(output.script_pubkey.len() as u64));
            // Script
            data.extend_from_slice(&output.script_pubkey);
        }

        // Lock time (4 bytes, little-endian)
        data.extend_from_slice(&(tx.lock_time as u32).to_le_bytes());

        data
    }

    /// Encode varint (variable-length integer)
    pub fn encode_varint(&self, value: u64) -> Vec<u8> {
        let mut result = Vec::new();
        if value < 0xfd {
            result.push(value as u8);
        } else if value <= 0xffff {
            result.push(0xfd);
            result.extend_from_slice(&(value as u16).to_le_bytes());
        } else if value <= 0xffffffff {
            result.push(0xfe);
            result.extend_from_slice(&(value as u32).to_le_bytes());
        } else {
            result.push(0xff);
            result.extend_from_slice(&value.to_le_bytes());
        }
        result
    }

    /// Read varint from bytes
    pub fn read_varint(&self, data: &[u8]) -> (u64, usize) {
        if data.is_empty() {
            return (0, 0);
        }
        match data[0] {
            n if n < 0xfd => (n as u64, 1),
            0xfd => {
                if data.len() < 3 {
                    return (0, 0);
                }
                let value = u16::from_le_bytes([data[1], data[2]]);
                (value as u64, 3)
            }
            0xfe => {
                if data.len() < 5 {
                    return (0, 0);
                }
                let mut bytes = [0u8; 4];
                bytes.copy_from_slice(&data[1..5]);
                let value = u32::from_le_bytes(bytes);
                (value as u64, 5)
            }
            0xff => {
                if data.len() < 9 {
                    return (0, 0);
                }
                let mut bytes = [0u8; 8];
                bytes.copy_from_slice(&data[1..9]);
                let value = u64::from_le_bytes(bytes);
                (value, 9)
            }
            _ => (0, 0),
        }
    }

    /// Handle incoming Stratum V2 message
    pub async fn handle_message(
        &self,
        data: Vec<u8>,
        endpoint: String,
    ) -> Result<Vec<u8>, StratumV2Error> {
        use crate::messages::*;
        use crate::protocol::decode_incoming;

        let (tag, payload, official) = decode_incoming(&data)?;

        // Deserialize message based on tag
        let response_bytes = match tag {
            message_types::SETUP_CONNECTION => {
                let msg: SetupConnectionMessage = SetupConnectionMessage::from_bytes(&payload)?;
                match self.handle_setup_connection(msg, &endpoint).await {
                    Ok(response) => {
                        let response_payload = response.to_bytes()?;
                        let mut encoder = crate::protocol::TlvEncoder::new();
                        encoder.encode(response.message_type(), &response_payload)?
                    }
                    Err(e) => {
                        // Return error response
                        let error_msg = crate::messages::SetupConnectionErrorMessage {
                            error_code: 1, // Setup failed
                            error_message: format!("Setup connection failed: {e}"),
                        };
                        let response_payload = error_msg.to_bytes()?;
                        let mut encoder = crate::protocol::TlvEncoder::new();
                        encoder.encode(error_msg.message_type(), &response_payload)?
                    }
                }
            }
            message_types::OPEN_MINING_CHANNEL => {
                let msg: OpenMiningChannelMessage = OpenMiningChannelMessage::from_bytes(&payload)?;
                match self.handle_open_channel(&endpoint, msg.clone()).await {
                    Ok(response) => {
                        let response_payload = response.to_bytes()?;
                        let mut encoder = crate::protocol::TlvEncoder::new();
                        encoder.encode(response.message_type(), &response_payload)?
                    }
                    Err(e) => {
                        // Return error response
                        let error_msg = crate::messages::OpenMiningChannelErrorMessage {
                            request_id: msg.request_id,
                            error_code: 2, // Channel open failed
                            error_message: format!("Failed to open channel: {e}"),
                        };
                        let response_payload = error_msg.to_bytes()?;
                        let mut encoder = crate::protocol::TlvEncoder::new();
                        encoder.encode(error_msg.message_type(), &response_payload)?
                    }
                }
            }
            message_types::SUBMIT_SHARES => {
                let msg: SubmitSharesMessage = SubmitSharesMessage::from_bytes(&payload)?;
                match self.handle_submit_shares(&endpoint, msg.clone()).await {
                    Ok(response) => {
                        let response_payload = response.to_bytes()?;
                        let mut encoder = crate::protocol::TlvEncoder::new();
                        encoder.encode(response.message_type(), &response_payload)?
                    }
                    Err(e) => {
                        // Return error response
                        let error_msg = crate::messages::SubmitSharesErrorMessage {
                            channel_id: msg.channel_id,
                            job_id: msg.shares.first().map(|s| s.job_id).unwrap_or(0),
                            error_code: 3, // Share submission failed
                            error_message: format!("Failed to process shares: {e}"),
                        };
                        let response_payload = error_msg.to_bytes()?;
                        let mut encoder = crate::protocol::TlvEncoder::new();
                        encoder.encode(error_msg.message_type(), &response_payload)?
                    }
                }
            }
            message_types::ALLOCATE_MINING_JOB_TOKEN => {
                let msg = AllocateMiningJobTokenMessage::from_bytes(&payload)?;
                let token = self.jd.write().await.allocate_token(&endpoint);
                let ok = AllocateMiningJobTokenSuccessMessage {
                    request_id: msg.request_id,
                    mining_job_token: token,
                };
                let mut encoder = crate::protocol::TlvEncoder::new();
                encoder.encode(ok.message_type(), &ok.to_bytes()?)?
            }
            message_types::DECLARE_MINING_JOB => {
                let msg = DeclareMiningJobMessage::from_bytes(&payload)?;
                self.handle_declare_mining_job(msg, &endpoint).await?
            }
            message_types::PROVIDE_MISSING_TRANSACTIONS_SUCCESS => {
                let msg = ProvideMissingTransactionsSuccessMessage::from_bytes(&payload)?;
                self.handle_provide_missing_success(msg, &endpoint).await?
            }
            _ => {
                return Err(StratumV2Error::ProtocolError(format!(
                    "Unknown message type: {tag}"
                )));
            }
        };

        let _ = official;
        Ok(response_bytes)
    }

    /// Handle Setup Connection message (pub for tests)
    pub async fn handle_setup_connection(
        &self,
        msg: crate::messages::SetupConnectionMessage,
        endpoint: &str,
    ) -> Result<crate::messages::SetupConnectionSuccessMessage, StratumV2Error> {
        // Validate protocol version
        if msg.protocol_version != 2 {
            return Err(StratumV2Error::ProtocolError(format!(
                "Unsupported protocol version: {}. Only version 2 is supported.",
                msg.protocol_version
            )));
        }

        let mut pool = self.pool.write().await;
        pool.register_miner(endpoint.to_string());

        Ok(crate::messages::SetupConnectionSuccessMessage {
            supported_versions: vec![2], // Stratum V2
            capabilities: vec!["mining".to_string()],
        })
    }

    /// Official SV2 JD: resolve txids from the node mempool. Unknown → ProvideMissing.
    /// Accepted declarations are handed to `get_block_template_declared` (sibling node).
    pub async fn handle_declare_mining_job(
        &self,
        msg: crate::messages::DeclareMiningJobMessage,
        endpoint: &str,
    ) -> Result<Vec<u8>, StratumV2Error> {
        use crate::messages::*;
        {
            let jd = self.jd.read().await;
            if !jd.token_ok(&msg.mining_job_token, endpoint) {
                let err = DeclareMiningJobErrorMessage {
                    request_id: msg.request_id,
                    error_code: 1,
                    error_message: "unknown mining_job_token".into(),
                };
                let mut encoder = crate::protocol::TlvEncoder::new();
                return encoder.encode(err.message_type(), &err.to_bytes()?);
            }
        }
        if msg.tx_id_list.len() > crate::jd::MAX_DECLARED_TXIDS {
            let err = DeclareMiningJobErrorMessage {
                request_id: msg.request_id,
                error_code: 3,
                error_message: "declared txid list is too long".into(),
            };
            let mut encoder = crate::protocol::TlvEncoder::new();
            return encoder.encode(err.message_type(), &err.to_bytes()?);
        }
        let mut missing = Vec::new();
        for (i, txid) in msg.tx_id_list.iter().enumerate() {
            match self.node_api.get_mempool_transaction(txid).await {
                Ok(Some(_)) => {}
                _ => missing.push(i as u16),
            }
        }
        let accepted = {
            let mut jd = self.jd.write().await;
            if !jd.begin_declare(
                msg.request_id,
                msg.mining_job_token,
                endpoint.to_string(),
                msg.tx_id_list,
                missing.clone(),
            ) {
                let err = DeclareMiningJobErrorMessage {
                    request_id: msg.request_id,
                    error_code: 3,
                    error_message: "too many job declarations".into(),
                };
                let mut encoder = crate::protocol::TlvEncoder::new();
                return encoder.encode(err.message_type(), &err.to_bytes()?);
            }
            if missing.is_empty() {
                jd.accept(endpoint, msg.request_id)
            } else {
                None
            }
        };
        if let Some(ids) = accepted {
            self.apply_owner_declaration(endpoint, ids).await;
        }
        if missing.is_empty() {
            let ok = DeclareMiningJobSuccessMessage {
                request_id: msg.request_id,
            };
            let mut encoder = crate::protocol::TlvEncoder::new();
            encoder.encode(ok.message_type(), &ok.to_bytes()?)
        } else {
            let miss = ProvideMissingTransactionsMessage {
                request_id: msg.request_id,
                unknown_tx_position_list: missing,
            };
            let mut encoder = crate::protocol::TlvEncoder::new();
            encoder.encode(miss.message_type(), &miss.to_bytes()?)
        }
    }

    pub async fn handle_provide_missing_success(
        &self,
        msg: crate::messages::ProvideMissingTransactionsSuccessMessage,
        endpoint: &str,
    ) -> Result<Vec<u8>, StratumV2Error> {
        use crate::messages::*;
        let matches = {
            let jd = self.jd.read().await;
            match jd.pending(endpoint, msg.request_id) {
                Some(p) if p.owner == endpoint => {
                    JobDeclarationState::provided_matches(p, &msg.transaction_list)
                }
                _ => {
                    let err = DeclareMiningJobErrorMessage {
                        request_id: msg.request_id,
                        error_code: 2,
                        error_message: "no pending declare for this connection".into(),
                    };
                    let mut encoder = crate::protocol::TlvEncoder::new();
                    return encoder.encode(err.message_type(), &err.to_bytes()?);
                }
            }
        };
        if !matches {
            let err = DeclareMiningJobErrorMessage {
                request_id: msg.request_id,
                error_code: 3,
                error_message: "provided txs do not match declared txids".into(),
            };
            let mut encoder = crate::protocol::TlvEncoder::new();
            return encoder.encode(err.message_type(), &err.to_bytes()?);
        }
        for raw in &msg.transaction_list {
            let parsed = blvm_protocol::serialization::deserialize_transaction_with_witness(raw);
            let (tx, witnesses) = match parsed {
                Ok((tx, witnesses, consumed)) if consumed == raw.len() => (tx, witnesses),
                _ => {
                    let err = DeclareMiningJobErrorMessage {
                        request_id: msg.request_id,
                        error_code: 3,
                        error_message: "provided txs do not match declared txids".into(),
                    };
                    let mut encoder = crate::protocol::TlvEncoder::new();
                    return encoder.encode(err.message_type(), &err.to_bytes()?);
                }
            };
            if let Err(e) = self
                .node_api
                .submit_mempool_transaction(tx, Some(witnesses))
                .await
            {
                let err = DeclareMiningJobErrorMessage {
                    request_id: msg.request_id,
                    error_code: 3,
                    error_message: format!("provided txs rejected by mempool: {e}"),
                };
                let mut encoder = crate::protocol::TlvEncoder::new();
                return encoder.encode(err.message_type(), &err.to_bytes()?);
            }
        }
        let accepted = {
            let mut jd = self.jd.write().await;
            let still = match jd.pending(endpoint, msg.request_id) {
                Some(p) if p.owner == endpoint => {
                    JobDeclarationState::provided_matches(p, &msg.transaction_list)
                }
                _ => false,
            };
            if !still {
                let err = DeclareMiningJobErrorMessage {
                    request_id: msg.request_id,
                    error_code: 2,
                    error_message: "no pending declare for this connection".into(),
                };
                let mut encoder = crate::protocol::TlvEncoder::new();
                return encoder.encode(err.message_type(), &err.to_bytes()?);
            }
            jd.mark_provided(endpoint, msg.request_id);
            jd.accept(endpoint, msg.request_id)
        };
        if let Some(ids) = accepted {
            self.apply_owner_declaration(endpoint, ids).await;
        }
        let ok = DeclareMiningJobSuccessMessage {
            request_id: msg.request_id,
        };
        let mut encoder = crate::protocol::TlvEncoder::new();
        encoder.encode(ok.message_type(), &ok.to_bytes()?)
    }

    /// Handle Open Mining Channel message (pub for tests)
    pub async fn handle_open_channel(
        &self,
        endpoint: &str,
        msg: crate::messages::OpenMiningChannelMessage,
    ) -> Result<crate::messages::OpenMiningChannelSuccessMessage, StratumV2Error> {
        let mut pool = self.pool.write().await;
        let target = pool.open_channel(endpoint, msg.channel_id, msg.min_difficulty)?;

        Ok(crate::messages::OpenMiningChannelSuccessMessage {
            channel_id: msg.channel_id,
            request_id: msg.request_id,
            target,
            max_jobs: 10,
        })
    }

    /// Handle Submit Shares message (pub for tests)
    pub async fn handle_submit_shares(
        &self,
        endpoint: &str,
        msg: crate::messages::SubmitSharesMessage,
    ) -> Result<crate::messages::SubmitSharesSuccessMessage, StratumV2Error> {
        use crate::pool::ShareData;

        let mut pool = self.pool.write().await;

        // Process each share
        let mut last_job_id = 0;

        for share in msg.shares {
            let share_data = ShareData {
                channel_id: share.channel_id,
                job_id: share.job_id,
                nonce: share.nonce,
                version: share.version,
                merkle_root: share.merkle_root,
            };

            let (is_valid_share, is_valid_block) =
                pool.handle_share(endpoint, share_data.clone())?;

            if is_valid_share
                && !pool.endpoint_is_banned(endpoint)
                && let Some(share_hash) = pool.get_share_hash(endpoint, &share_data)
            {
                let snap = pool.commons_snapshot_id().map(|s| s.to_string());
                let height = self.node_api.get_block_height().await.unwrap_or(0);
                if let Err(e) = self
                    .template_generator
                    .submit_commons_share(endpoint, &share_hash, snap.as_deref(), height)
                    .await
                {
                    warn!("commons_submit_share: {e}");
                }
            }

            if is_valid_block {
                // Submit the job's block. A later template would drop an honest find.
                if let Some(template) = pool.block_for_job(share_data.job_id).cloned() {
                    let block = self.reconstruct_block_from_share(&template, &share_data);
                    match self.submit_block_from_share(&template, &share_data).await {
                        Ok(blvm_node::module::traits::SubmitBlockResult::Accepted) => {
                            let snap = pool.commons_snapshot_id().map(|s| s.to_string());
                            if let Err(e) = self
                                .template_generator
                                .credit_commons_find(&block, snap.as_deref(), Some(endpoint))
                                .await
                            {
                                warn!("commons_credit_find: {e}");
                            }
                            // When DATUM is loaded (pool mode), submit to pool.
                            // A missing DATUM call does not undo the node accept.
                            // Decision: docs/decisions/datum-submit-pow-not-bind.md
                            let block_bytes = bincode::serialize(&block).unwrap_or_default();
                            if let Err(e) = self
                                .node_api
                                .call_module(Some("datum"), "submit_pow", block_bytes)
                                .await
                            {
                                debug!(
                                    "DATUM submit_pow not available or failed: {} (ok if solo mining)",
                                    e
                                );
                            }
                        }
                        Ok(_) => {}
                        Err(e) => warn!("Failed to submit block: {}", e),
                    }
                }
            }

            last_job_id = share.job_id;
        }

        // Cleanup old jobs periodically
        pool.cleanup_old_jobs();

        Ok(crate::messages::SubmitSharesSuccessMessage {
            channel_id: msg.channel_id,
            last_job_id,
        })
    }

    /// Reconstruct block from template and share data
    fn reconstruct_block_from_share(
        &self,
        template: &blvm_protocol::Block,
        share: &crate::pool::ShareData,
    ) -> blvm_protocol::Block {
        use blvm_protocol::Block;

        let mut header = template.header.clone();
        header.version = share.version;
        header.merkle_root = share.merkle_root;
        header.nonce = share.nonce as u64;

        Block {
            header,
            transactions: template.transactions.clone(),
        }
    }

    /// Submit a valid block to the node
    async fn submit_block_from_share(
        &self,
        template: &blvm_protocol::Block,
        share: &crate::pool::ShareData,
    ) -> Result<blvm_node::module::traits::SubmitBlockResult, StratumV2Error> {
        let block = self.reconstruct_block_from_share(template, share);

        // Submit to node
        match self.node_api.submit_block(block).await {
            Ok(result) => {
                match &result {
                    blvm_node::module::traits::SubmitBlockResult::Accepted => {
                        info!("Block submitted and accepted by node");
                        if self.template_generator.from_gridpool()
                            && let Err(e) = self
                                .node_api
                                .call_module(
                                    Some("blvm-gridpool"),
                                    "gridpool_note_payment",
                                    b"{}".to_vec(),
                                )
                                .await
                        {
                            warn!("gridpool_note_payment: {e}");
                        }
                    }
                    blvm_node::module::traits::SubmitBlockResult::Rejected(reason) => {
                        warn!("Block submitted but rejected: {}", reason);
                    }
                    blvm_node::module::traits::SubmitBlockResult::Duplicate => {
                        debug!("Block already known to node");
                    }
                }
                Ok(result)
            }
            Err(e) => Err(StratumV2Error::ServerError(format!(
                "Failed to submit block: {e}"
            ))),
        }
    }

    /// Get mining pool statistics
    pub async fn get_pool_stats(&self) -> PoolStats {
        let pool = self.pool.read().await;
        PoolStats {
            miner_count: pool.miners.len(),
            total_shares: pool.miners.values().map(|m| m.stats.total_shares).sum(),
            accepted_shares: pool.miners.values().map(|m| m.stats.accepted_shares).sum(),
            rejected_shares: pool.miners.values().map(|m| m.stats.rejected_shares).sum(),
        }
    }

    /// Get pool reference for cleanup operations
    /// Clean up disconnected miners.
    pub async fn cleanup_and_publish_disconnected(&self, timeout_seconds: u64) {
        let mut pool = self.pool.write().await;
        pool.cleanup_disconnected_miners(timeout_seconds);
    }

    pub fn get_pool(&self) -> Arc<RwLock<StratumV2Pool>> {
        Arc::clone(&self.pool)
    }

    pub fn template_generator(&self) -> &BlockTemplateGenerator {
        &self.template_generator
    }

    /// Register StratumV2ModuleAPI with the node for merge-mining integration.
    pub async fn register_module_api(
        &self,
        node_api: &dyn NodeAPI,
    ) -> Result<(), crate::error::StratumV2Error> {
        let stratum_api = Arc::new(crate::module_api::StratumV2ModuleAPI::new(Arc::clone(
            &self.pool,
        )));
        node_api
            .register_module_api(stratum_api)
            .await
            .map_err(|e| {
                crate::error::StratumV2Error::ServerError(format!(
                    "Failed to register ModuleAPI: {e}"
                ))
            })
    }
}

/// Mining pool statistics
#[derive(Debug, Clone)]
pub struct PoolStats {
    pub miner_count: usize,
    pub total_shares: u64,
    pub accepted_shares: u64,
    pub rejected_shares: u64,
}

#[cfg(test)]
mod admit_tests {
    use super::admit_miner;

    #[test]
    fn default_cap_stops_at_one_hundred() {
        assert!(admit_miner(99, 100));
        assert!(!admit_miner(100, 100));
    }

    #[test]
    fn cap_of_one_accepts_the_first_and_refuses_the_second() {
        assert!(admit_miner(0, 1));
        assert!(!admit_miner(1, 1));
    }
}
