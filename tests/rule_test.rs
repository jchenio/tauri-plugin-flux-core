use tauri_plugin_flux_core::{Result, failed_resp};

mod common;

#[tokio::test]
async fn flux_core_rule_list() -> Result<()> {
    let flux_core = common::flux_core();
    let rules = flux_core.get_rules().await?;
    println!("{:?}", rules.rules);
    Ok(())
}

#[tokio::test]
async fn flux_core_rule_providers() -> Result<()> {
    let flux_core = common::flux_core();
    let providers = flux_core.get_rule_providers().await?;
    println!("{:?}", providers.providers);
    Ok(())
}

#[tokio::test]
async fn flux_core_rule_update_provider() -> Result<()> {
    let flux_core = common::flux_core();
    let providers = flux_core.get_rule_providers().await?;
    let provider_name = providers
        .providers
        .keys()
        .next()
        .ok_or(failed_resp!("no rule provider"))?;
    println!("update rule provider: {}", provider_name);
    flux_core.update_rule_provider(provider_name).await?;
    Ok(())
}
