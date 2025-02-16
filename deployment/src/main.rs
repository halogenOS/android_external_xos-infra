use std::env;
use anyhow::Context;
use hcloud_interface::servers;
use log::{info};

use clap::Parser;
use hcloud::{apis::{configuration::Configuration, servers_api, ssh_keys_api}, models::{CreateServerRequest, CreateServerRequestPublicNet}};
use structured_logger::{async_json::new_writer, unix_ms};

mod args;
mod hcloud_interface;

const SERVER_TYPE: &str = "cx22";
const LOCATION: &str = "fsn1";
const IMAGE: &str = "ubuntu-22.04";

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let opt = args::Args::parse();
    structured_logger::Builder::with_level(opt.log_level.clone().into())
        .with_target_writer("*", new_writer(tokio::io::stdout()))
        .init();

    let api_token = env::var("HCLOUD_API_TOKEN").context("Please specify HCLOUD_API_TOKEN")?;

    let mut configuration = Configuration::new();
    configuration.bearer_access_token = Some(api_token);

    let hcloud_context = hcloud_interface::context::Context::new(&configuration);

    let ssh_keys: Vec<String> = ssh_keys_api::list_ssh_keys(hcloud_context.configuration, Default::default())
        .await
        .context("API call to list_ssh_keys failed")?
        .ssh_keys
        .into_iter()
        .map(|ssh_key| ssh_key.name)
        .collect();

    let name = "example-server".to_string();

    servers::create_server(
        &hcloud_context,
        CreateServerRequest {
            name,
            server_type: SERVER_TYPE.to_string(),
            start_after_create: Some(true),
            image: IMAGE.to_string(),
            ssh_keys: Some(ssh_keys.clone()),
            location: Some(LOCATION.to_string()),
            public_net: Some(Box::new(CreateServerRequestPublicNet {
                enable_ipv4: Some(false),
                ..Default::default()
            })),
            ..Default::default()
        }
    ).await?;

    Ok(())
}
