use std::{fmt::Debug, time::Duration};

use tauri_plugin_flux_core::{
    Result,
    models::{Connections, Log, LogLevel, Memory, Traffic},
};

mod common;

fn handle_message<T: Debug + serde::de::DeserializeOwned>(data: Vec<u8>) {
    match String::from_utf8(data) {
        // non-JSON frames (error strings) arrive JSON-encoded; unwrap them first
        Ok(text) => {
            let text = serde_json::from_str::<String>(&text).unwrap_or(text);
            if text.starts_with("Websocket error") || text.starts_with("websocket error") {
                println!("received error: {text}");
            } else {
                match serde_json::from_str::<T>(&text) {
                    Ok(data) => println!("{data:?}"),
                    Err(error) => println!("failed to parse websocket payload: {error}; payload={text}"),
                }
            }
        }
        Err(error) => println!("failed to decode websocket payload: {error}"),
    }
}

#[tokio::test]
async fn flux_core_websocket_memory() -> Result<()> {
    let flux_core = common::flux_core();
    let websocket_id = flux_core
        .ws_memory(move |data| {
            handle_message::<Memory>(data);
        })
        .await?;
    println!("WebSocket ID: {websocket_id}");
    tokio::time::sleep(Duration::from_millis(5000)).await;
    flux_core.disconnect(websocket_id, Some(0)).await?;
    for i in 0..10 {
        println!("check connection exist {i}");
        let manager = flux_core.connection_manager.clone();
        if !manager.0.contains_key(&websocket_id) {
            println!("connection exist");
            break;
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
    tokio::time::sleep(Duration::from_secs(3)).await;
    Ok(())
}

#[tokio::test]
async fn flux_core_websocket_traffic() -> Result<()> {
    let flux_core = common::flux_core();
    let websocket_id = flux_core
        .ws_traffic(move |data| {
            if let Ok(traffic) = serde_json::from_str::<Traffic>(data) {
                println!("{traffic:?}");
            }
        })
        .await?;
    println!("WebSocket ID: {websocket_id}");
    tokio::time::sleep(Duration::from_millis(5000)).await;
    flux_core.disconnect(websocket_id, Some(0)).await?;
    for i in 0..10 {
        println!("check connection exist {i}");
        let manager = flux_core.connection_manager.clone();
        if !manager.0.contains_key(&websocket_id) {
            println!("connection exist");
            break;
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
    tokio::time::sleep(Duration::from_secs(3)).await;
    Ok(())
}

#[tokio::test]
async fn flux_core_websocket_log() -> Result<()> {
    let flux_core = common::flux_core();
    let websocket_id = flux_core
        .ws_logs(LogLevel::DEBUG, move |data| {
            handle_message::<Log>(data);
        })
        .await?;
    println!("WebSocket ID: {websocket_id}");
    tokio::time::sleep(Duration::from_millis(5000)).await;
    flux_core.disconnect(websocket_id, Some(0)).await?;
    for i in 0..10 {
        println!("check connection exist {i}");
        let manager = flux_core.connection_manager.clone();
        if !manager.0.contains_key(&websocket_id) {
            println!("connection exist");
            break;
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
    tokio::time::sleep(Duration::from_secs(3)).await;
    Ok(())
}

#[tokio::test]
async fn flux_core_websocket_connections() -> Result<()> {
    let flux_core = common::flux_core();
    let websocket_id = flux_core
        .ws_connections(move |data| {
            handle_message::<Connections>(data);
        })
        .await?;
    println!("WebSocket ID: {websocket_id}");
    tokio::time::sleep(Duration::from_millis(5000)).await;
    flux_core.disconnect(websocket_id, Some(0)).await?;
    for i in 0..10 {
        println!("check connection exist {i}");
        let manager = flux_core.connection_manager.clone();
        if !manager.0.contains_key(&websocket_id) {
            println!("connection exist");
            break;
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
    tokio::time::sleep(Duration::from_secs(3)).await;
    Ok(())
}
