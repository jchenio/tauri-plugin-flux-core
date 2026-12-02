use tauri_plugin_flux_core::{
    Result, failed_resp,
    models::{ProxyType, VehicleType},
};

use crate::common::{TEST_URL, TIMEOUT};

mod common;

#[tokio::test]
async fn flux_core_group_list() -> Result<()> {
    let flux_core = common::flux_core();
    let groups = flux_core.get_groups().await?;
    println!("{groups:?}");
    Ok(())
}

#[tokio::test]
async fn flux_core_group_get_by_name() -> Result<()> {
    let flux_core = common::flux_core();
    let groups = flux_core.get_groups().await?;
    let proxy = groups.proxies.first().ok_or(failed_resp!("no proxies"))?;
    let group = flux_core.get_group_by_name(&proxy.name).await?;
    println!("{group:?}");
    Ok(())
}

#[tokio::test]
async fn flux_core_group_delay() -> Result<()> {
    let flux_core = common::flux_core();
    let groups = flux_core.get_groups().await?;
    let proxy = groups.proxies.first().ok_or(failed_resp!("no proxies"))?;
    let group_name = proxy.name.as_ref();
    let response = flux_core.delay_group(group_name, TEST_URL, TIMEOUT).await?;
    println!("group [{}] delay, {response:#?}", group_name);
    Ok(())
}

#[tokio::test]
async fn flux_core_group_select_node() -> Result<()> {
    let flux_core = common::flux_core();
    let groups = flux_core.get_groups().await?;
    let selector_group = groups
        .proxies
        .iter()
        .find(|i| matches!(i.proxy_type, ProxyType::Selector))
        .ok_or(failed_resp!("not fount selector group"))?;
    #[allow(clippy::unwrap_used)]
    let origin_now = selector_group.now.clone().unwrap();
    println!("[{}], before select: {:?}", selector_group.name, selector_group.now);

    let node = selector_group
        .all
        .as_ref()
        .ok_or(failed_resp!("field `all` is empty"))?
        .iter()
        .find(|i| **i != origin_now)
        .ok_or(failed_resp!("empty node"))?;
    flux_core.select_node_for_group(&selector_group.name, node).await?;
    let groups = flux_core.get_groups().await?;
    let selector_group = groups
        .proxies
        .iter()
        .find(|&i| i.name == selector_group.name)
        .ok_or(failed_resp!("not fount selector group"))?;
    println!("[{}], selected: {:?}", selector_group.name, selector_group.now);

    flux_core.select_node_for_group(&selector_group.name, &origin_now).await?;
    let groups = flux_core.get_groups().await?;
    let selector_group = groups
        .proxies
        .iter()
        .find(|&i| i.name == selector_group.name)
        .ok_or(failed_resp!("not fount selector group"))?;
    println!("[{}], reset selector: {:?}", selector_group.name, selector_group.now);
    Ok(())
}

#[tokio::test]
async fn flux_core_group_unfixed() -> Result<()> {
    let flux_core = common::flux_core();
    let groups = flux_core.get_groups().await?;
    let urlflux_core_group = groups
        .proxies
        .iter()
        .find(|i| matches!(i.proxy_type, ProxyType::URLTest))
        .ok_or(failed_resp!("not fount url test group"))?;
    println!("[{}], before fixed: {:?}", urlflux_core_group.name, urlflux_core_group.fixed);

    let node = urlflux_core_group
        .all
        .as_ref()
        .ok_or(failed_resp!("field `all` is empty"))?
        .iter()
        .next()
        .ok_or(failed_resp!("empty node"))?;
    flux_core.select_node_for_group(&urlflux_core_group.name, node).await?;
    let groups = flux_core.get_groups().await?;
    let urlflux_core_group = groups
        .proxies
        .iter()
        .find(|&i| i.name == urlflux_core_group.name)
        .ok_or(failed_resp!("not fount url test group"))?;
    println!("[{}], fixed: {:?}", urlflux_core_group.name, urlflux_core_group.fixed);

    flux_core.unfixed_proxy(&urlflux_core_group.name).await?;
    let groups = flux_core.get_groups().await?;
    let urlflux_core_group = groups
        .proxies
        .iter()
        .find(|&i| i.name == urlflux_core_group.name)
        .ok_or(failed_resp!("not fount url test group"))?;
    println!("[{}], after unfixed: {:?}", urlflux_core_group.name, urlflux_core_group.fixed);
    Ok(())
}

// group providers
#[tokio::test]
async fn flux_core_group_providers() -> Result<()> {
    let flux_core = common::flux_core();
    let providers = flux_core.get_proxy_providers().await?;
    println!("{:?}", providers.providers);
    Ok(())
}

#[tokio::test]
async fn flux_core_group_get_provider_by_name() -> Result<()> {
    let flux_core = common::flux_core();
    let providers = flux_core.get_proxy_providers().await?;
    let (provider_name, _provider) = providers
        .providers
        .iter()
        .find(|(_name, provider)| matches!(provider.vehicle_type, VehicleType::HTTP | VehicleType::File))
        .ok_or(failed_resp!("not found provider"))?;
    let provider = flux_core.get_proxy_provider_by_name(provider_name).await?;
    println!("provider [{provider:?}]");
    Ok(())
}

#[allow(clippy::unwrap_used)]
#[tokio::test]
async fn flux_core_group_update_provider() -> Result<()> {
    let flux_core = common::flux_core();
    let providers = flux_core.get_proxy_providers().await?;
    let (provider_name, provider) = providers
        .providers
        .iter()
        .find(|(_name, provider)| matches!(provider.vehicle_type, VehicleType::HTTP | VehicleType::File))
        .ok_or(failed_resp!("not found provider"))?;
    println!(
        "provider [{}], update time: {}",
        provider_name,
        provider.updated_at.as_ref().unwrap()
    );
    flux_core.update_proxy_provider(provider_name).await?;
    let provider = flux_core.get_proxy_provider_by_name(provider_name).await?;
    println!(
        "provider [{}], update time: {}",
        provider_name,
        provider.updated_at.unwrap()
    );
    Ok(())
}

#[tokio::test]
async fn flux_core_group_health_check_provider() -> Result<()> {
    let flux_core = common::flux_core();
    let providers = flux_core.get_proxy_providers().await?;
    let (provider_name, _provider) = providers
        .providers
        .iter()
        .find(|(_name, provider)| matches!(provider.vehicle_type, VehicleType::HTTP | VehicleType::File))
        .ok_or(failed_resp!("not found provider"))?;
    println!("health check provider [{}]", provider_name);
    flux_core.healthcheck_proxy_provider(provider_name).await?;
    Ok(())
}

#[tokio::test]
async fn flux_core_group_health_check_node_in_provider() -> Result<()> {
    let flux_core = common::flux_core();
    let providers = flux_core.get_proxy_providers().await?;
    let (provider_name, provider) = providers
        .providers
        .iter()
        .find(|(_name, provider)| matches!(provider.vehicle_type, VehicleType::HTTP | VehicleType::File))
        .ok_or(failed_resp!("not found provider"))?;

    let proxy = provider.proxies.first().ok_or(failed_resp!("provider proxies empty"))?;

    println!("health check provider [{}] proxy [{}]", provider_name, proxy.name);
    let delay = flux_core
        .healthcheck_node_in_provider(provider_name, &proxy.name, TEST_URL, TIMEOUT)
        .await?;
    println!("health check delay: {:?}", delay);

    Ok(())
}
