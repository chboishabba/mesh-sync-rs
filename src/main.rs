use anyhow::{Context, Result};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::{path::PathBuf, time::Duration};
use tracing::{error, info, warn};

const PEER_TIMEOUT: Duration = Duration::from_secs(5);
const SUPA_TIMEOUT: Duration = Duration::from_secs(10);
const LOCAL_API: &str = "http://127.0.0.1:7780";

#[derive(Debug, Deserialize)]
struct PeerList {
    peers: Vec<Peer>,
}

#[derive(Debug, Deserialize)]
struct Peer {
    address: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
struct MeshLogs {
    logs: Vec<serde_json::Value>,
}

#[derive(Debug, Serialize)]
struct SupaRow {
    node: String,
    fields: serde_json::Value,
    ts: u64,
}

fn client(timeout: Duration) -> Client {
    Client::builder()
        .connect_timeout(timeout)
        .timeout(timeout)
        .build()
        .expect("http client")
}

async fn get_peers(http: &Client) -> Result<Vec<String>> {
    let resp: PeerList = http
        .get(format!("{LOCAL_API}/mesh/peers"))
        .send()
        .await?
        .json()
        .await?;
    Ok(resp
        .peers
        .into_iter()
        .filter_map(|p| p.address.map(|a| format!("http://{}:7780", a)))
        .collect())
}

async fn pull_logs(http: &Client, peer: &str) -> Result<Vec<serde_json::Value>> {
    let resp: MeshLogs = http
        .get(format!("{peer}/mesh/logs"))
        .send()
        .await?
        .json()
        .await?;
    Ok(resp.logs)
}

async fn push_log(http: &Client, peer: &str, log: &serde_json::Value) -> Result<()> {
    http.post(format!("{peer}/mesh/logs"))
        .json(log)
        .send()
        .await?;
    Ok(())
}

async fn sync_peer(http: &Client, peer: &str, local_logs: &[serde_json::Value]) -> (usize, usize) {
    let pulled = match pull_logs(http, peer).await {
        Ok(logs) => {
            info!(peer, count = logs.len(), "pulled");
            logs.len()
        }
        Err(e) => {
            warn!(peer, err = %e, "pull failed");
            0
        }
    };

    let mut pushed = 0;
    for log in local_logs {
        match push_log(http, peer, log).await {
            Ok(_) => pushed += 1,
            Err(_) => break, // peer down, stop pushing
        }
    }
    if pushed > 0 {
        info!(peer, pushed, "pushed");
    }
    (pulled, pushed)
}

async fn sync_supabase(http: &Client, logs: &[serde_json::Value]) -> Result<usize> {
    let key_path = dirs();
    let key = tokio::fs::read_to_string(key_path.join("supabase-anon-key"))
        .await
        .context("no supabase key")?;
    let key = key.trim();
    let url = "https://aesruozmcbvtutpoyaze.supabase.co/rest/v1/mesh_logs";
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64;

    let mut count = 0;
    for log in logs {
        let row = SupaRow {
            node: "self-hosted".into(),
            fields: log.clone(),
            ts,
        };
        match http
            .post(url)
            .header("apikey", key)
            .header("Authorization", format!("Bearer {key}"))
            .header("Prefer", "return=minimal")
            .json(&row)
            .send()
            .await
        {
            Ok(_) => count += 1,
            Err(e) => {
                warn!(err = %e, "supabase push failed");
                break;
            }
        }
    }
    Ok(count)
}

fn dirs() -> PathBuf {
    dirs::home_dir().unwrap().join(".solfunmeme")
}

fn load_local_logs() -> Vec<serde_json::Value> {
    let dir = dirs().join("mesh-logs");
    let mut logs = Vec::new();
    if let Ok(entries) = std::fs::read_dir(&dir) {
        for entry in entries.flatten() {
            if entry.path().extension().map_or(false, |e| e == "json") {
                if let Ok(data) = std::fs::read_to_string(entry.path()) {
                    if let Ok(v) = serde_json::from_str(&data) {
                        logs.push(v);
                    }
                }
            }
        }
    }
    logs
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();
    info!("mesh-sync starting");

    let peer_http = client(PEER_TIMEOUT);
    let supa_http = client(SUPA_TIMEOUT);
    let local_logs = load_local_logs();
    info!(local = local_logs.len(), "loaded local logs");

    // 1. Get peers
    let peers = match get_peers(&peer_http).await {
        Ok(p) => p,
        Err(e) => {
            error!(err = %e, "failed to get peers");
            vec![]
        }
    };
    info!(peers = peers.len(), "discovered peers");

    // 2. Sync each peer (concurrent, all with timeouts)
    let mut tasks = Vec::new();
    for peer in &peers {
        let http = peer_http.clone();
        let peer = peer.clone();
        let logs = local_logs.clone();
        tasks.push(tokio::spawn(async move {
            sync_peer(&http, &peer, &logs).await
        }));
    }
    let mut total_pulled = 0;
    let mut total_pushed = 0;
    for task in tasks {
        if let Ok((pulled, pushed)) = task.await {
            total_pulled += pulled;
            total_pushed += pushed;
        }
    }

    // 3. Supabase sync
    match sync_supabase(&supa_http, &local_logs).await {
        Ok(n) => info!(count = n, "supabase sync done"),
        Err(e) => warn!(err = %e, "supabase sync skipped"),
    }

    info!(total_pulled, total_pushed, local = local_logs.len(), "mesh-sync complete");
    Ok(())
}
