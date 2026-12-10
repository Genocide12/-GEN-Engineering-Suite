use genart_api_defs::omni_gen::cost_and_generate_requests::omni_gen_video_cost_and_generate_request::OmniGenVideoCostAndGenerateRequest;

use crate::client::router_genart_client::RouterGenArtClient;
use crate::errors::genart_router_error::GenArtRouterError;
use crate::generate::generate_video::generate_video_response::GenerateVideoResponse;
use crate::generate::generate_video::providers::genart::request_common::send_genart_omni_video_request;

#[derive(Clone, Debug)]
pub struct GenArtMinimaxH3RequestState {
  pub request: OmniGenVideoCostAndGenerateRequest,
}

impl GenArtMinimaxH3RequestState {
  pub async fn send(&self, client: &RouterGenArtClient) -> Result<GenerateVideoResponse, GenArtRouterError> {
    send_genart_omni_video_request(&self.request, client).await
  }
}

#[cfg(test)]
mod tests {
  use tokens::tokens::media_files::MediaFileToken;

  use genart_client::credentials::storyteller_credential_set::StorytellerCredentialSet;
  use genart_client::utils::api_host::ApiHost;
  use test_data::web::image_media_tokens::JUNO_AT_LAKE_PRODUCTION_MEDIA_TOKEN;

  use crate::api::image_list_ref::ImageListRef;
  use crate::api::image_ref::ImageRef;
  use crate::api::router_aspect_ratio::RouterAspectRatio;
  use crate::api::router_provider::RouterProvider;
  use crate::api::router_video_model::RouterVideoModel;
  use crate::client::router_genart_client::RouterGenArtClient;
  use crate::client::router_client::RouterClient;
  use crate::generate::generate_video::generate_video_request_builder::GenerateVideoRequestBuilder;
  use crate::generate::generate_video::generate_video_response::GenerateVideoResponse;
  use crate::generate::generate_video::video_generation_draft_or_request::VideoGenerationDraftOrRequest;

  #[tokio::test]
  #[ignore] // sends a real generation to the GenArt backend, incurs cost
  async fn text_to_video() {
    let response = run_pipeline(GenerateVideoRequestBuilder {
      prompt: Some("A red kite soaring over coastal cliffs, cinematic.".to_string()),
      aspect_ratio: Some(RouterAspectRatio::WideSixteenByNine),
      ..genart_builder()
    }).await;
    assert!(matches!(response, GenerateVideoResponse::GenArt(_)));
    assert_eq!(1, 2, "Inspect output above");
  }

  #[tokio::test]
  #[ignore] // sends a real generation to the GenArt backend, incurs cost
  async fn keyframe_start_frame() {
    let response = run_pipeline(GenerateVideoRequestBuilder {
      prompt: Some("The dog stands up and walks toward the lake.".to_string()),
      start_frame: Some(ImageRef::MediaFileToken(MediaFileToken::new(JUNO_AT_LAKE_PRODUCTION_MEDIA_TOKEN.to_string()))),
      ..genart_builder()
    }).await;
    assert!(matches!(response, GenerateVideoResponse::GenArt(_)));
    assert_eq!(1, 2, "Inspect output above");
  }

  #[tokio::test]
  #[ignore] // sends a real generation to the GenArt backend, incurs cost
  async fn reference_images_to_video() {
    let response = run_pipeline(GenerateVideoRequestBuilder {
      prompt: Some("Image 1 is the dog. The dog explores a mossy forest clearing.".to_string()),
      reference_images: Some(ImageListRef::MediaFileTokens(vec![MediaFileToken::new(JUNO_AT_LAKE_PRODUCTION_MEDIA_TOKEN.to_string())])),
      ..genart_builder()
    }).await;
    assert!(matches!(response, GenerateVideoResponse::GenArt(_)));
    assert_eq!(1, 2, "Inspect output above");
  }

  // ── Helpers ──

  fn genart_builder() -> GenerateVideoRequestBuilder {
    GenerateVideoRequestBuilder {
      model: RouterVideoModel::MinimaxH3,
      provider: RouterProvider::GenArt,
      duration_seconds: Some(5),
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

    let response = request.send_request(&client).await.expect("send_request should succeed");

    match &response {
      GenerateVideoResponse::GenArt(p) => {
        println!("inference_job_token={:?}", p.inference_job_token);
        println!("all_inference_job_tokens={:?}", p.all_inference_job_tokens);
      }
      other => println!("response: {:?}", other),
    }

    response
  }
}
