use genart_api_defs::omni_gen::cost_and_generate_requests::omni_gen_video_cost_and_generate_request::OmniGenVideoCostAndGenerateRequest;

use crate::client::router_genart_client::RouterGenArtClient;
use crate::errors::genart_router_error::GenArtRouterError;
use crate::generate::generate_video::generate_video_response::GenerateVideoResponse;
use crate::generate::generate_video::providers::genart::request_common::send_genart_omni_video_request;

#[derive(Clone, Debug)]
pub struct GenArtSeedance2p0BytePlusUltraMiniRequestState {
  pub request: OmniGenVideoCostAndGenerateRequest,
}

impl GenArtSeedance2p0BytePlusUltraMiniRequestState {
  pub async fn send(&self, client: &RouterGenArtClient) -> Result<GenerateVideoResponse, GenArtRouterError> {
    send_genart_omni_video_request(&self.request, client).await
  }
}

#[cfg(test)]
mod tests {
  use crate::api::router_aspect_ratio::RouterAspectRatio;
  use crate::api::router_resolution::RouterResolution;
  use crate::api::router_video_model::RouterVideoModel;
  use crate::api::router_provider::RouterProvider;
  use crate::client::router_genart_client::RouterGenArtClient;
  use crate::client::router_client::RouterClient;
  use crate::generate::generate_video::generate_video_request_builder::GenerateVideoRequestBuilder;
  use crate::generate::generate_video::generate_video_response::GenerateVideoResponse;
  use crate::generate::generate_video::video_generation_draft_or_request::VideoGenerationDraftOrRequest;
  use genart_client::credentials::storyteller_credential_set::StorytellerCredentialSet;
  use genart_client::utils::api_host::ApiHost;

  #[tokio::test]
  #[ignore] // manually run — fires a real API request and incurs cost
  async fn text_to_video() {
    let response = run_pipeline(GenerateVideoRequestBuilder {
      prompt: Some("A corgi running through a field of wildflowers at sunset.".to_string()),
      aspect_ratio: Some(RouterAspectRatio::WideSixteenByNine),
      ..mini_builder()
    }).await;
    assert!(matches!(response, GenerateVideoResponse::GenArt(_)));
    assert_eq!(1, 2, "Inspect output above");
  }

  #[tokio::test]
  #[ignore] // manually run — fires a real API request and incurs cost
  async fn res_480p() {
    let response = run_pipeline(GenerateVideoRequestBuilder {
      prompt: Some("A shiba inu playing in autumn leaves.".to_string()),
      resolution: Some(RouterResolution::FourEightyP),
      ..mini_builder()
    }).await;
    assert!(matches!(response, GenerateVideoResponse::GenArt(_)));
    assert_eq!(1, 2, "Inspect output above");
  }

  fn mini_builder() -> GenerateVideoRequestBuilder {
    GenerateVideoRequestBuilder {
      model: RouterVideoModel::Seedance2p0BytePlusUltraMini,
      provider: RouterProvider::GenArt,
      duration_seconds: Some(4),
      video_batch_count: Some(1),
      ..Default::default()
    }
  }

  fn get_genart_client() -> RouterClient {
    let cookies = std::fs::read_to_string("/Users/bt/GenArt/credentials/genart_cookies.txt")
      .expect("Failed to read genart cookies");
    let cookies = cookies.trim().to_string();
    let credentials = StorytellerCredentialSet::parse_multi_cookie_header(&cookies)
      .expect("Failed to parse cookies")
      .expect("No credentials found");
    RouterClient::GenArt(RouterGenArtClient::new(ApiHost::Storyteller, credentials))
  }

  async fn run_pipeline(builder: GenerateVideoRequestBuilder) -> GenerateVideoResponse {
    let client = get_genart_client();
    let draft_or_request = builder.build2().expect("build2 should succeed");
    let request = match draft_or_request {
      VideoGenerationDraftOrRequest::Request(r) => r,
      _ => panic!("expected Request variant (GenArt skips draft)"),
    };
    request.send_request(&client).await.expect("send_request should succeed")
  }
}
