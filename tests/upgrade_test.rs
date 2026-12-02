use tauri_plugin_flux_core::{Error, Result, models::CoreUpdaterChannel};

mod common;

#[tokio::test]
async fn flux_core_upgrade_geo() -> Result<()> {
    let flux_core = common::flux_core();
    if let Err(err) = flux_core.upgrade_geo().await {
        if let Error::FailedResponse(msg) = err {
            println!("{msg}");
        } else {
            return Err(err);
        }
    }
    Ok(())
}

#[tokio::test]
async fn flux_core_upgrade_ui() -> Result<()> {
    let flux_core = common::flux_core();
    if let Err(err) = flux_core.upgrade_ui().await {
        if let Error::FailedResponse(msg) = err {
            println!("{msg}");
        } else {
            return Err(err);
        }
    }
    Ok(())
}

#[tokio::test]
async fn flux_core_upgrade_core() -> Result<()> {
    let flux_core = common::flux_core();
    if let Err(err) = flux_core.upgrade_core(CoreUpdaterChannel::Auto, false).await {
        if let Error::FailedResponse(msg) = err {
            println!("{msg}");
        } else {
            return Err(err);
        }
    }
    Ok(())
}
