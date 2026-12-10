use genart_client::credentials::storyteller_credential_set::StorytellerCredentialSet;
use genart_client::utils::api_host::ApiHost;

pub struct RouterGenArtClient {
  pub(crate) api_host: ApiHost,
  pub(crate) credentials: StorytellerCredentialSet,
}

impl RouterGenArtClient {
  pub fn new(api_host: ApiHost, credentials: StorytellerCredentialSet) -> Self {
    Self { api_host, credentials }
  }
}
