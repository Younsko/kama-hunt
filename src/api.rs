use crate::clues::{Coord, DbiExportFile, Direction};
use crate::storage;
use crate::updater::{self, UpdateInfo};
use serde::{Deserialize, Serialize};
use std::fs;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::Duration;

#[derive(Debug, Clone)]
pub enum ApiCommand {
    SyncCluesExport {
        api_base_url: String,
    },
    WorldGraphSolve {
        api_base_url: String,
        start: Coord,
        direction: Direction,
        clue_id: i32,
        clue_name_fr: String,
    },
    CheckUpdate,
    InstallUpdate {
        info: UpdateInfo,
    },
}

#[derive(Debug, Clone)]
pub enum ApiEvent {
    SyncStarted,
    SyncSucceeded {
        export: DbiExportFile,
    },
    SyncFailed {
        error: String,
    },
    WorldGraphResult {
        clue_name_fr: String,
        direction: Direction,
        start: Coord,
        found: bool,
        target: Option<Coord>,
        distance: Option<i32>,
    },
    WorldGraphError {
        error: String,
    },
    UpdateAvailable(UpdateInfo),
    UpToDate,
    UpdateError(String),
    UpdateInstalledReadyToRestart,
}

#[derive(Serialize)]
struct FindNextCluePayload<'a> {
    start: FindNodeAtPositionPayload<'a>,
    direction: &'a str,
    #[serde(rename = "clueId")]
    clue_id: i32,
}

#[derive(Serialize)]
struct FindNodeAtPositionPayload<'a> {
    search: &'a str,
    position: Coord,
}

#[derive(Deserialize)]
struct FindNextMapApiResponse {
    found: bool,
    map: Option<ApiMapNode>,
    distance: Option<i32>,
}

#[derive(Deserialize)]
struct ApiMapNode {
    #[serde(rename = "mapPosition")]
    map_position: Option<Coord>,
}

pub struct ApiWorker {
    tx: Sender<ApiCommand>,
    rx: Receiver<ApiEvent>,
}

impl ApiWorker {
    pub fn spawn() -> Self {
        let (cmd_tx, cmd_rx) = mpsc::channel::<ApiCommand>();
        let (evt_tx, evt_rx) = mpsc::channel::<ApiEvent>();

        thread::spawn(move || {
            let agent = ureq::AgentBuilder::new()
                .timeout_connect(Duration::from_secs(6))
                .timeout_read(Duration::from_secs(20))
                .user_agent("kama-hunt/0.2 (Dofus 3 Overlay)")
                .build();

            while let Ok(cmd) = cmd_rx.recv() {
                match cmd {
                    ApiCommand::SyncCluesExport { api_base_url } => {
                        let _ = evt_tx.send(ApiEvent::SyncStarted);
                        let url = format!(
                            "{}/treasure-solver/clues/export",
                            api_base_url.trim_end_matches('/')
                        );
                        match agent.get(&url).set("Accept", "application/json").call() {
                            Ok(resp) => match resp.into_string() {
                                Ok(body) => match serde_json::from_str::<DbiExportFile>(&body) {
                                    Ok(export) => {
                                        let cache_path = storage::clues_cache_path();
                                        let _ = fs::write(cache_path, &body);
                                        let _ = evt_tx.send(ApiEvent::SyncSucceeded { export });
                                    }
                                    Err(e) => {
                                        let _ = evt_tx.send(ApiEvent::SyncFailed {
                                            error: format!("JSON invalide: {}", e),
                                        });
                                    }
                                },
                                Err(e) => {
                                    let _ = evt_tx.send(ApiEvent::SyncFailed {
                                        error: format!("Lecture réponse échouée: {}", e),
                                    });
                                }
                            },
                            Err(e) => {
                                let _ = evt_tx.send(ApiEvent::SyncFailed {
                                    error: format!("Erreur réseau DBI: {}", e),
                                });
                            }
                        }
                    }
                    ApiCommand::WorldGraphSolve {
                        api_base_url,
                        start,
                        direction,
                        clue_id,
                        clue_name_fr,
                    } => {
                        let url = format!(
                            "{}/treasure-solver/find-next-clue",
                            api_base_url.trim_end_matches('/')
                        );
                        let payload = FindNextCluePayload {
                            start: FindNodeAtPositionPayload {
                                search: "at-position",
                                position: start,
                            },
                            direction: direction.api_name(),
                            clue_id,
                        };
                        let body = match serde_json::to_string(&payload) {
                            Ok(s) => s,
                            Err(e) => {
                                let _ = evt_tx.send(ApiEvent::WorldGraphError {
                                    error: e.to_string(),
                                });
                                continue;
                            }
                        };
                        match agent
                            .post(&url)
                            .set("Accept", "application/json")
                            .set("Content-Type", "application/json")
                            .send_string(&body)
                        {
                            Ok(resp) => match resp.into_string() {
                                Ok(text) => match serde_json::from_str::<FindNextMapApiResponse>(&text) {
                                    Ok(parsed) => {
                                        let target = parsed
                                            .map
                                            .and_then(|m| m.map_position);
                                        let _ = evt_tx.send(ApiEvent::WorldGraphResult {
                                            clue_name_fr,
                                            direction,
                                            start,
                                            found: parsed.found,
                                            target,
                                            distance: parsed.distance,
                                        });
                                    }
                                    Err(e) => {
                                        let _ = evt_tx.send(ApiEvent::WorldGraphError {
                                            error: format!("Réponse WorldGraph invalide: {}", e),
                                        });
                                    }
                                },
                                Err(e) => {
                                    let _ = evt_tx.send(ApiEvent::WorldGraphError {
                                        error: e.to_string(),
                                    });
                                }
                            },
                            Err(e) => {
                                let _ = evt_tx.send(ApiEvent::WorldGraphError {
                                    error: format!("WorldGraph indisponible: {}", e),
                                });
                            }
                        }
                    }
                    ApiCommand::CheckUpdate => {
                        match updater::check_latest_release(&agent) {
                            Ok(Some(info)) => {
                                let _ = evt_tx.send(ApiEvent::UpdateAvailable(info));
                            }
                            Ok(None) => {
                                let _ = evt_tx.send(ApiEvent::UpToDate);
                            }
                            Err(e) => {
                                let _ = evt_tx.send(ApiEvent::UpdateError(e));
                            }
                        }
                    }
                    ApiCommand::InstallUpdate { info } => {
                        match updater::download_and_install_update(&agent, &info) {
                            Ok(_) => {
                                let _ = evt_tx.send(ApiEvent::UpdateInstalledReadyToRestart);
                            }
                            Err(e) => {
                                let _ = evt_tx.send(ApiEvent::UpdateError(e));
                            }
                        }
                    }
                }
            }
        });

        Self {
            tx: cmd_tx,
            rx: evt_rx,
        }
    }

    pub fn send(&self, cmd: ApiCommand) {
        let _ = self.tx.send(cmd);
    }

    pub fn poll_events(&self) -> Vec<ApiEvent> {
        let mut events = Vec::new();
        while let Ok(evt) = self.rx.try_recv() {
            events.push(evt);
        }
        events
    }
}
