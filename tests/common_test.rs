use serde_json::json;
use tauri_plugin_flux_core::{Error, Result, models::ClashMode};

mod common;

#[tokio::test]
async fn switch_protocol() -> Result<()> {
    let flux_core = common::flux_core();
    let version = flux_core.get_version().await?;
    println!("{version:?}");
    flux_core.update_protocol(tauri_plugin_flux_core::models::Protocol::Http)?;
    flux_core.update_external_host(Some("127.0.0.1"));
    flux_core.update_external_port(Some(9097));
    flux_core.update_secret(Some("set-your-secret"));
    let version = flux_core.get_version().await?;
    println!("{version:?}");
    flux_core.update_protocol(tauri_plugin_flux_core::models::Protocol::LocalSocket)?;
    let version = flux_core.get_version().await?;
    println!("{version:?}");
    Ok(())
}

#[tokio::test]
async fn flux_core_common_get_version() -> Result<()> {
    let flux_core = common::flux_core();
    let version = flux_core.get_version().await?;
    println!("{version:?}");
    Ok(())
}

#[tokio::test]
async fn flux_core_common_get_base_config() -> Result<()> {
    let flux_core = common::flux_core();
    let config = flux_core.get_base_config().await?;
    println!("{config:?}");
    Ok(())
}

#[tokio::test]
async fn flux_core_common_patch_base_config() -> Result<()> {
    let flux_core = common::flux_core();
    let mut base_config = flux_core.get_base_config().await?;
    let origin_mode = base_config.mode.clone();
    println!("before changed mode: {}", base_config.mode);

    let next_mode = ClashMode::Global;
    let body = json!({ "mode": next_mode });
    flux_core.patch_base_config(&body).await?;
    base_config = flux_core.get_base_config().await?;
    println!("changed mode: {}", base_config.mode);
    assert_eq!(base_config.mode, next_mode);

    let body = json!({ "mode": origin_mode });
    flux_core.patch_base_config(&body).await?;
    base_config = flux_core.get_base_config().await?;
    println!("reset mode: {}", base_config.mode);
    assert_eq!(base_config.mode, origin_mode);
    Ok(())
}

#[tokio::test]
async fn flux_core_common_update_geo() -> Result<()> {
    let flux_core = common::flux_core();
    if let Err(err) = flux_core.update_geo().await {
        if let Error::FailedResponse(msg) = err {
            println!("{msg}")
        } else {
            return Err(err);
        }
    }
    Ok(())
}

#[tokio::test]
async fn flux_core_common_flush_fakeip() -> Result<()> {
    let flux_core = common::flux_core();
    flux_core.flush_fakeip().await?;
    Ok(())
}

#[tokio::test]
async fn flux_core_common_flush_dns() -> Result<()> {
    let flux_core = common::flux_core();
    flux_core.flush_dns().await?;
    Ok(())
}

// 需要单独测试，避免其他测试时，内核还未完全加载配置文件
#[tokio::test]
async fn reload_config() -> Result<()> {
    let flux_core = common::flux_core();
    flux_core.reload_config(true, "").await?;
    Ok(())
}

// 需要单独测试，避免其他测试时，内核还未完全启动
#[tokio::test]
async fn restart() -> Result<()> {
    let flux_core = common::flux_core();
    flux_core.restart().await?;
    Ok(())
}
