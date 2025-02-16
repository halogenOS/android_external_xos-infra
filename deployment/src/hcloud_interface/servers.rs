use anyhow::{Context, Result};
use hcloud::{apis::servers_api::{self, CreateServerError, ListActionsForServerError}, models::{CreateServerRequest, Server}};
use log::info;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ServerCreationError {
    #[error("API call to create the server failed")]
    ApiCreateServerFailed(#[from] hcloud::apis::Error<CreateServerError>),
    #[error("API call to list actions for server failed")]
    ApiListActionsForServerFailed(#[from] hcloud::apis::Error<ListActionsForServerError>)
}

pub async fn create_server<'c>(
    context: &'c crate::hcloud_interface::context::Context<'c>,
    request: CreateServerRequest
) -> Result<Box<Server>> {
    info!("Creating server");
    let params = servers_api::CreateServerParams {
        create_server_request: Some(request),
    };
    let server = servers_api::create_server(&context.configuration, params).await?.server;
    'waiting_loop: loop {
        let params = servers_api::ListActionsForServerParams {
            id: server.id,
            ..Default::default()
        };
        let actions = servers_api::list_actions_for_server(&context.configuration, params)
            .await
            .with_context(|| format!(
                "Failed to poll actions for server {name}, id {id}",
                name=server.name,
                id=server.id
            ))?.actions;

        for action in actions {
            info!(target: "progress",
                id = action.id,
                command = action.command,
                status = format!("{:?}", action.status),
                progress = action.progress;
                "Waiting for action"
            );
            if action.status != hcloud::models::action::Status::Running {
                break 'waiting_loop;
            }
        }

        info!("Waiting for server...");
    }
    Ok(server)
}
