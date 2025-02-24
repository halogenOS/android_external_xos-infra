use std::{collections::HashMap, env};
use anyhow::Context;
use chrono::DateTime;
use hcloud_interface::servers;

use clap::Parser;
use hcloud::{apis::{configuration::Configuration, ssh_keys_api::{self, CreateSshKeyParams, DeleteSshKeyParams}}, models::{CreateServerRequest, CreateServerRequestPublicNet, CreateSshKeyRequest}};
use log::{info, kv::ToValue};
use rand_chacha::{rand_core::SeedableRng, ChaCha20Rng};
use serde::{Deserialize, Serialize};
use ssh_key::PrivateKey;

mod args;
mod hcloud_interface;

const SERVER_TYPE: &str = "cx22";
const LOCATION: &str = "fsn1";
const IMAGE: &str = "ubuntu-22.04";

struct ConsoleWriter;

#[derive(Serialize, Deserialize, Debug)]
struct HcloudServer {
    name: String,
    server_type: String,
    location: String,
    image: String,
}

#[derive(Serialize, Deserialize, Debug)]
struct Hcloud {
    servers: HashMap<String, HcloudServer>
}

#[derive(Serialize, Deserialize, Debug)]
struct Resources {
    hcloud: Hcloud
}

#[derive(Serialize, Deserialize, Debug)]
struct ConfigurationDocument {
    resources: Resources
}

impl structured_logger::Writer for ConsoleWriter {
    fn write_log(&self, value: &std::collections::BTreeMap<log::kv::Key, log::kv::Value>) -> Result<(), std::io::Error> {
        let message = value.get("message").to_value().to_string();
        let level = value.get("level").to_value().to_string();
        let timestamp = value.get("timestamp").to_value().to_i64().unwrap_or_default();
        let time = DateTime::from_timestamp_millis(timestamp).unwrap();
        eprintln!("{time} {level:5} {message}");
        Ok(())
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let opt = args::Args::parse();
    tracing_subscriber::fmt()
        .with_max_level(opt.log_level.clone())
        .finish();
    let log_builder = structured_logger::Builder::with_level(opt.log_level.clone().into());
    match opt.log_format {
        args::LogFormat::Console => log_builder.with_target_writer("*", Box::new(ConsoleWriter {})),
        args::LogFormat::JSON => log_builder.with_target_writer(
            "*",
            structured_logger::async_json::new_writer(tokio::io::stdout())
        ),
    }.init();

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

    info!("Existing SSH keys: {ssh_keys:?}");

    let mut chacha = ChaCha20Rng::seed_from_u64(rand::random());
    info!("Generating SSH key");
    let private_key = PrivateKey::random(&mut chacha, ssh_key::Algorithm::Ed25519)
        .with_context(|| "unable to generate private key for SSH")?;
    info!("{}", private_key.public_key().fingerprint(Default::default()).to_randomart(""));

    info!("Creating SSH key, fingerprint {}", private_key.fingerprint(Default::default()).to_string());
    let ssh_key_response = ssh_keys_api::create_ssh_key(hcloud_context.configuration, CreateSshKeyParams {
        create_ssh_key_request: Some(CreateSshKeyRequest {
            labels: None,
            name: format!("autogen-{}", private_key.fingerprint(Default::default())),
            public_key: private_key.public_key().to_openssh().with_context(|| "failed to encode generated SSH key")?
        })
    }).await?;

    let name = "example-server".to_string();

    servers::create_server(
        &hcloud_context,
        CreateServerRequest {
            name,
            server_type: SERVER_TYPE.to_string(),
            start_after_create: Some(true),
            image: IMAGE.to_string(),
            ssh_keys: Some(vec![ssh_key_response.ssh_key.name.clone()]),
            location: Some(LOCATION.to_string()),
            public_net: Some(Box::new(CreateServerRequestPublicNet {
                enable_ipv4: Some(false),
                ..Default::default()
            })),
            ..Default::default()
        }
    ).await?;

    info!("Deleting generated SSH key {}", ssh_key_response.ssh_key.name);
    ssh_keys_api::delete_ssh_key(hcloud_context.configuration, DeleteSshKeyParams {
        id: ssh_key_response.ssh_key.id
    }).await?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use std::fs;

    use handlebars::Handlebars;

    use super::*;

    #[test]
    fn mustache_test() {
        let reg = Handlebars::new();
        let hcloud_test = HcloudServer {
            name: "some_name".into(),
            server_type: SERVER_TYPE.into(),
            image: IMAGE.into(),
            location: LOCATION.into()
        };
        println!(
            "{}",
            reg.render_template(
                "{{name}}: {{server_type}}",
                &hcloud_test
            ).unwrap()
        )
    }

    #[test]
    fn parse_toml_test() {
        let str = fs::read_to_string("examples/single_server.toml").unwrap();
        println!("{:?}", toml::from_str::<ConfigurationDocument>(&str).unwrap())
    }

    #[test]
    fn combine_toml_and_handlebars() {
        let reg = Handlebars::new();
        let str = fs::read_to_string("examples/single_server.toml").unwrap();
        let conf = toml::from_str::<ConfigurationDocument>(&str).unwrap();
        println!(
            "{}",
            reg.render_template(
                &reg.render_template(
                    "{{resources.hcloud.servers.example2.name}}: {{resources.hcloud.servers.example2.server_type}}",
                    &conf
                ).unwrap(),
                &conf
            ).unwrap()
        )
    }
}