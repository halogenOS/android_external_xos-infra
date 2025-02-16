use hcloud::apis::configuration::Configuration;

#[derive(Debug, Clone)]
pub struct Context<'c> {
    pub configuration: &'c Configuration
}

impl<'c> Context<'c> {
    pub fn new(configuration: &'c Configuration) -> Self {
        Self { configuration }
    }
}